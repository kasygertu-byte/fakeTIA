//! Ladder network layout and painting (with monitoring) and hit regions for editing.

use std::collections::HashMap;

use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};

use crate::app::LadSel;
use crate::lad::{self, Cls, Pin};
use crate::model::{Block, Elem, Network, Node, Plc, Series};
use crate::plc;
use crate::types::{self, Value};

const GAP: f32 = 16.0;
const PIN: f32 = 26.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Hit {
    Elem(String),
    Op(String, String),
    Slot(String, usize),
    Par(String),
    Dt(String),
    BoxName(String),
}
#[derive(Clone, Debug)]
pub struct HitR { pub r: Rect, pub h: Hit, pub anchor: f32 }

pub struct Opts<'a> {
    pub plc: &'a Plc,
    pub blk: &'a Block,
    pub mon: Option<&'a HashMap<String, Value>>,
    pub sel: &'a LadSel,
    pub hot: Option<&'a Hit>,
    pub min_w: f32,
}

#[derive(Clone, Copy, Default)]
struct M { w: f32, h: f32, ry: f32 }

#[derive(Clone, Default)]
struct G {
    inputs: Vec<Pin>,
    outputs: Vec<Pin>,
    in_d: Vec<Option<Disp>>,
    out_d: Vec<Option<Disp>>,
    top_d: Option<Disp>,
    box_top: f32,
    box_bot: f32,
    bw: f32,
    lw: f32,
}

#[derive(Clone, Debug, PartialEq)]
enum DCls { Ok, Ph, Opt, Bad }
#[derive(Clone, Debug)]
struct Disp { sym: String, addr: String, cls: DCls, tip: String }

struct L<'a> {
    p: &'a Painter,
    o: &'a Opts<'a>,
    m: HashMap<String, M>,
    g: HashMap<String, G>,
    hits: Vec<HitR>,
}

fn f_op() -> FontId { FontId::proportional(12.0) }
fn f_addr() -> FontId { FontId::proportional(10.5) }
fn f_pin() -> FontId { FontId::proportional(11.0) }
fn f_name() -> FontId { FontId::proportional(12.5) }

const WIRE: Color32 = Color32::from_rgb(0x30, 0x3a, 0x42);
const ON: Color32 = Color32::from_rgb(0x19, 0xb0, 0x19);
const OFF: Color32 = Color32::from_rgb(0x2c, 0x64, 0xd8);
const SELC: Color32 = Color32::from_rgb(0xbf, 0xdc, 0xf6);

impl<'a> L<'a> {
    fn tw(&self, s: &str, f: FontId) -> f32 { self.p.layout_no_wrap(s.to_string(), f, Color32::BLACK).size().x }

    fn disp(&self, e: &Elem, key: &str, pin_ty: &str, req: bool) -> Disp {
        let txt = e.ops.get(key).map(|s| s.as_str()).unwrap_or("");
        if txt.is_empty() {
            let ph = if !req { "..." } else if pin_ty == "Bool" { "<??.?>" } else { "<???>" };
            return Disp { sym: ph.into(), addr: String::new(), cls: if req { DCls::Ph } else { DCls::Opt }, tip: String::new() };
        }
        let r = plc::resolve(self.o.plc, Some(self.o.blk), txt, false);
        if let Some(e) = r.err { return Disp { sym: txt.into(), addr: String::new(), cls: DCls::Bad, tip: e }; }
        Disp { sym: txt.into(), addr: r.addr.unwrap_or_default(), cls: DCls::Ok, tip: String::new() }
    }

    fn measure_series(&mut self, s: &Series, root: bool) -> M {
        let m = if s.items.is_empty() { M { w: if root { 220.0 } else { 56.0 }, h: 56.0, ry: 40.0 } } else {
            let ms: Vec<M> = s.items.iter().map(|c| self.measure_node(c)).collect();
            let ry = ms.iter().map(|m| m.ry).fold(0.0, f32::max);
            let (mut w, mut h) = (GAP, 0.0f32);
            for m in &ms { w += m.w + GAP; h = h.max(ry - m.ry + m.h); }
            M { w, h: h.max(ry + 18.0), ry }
        };
        self.m.insert(s.id.clone(), m);
        m
    }
    fn measure_node(&mut self, n: &Node) -> M {
        match n {
            Node::Par { id, branches } => {
                let ms: Vec<M> = branches.iter().map(|b| self.measure_series(b, false)).collect();
                let m = M { w: ms.iter().map(|m| m.w).fold(0.0, f32::max), h: ms.iter().map(|m| m.h).sum(), ry: ms.first().map(|m| m.ry).unwrap_or(40.0) };
                self.m.insert(id.clone(), m);
                m
            }
            Node::Elem(e) => { let m = self.measure_elem(e); self.m.insert(e.id.clone(), m); m }
        }
    }
    fn box_name(&self, e: &Elem) -> String {
        if e.k == "CALL" { return e.block.as_deref().and_then(|b| self.o.plc.block(b)).map(|b| format!("\"{}\"", b.name)).unwrap_or("<???>".into()); }
        lad::spec(&e.k).name.to_string()
    }
    fn box_sub(&self, e: &Elem) -> String {
        let sp = lad::spec(&e.k);
        if let Some(s) = sp.sub { return s.into(); }
        match e.k.as_str() {
            "CONV" => format!("{} to {}", e.dt.as_deref().unwrap_or("???"), e.dt2.as_deref().unwrap_or("???")),
            "NORM_X" => format!("{} to Real", e.dt.as_deref().unwrap_or("???")),
            "SCALE_X" => format!("Real to {}", e.dt.as_deref().unwrap_or("???")),
            "CALL" => e.block.as_deref().and_then(|b| self.o.plc.block(b)).map(|b| format!("{}{}", b.ty, b.number)).unwrap_or_default(),
            _ if sp.dt.is_some() => e.dt.clone().unwrap_or_else(|| "Auto".into()),
            _ => String::new(),
        }
    }
    fn measure_elem(&mut self, e: &Elem) -> M {
        let sp = lad::spec(&e.k);
        match sp.cls {
            Cls::Contact | Cls::Coil => {
                if sp.noop { return M { w: 54.0, h: 58.0, ry: 40.0 }; }
                let d = self.disp(e, "op", "Bool", true);
                let mut w = 64f32.max(self.tw(&d.sym, f_op()) + 16.0).max(self.tw(&d.addr, f_addr()) + 16.0);
                let mut h = 58.0;
                if sp.edge { let dm = self.disp(e, "mem", "Bool", true); w = w.max(self.tw(&dm.sym, f_op()) + 16.0); h = 88.0; }
                M { w, h, ry: 40.0 }
            }
            Cls::Cmp => {
                let (d1, d2) = (self.disp(e, "in1", "num", true), self.disp(e, "in2", "num", true));
                M { w: 70f32.max(self.tw(&d1.sym, f_op()) + 16.0).max(self.tw(&d2.sym, f_op()) + 16.0).max(self.tw(&d1.addr, f_addr()) + 16.0), h: 92.0, ry: 40.0 }
            }
            Cls::Box => {
                let (inputs, outputs) = lad::pins(e, Some(self.o.plc));
                let has_top = sp.inst.is_some() || sp.top || (e.k == "CALL" && e.ops.contains_key("inst"));
                let sub = self.box_sub(e);
                let label_h = if has_top { 32.0 } else { 4.0 };
                let header_h = if sub.is_empty() { 22.0 } else { 34.0 };
                let ry = 40f32.max(label_h + header_h + 12.0);
                let n = inputs.len().max(outputs.len()).max(1);
                let mut g = G { box_top: ry - header_h - 12.0, box_bot: ry + (n as f32 - 1.0) * PIN + 12.0, ..Default::default() };
                let name = self.box_name(e);
                let pin_w = |l: &L, arr: &[Pin]| arr.iter().map(|p| l.tw(&p.n, f_pin())).fold(0.0, f32::max);
                g.bw = 92f32.max(self.tw(&name, f_name()) + 24.0).max(self.tw(&sub, f_pin()) + 20.0).max(pin_w(self, &inputs) + pin_w(self, &outputs) + 28.0);
                let (mut lw, mut rw) = (20.0f32, 20.0f32);
                g.in_d = inputs.iter().enumerate().map(|(i, p)| { if i == 0 && p.rung { return None; } let d = self.disp(e, &p.n, &p.ty, p.req); lw = lw.max(self.tw(&d.sym, f_op()) + 22.0); Some(d) }).collect();
                g.out_d = outputs.iter().enumerate().map(|(i, p)| { if i == 0 && p.rung { return None; } let d = self.disp(e, &p.n, &p.ty, p.req); rw = rw.max(self.tw(&d.sym, f_op()) + 22.0); Some(d) }).collect();
                if self.o.mon.is_some() { lw += 14.0; rw += 14.0; }
                g.lw = lw;
                if has_top {
                    let key = if sp.top { "op" } else { "inst" };
                    let d = self.disp(e, key, if sp.top { "Bool" } else { "inst" }, true);
                    g.bw = g.bw.max(self.tw(&d.sym, f_op()) + 10.0);
                    g.top_d = Some(d);
                }
                g.inputs = inputs; g.outputs = outputs;
                let w = lw + g.bw + rw;
                let h = g.box_bot + 8.0;
                self.g.insert(e.id.clone(), g);
                M { w, h, ry }
            }
        }
    }

    /* ---- painting ---- */
    fn mon_on(&self, k: &str) -> Option<bool> { self.o.mon.map(|m| m.get(k).map(|v| v.truthy()).unwrap_or(false)) }
    fn wire(&self, a: Pos2, b: Pos2, key: &str) {
        if a == b { return; }
        match self.mon_on(key) {
            None => { self.p.line_segment([a, b], Stroke::new(1.4, WIRE)); }
            Some(true) => { self.p.line_segment([a, b], Stroke::new(2.4, ON)); }
            Some(false) => { self.p.add(Shape::dashed_line(&[a, b], Stroke::new(1.4, OFF), 4.0, 3.0)); }
        }
    }
    fn text(&self, pos: Pos2, al: Align2, s: &str, f: FontId, c: Color32) -> Rect { self.p.text(pos, al, s, f, c) }
    fn op_text(&mut self, pos: Pos2, al: Align2, d: &Disp, eid: &str, key: &str) {
        let col = match d.cls { DCls::Ok => Color32::BLACK, DCls::Ph => Color32::from_rgb(0xcc, 0x10, 0x10), DCls::Opt => Color32::from_rgb(0x99, 0xa2, 0xab), DCls::Bad => Color32::from_rgb(0xcc, 0x10, 0x10) };
        let r = self.text(pos, al, &d.sym, f_op(), col);
        if d.cls == DCls::Bad { self.p.line_segment([r.left_bottom() + Vec2::new(0.0, 1.0), r.right_bottom() + Vec2::new(0.0, 1.0)], Stroke::new(1.0, Color32::from_rgb(0xcc, 0x10, 0x10))); }
        let hot = self.o.hot == Some(&Hit::Op(eid.into(), key.into()));
        if hot { self.p.rect_stroke(r.expand(2.0), 2, Stroke::new(1.5, Color32::from_rgb(0xf5, 0xa6, 0x23)), StrokeKind::Outside); }
        let anchor = if al == Align2::RIGHT_CENTER { 1.0 } else if al == Align2::CENTER_CENTER { 0.5 } else { 0.0 };
        self.hits.push(HitR { r: r.expand2(Vec2::new(3.0, 2.0)), h: Hit::Op(eid.into(), key.into()), anchor });
        if !d.tip.is_empty() { self.hits.push(HitR { r: r.expand2(Vec2::new(3.0, 2.0)), h: Hit::Op(format!("!{}", d.tip), String::new()), anchor }); }
    }
    fn mon_val(&self, pos: Pos2, v: Option<&Value>, ty: &str, al: Align2) {
        let Some(v) = v else { return };
        let s = types::mon_text(v, ty);
        if s.is_empty() { return; }
        let w = self.tw(&s, f_addr()) + 6.0;
        let x = match al { Align2::RIGHT_CENTER => pos.x - w, Align2::CENTER_CENTER => pos.x - w / 2.0, _ => pos.x };
        let r = Rect::from_min_size(Pos2::new(x, pos.y - 7.0), Vec2::new(w, 13.0));
        let f = *v == Value::Bool(false);
        self.p.rect_filled(r, 2, if f { Color32::from_rgb(0xdd, 0xe8, 0xfa) } else { Color32::from_rgb(0xd5, 0xf2, 0xd5) });
        self.p.text(r.left_center() + Vec2::new(3.0, 0.0), Align2::LEFT_CENTER, s, f_addr(), if f { OFF } else { Color32::from_rgb(0x10, 0x70, 0x10) });
    }
    fn slot(&mut self, sid: &str, i: usize, x: f32, ry: f32, w: f32) {
        let r = Rect::from_min_size(Pos2::new(x, ry - 7.0), Vec2::new(w.max(6.0), 14.0));
        let sel = matches!(self.o.sel, LadSel::Slot { sid: s, idx, .. } if s == sid && *idx == i);
        let hot = self.o.hot == Some(&Hit::Slot(sid.into(), i));
        if sel { self.p.rect(r, 2, Color32::from_rgba_unmultiplied(0x2c, 0x74, 0xc9, 60), Stroke::new(1.0, Color32::from_rgb(0x2c, 0x74, 0xc9)), StrokeKind::Inside); }
        if hot { self.p.rect_filled(r, 2, Color32::from_rgba_unmultiplied(0xf5, 0xa6, 0x23, 120)); }
        self.hits.push(HitR { r, h: Hit::Slot(sid.into(), i), anchor: 0.0 });
    }

    fn series(&mut self, s: &Series, x: f32, y: f32, in_key: &str, term: bool, extend_to: Option<f32>) -> String {
        let m = self.m[&s.id];
        let ry = y + m.ry;
        let n = s.items.len();
        let mut cx = x;
        let mut key = in_key.to_string();
        for (i, it) in s.items.iter().enumerate() {
            self.wire(Pos2::new(cx, ry), Pos2::new(cx + GAP, ry), &key);
            self.slot(&s.id, i, cx, ry, GAP);
            cx += GAP;
            let im = self.m[it.id()];
            key = self.node(it, cx, ry - im.ry, &key, term && i == n - 1);
            cx += im.w;
        }
        let last_out = s.items.last().map(lad::is_output).unwrap_or(false);
        if !(term && last_out) { self.wire(Pos2::new(cx, ry), Pos2::new(x + m.w, ry), &key); }
        let end = extend_to.unwrap_or(x + m.w);
        self.slot(&s.id, n, cx, ry, end - cx);
        key
    }
    fn node(&mut self, n: &Node, x: f32, y: f32, in_key: &str, term: bool) -> String {
        match n {
            Node::Par { id, branches } => self.par(id, branches, x, y, in_key, term),
            Node::Elem(e) => self.elem(e, x, y, in_key),
        }
    }
    fn par(&mut self, id: &str, branches: &[Series], x: f32, y: f32, in_key: &str, term: bool) -> String {
        let pm = self.m[id];
        let mut by = y;
        let mut ys = vec![];
        for b in branches {
            let bm = self.m[&b.id];
            let bry = by + bm.ry;
            ys.push(bry);
            let ok = self.series(b, x, by, in_key, term, None);
            if !term && bm.w < pm.w { self.wire(Pos2::new(x + bm.w, bry), Pos2::new(x + pm.w, bry), &ok); }
            by += bm.h;
        }
        let (y1, y2) = (ys[0], *ys.last().unwrap());
        let ok = format!("o{id}");
        self.wire(Pos2::new(x, y1), Pos2::new(x, y2), in_key);
        if !term { self.wire(Pos2::new(x + pm.w, y1), Pos2::new(x + pm.w, y2), &ok); }
        let sel = matches!(self.o.sel, LadSel::Par { pid, .. } if pid == id);
        let hr = Rect::from_min_size(Pos2::new(x - 4.0, y1 + 4.0), Vec2::new(8.0, (y2 - y1 - 8.0).max(4.0)));
        if sel { self.p.rect_filled(hr, 1, Color32::from_rgb(0x2c, 0x74, 0xc9)); }
        self.hits.push(HitR { r: hr, h: Hit::Par(id.into()), anchor: 0.0 });
        if !term {
            let hr2 = hr.translate(Vec2::new(pm.w, 0.0));
            if sel { self.p.rect_filled(hr2, 1, Color32::from_rgb(0x2c, 0x74, 0xc9)); }
            self.hits.push(HitR { r: hr2, h: Hit::Par(id.into()), anchor: 0.0 });
        }
        ok
    }
    fn elem(&mut self, e: &Elem, x: f32, y: f32, in_key: &str) -> String {
        let sp = lad::spec(&e.k);
        let m = self.m[&e.id];
        let ry = y + m.ry;
        let ok = format!("o{}", e.id);
        let er = Rect::from_min_size(Pos2::new(x, y), Vec2::new(m.w, m.h));
        let selected = matches!(self.o.sel, LadSel::Elem { ids, .. } if ids.contains(&e.id));
        if selected { self.p.rect_filled(er, 2, SELC); }
        if self.o.hot == Some(&Hit::Elem(e.id.clone())) { self.p.rect_stroke(er, 2, Stroke::new(1.5, Color32::from_rgb(0xf5, 0xa6, 0x23)), StrokeKind::Inside); }
        self.hits.push(HitR { r: er, h: Hit::Elem(e.id.clone()), anchor: 0.0 });
        let cx = x + m.w / 2.0;
        let cst = self.mon_on(&format!("c{}", e.id));
        let sym_col = match cst { None => Color32::BLACK, Some(true) => ON, Some(false) => OFF };
        let sw = if cst == Some(true) { 2.2 } else { 1.6 };
        match sp.cls {
            Cls::Contact => {
                self.wire(Pos2::new(x, ry), Pos2::new(cx - 8.0, ry), in_key);
                self.wire(Pos2::new(cx + 8.0, ry), Pos2::new(x + m.w, ry), &ok);
                if cst == Some(true) { self.p.rect_filled(Rect::from_min_size(Pos2::new(cx - 7.0, ry - 10.0), Vec2::new(14.0, 20.0)), 0, Color32::from_rgba_unmultiplied(0x19, 0xb0, 0x19, 60)); }
                self.p.line_segment([Pos2::new(cx - 8.0, ry - 11.0), Pos2::new(cx - 8.0, ry + 11.0)], Stroke::new(sw, sym_col));
                self.p.line_segment([Pos2::new(cx + 8.0, ry - 11.0), Pos2::new(cx + 8.0, ry + 11.0)], Stroke::new(sw, sym_col));
                if e.k == "NC" { self.p.line_segment([Pos2::new(cx - 11.0, ry + 9.0), Pos2::new(cx + 11.0, ry - 9.0)], Stroke::new(sw, sym_col)); }
                if e.k == "P" || e.k == "N" { self.text(Pos2::new(cx, ry), Align2::CENTER_CENTER, &e.k, f_name(), sym_col); }
                if e.k == "NOT" { self.text(Pos2::new(cx, ry), Align2::CENTER_CENTER, "NOT", FontId::proportional(9.0), sym_col); }
                if !sp.noop {
                    let d = self.disp(e, "op", "Bool", true);
                    if !d.addr.is_empty() { self.text(Pos2::new(cx, y + 7.0), Align2::CENTER_CENTER, &d.addr, f_addr(), Color32::from_rgb(0x55, 0x61, 0x6b)); }
                    self.op_text(Pos2::new(cx, y + 21.0), Align2::CENTER_CENTER, &d, &e.id, "op");
                    if sp.edge {
                        let dm = self.disp(e, "mem", "Bool", true);
                        if !dm.addr.is_empty() { self.text(Pos2::new(cx, ry + 22.0), Align2::CENTER_CENTER, &dm.addr, f_addr(), Color32::from_rgb(0x55, 0x61, 0x6b)); }
                        self.op_text(Pos2::new(cx, ry + 35.0), Align2::CENTER_CENTER, &dm, &e.id, "mem");
                    }
                }
            }
            Cls::Coil => {
                self.wire(Pos2::new(x, ry), Pos2::new(cx - 9.0, ry), in_key);
                self.wire(Pos2::new(cx + 9.0, ry), Pos2::new(x + m.w, ry), &ok);
                // two arcs
                // "( )": arcs through (cx-5, ry-11)..(cx-5, ry+11) with radius 13, bulging outwards
                let a0 = (11.0f32 / 13.0).asin();
                let arc = |sx: f32| -> Vec<Pos2> { (0..=12).map(|k| { let t = -a0 + 2.0 * a0 * k as f32 / 12.0; Pos2::new(cx + sx * (13.0 * t.cos() - 1.93), ry + 13.0 * t.sin()) }).collect() };
                self.p.add(Shape::line(arc(-1.0), Stroke::new(sw, sym_col)));
                self.p.add(Shape::line(arc(1.0), Stroke::new(sw, sym_col)));
                match e.k.as_str() {
                    "SCOIL" => { self.text(Pos2::new(cx, ry), Align2::CENTER_CENTER, "S", f_name(), sym_col); }
                    "RCOIL" => { self.text(Pos2::new(cx, ry), Align2::CENTER_CENTER, "R", f_name(), sym_col); }
                    "NCOIL" => { self.p.line_segment([Pos2::new(cx - 5.0, ry + 8.0), Pos2::new(cx + 5.0, ry - 8.0)], Stroke::new(sw, sym_col)); }
                    _ => {}
                }
                let d = self.disp(e, "op", "Bool", true);
                if !d.addr.is_empty() { self.text(Pos2::new(cx, y + 7.0), Align2::CENTER_CENTER, &d.addr, f_addr(), Color32::from_rgb(0x55, 0x61, 0x6b)); }
                self.op_text(Pos2::new(cx, y + 21.0), Align2::CENTER_CENTER, &d, &e.id, "op");
            }
            Cls::Cmp => {
                self.wire(Pos2::new(x, ry), Pos2::new(cx - 22.0, ry), in_key);
                self.wire(Pos2::new(cx + 22.0, ry), Pos2::new(x + m.w, ry), &ok);
                let br = Rect::from_min_size(Pos2::new(cx - 22.0, ry - 15.0), Vec2::new(44.0, 30.0));
                self.p.rect(br, 0, Color32::WHITE, Stroke::new(sw, if cst.is_some() { sym_col } else { WIRE }), StrokeKind::Inside);
                self.text(Pos2::new(cx, ry - 6.0), Align2::CENTER_CENTER, sp.sym, f_name(), Color32::BLACK);
                let dtr = self.text(Pos2::new(cx, ry + 7.0), Align2::CENTER_CENTER, e.dt.as_deref().unwrap_or("Auto"), FontId::proportional(10.0), Color32::from_rgb(0x2c, 0x74, 0xc9));
                self.hits.push(HitR { r: dtr.expand(2.0), h: Hit::Dt(e.id.clone()), anchor: 0.5 });
                let (d1, d2) = (self.disp(e, "in1", "num", true), self.disp(e, "in2", "num", true));
                let dt = e.c.as_ref().map(|c| c.dt.clone()).unwrap_or_else(|| "Int".into());
                match self.o.mon { Some(mm) => self.mon_val(Pos2::new(cx, y + 6.0), mm.get(&format!("v{}.in1", e.id)), &dt, Align2::CENTER_CENTER), None => { if !d1.addr.is_empty() { self.text(Pos2::new(cx, y + 7.0), Align2::CENTER_CENTER, &d1.addr, f_addr(), Color32::from_rgb(0x55, 0x61, 0x6b)); } } }
                self.op_text(Pos2::new(cx, y + 20.0), Align2::CENTER_CENTER, &d1, &e.id, "in1");
                self.op_text(Pos2::new(cx, ry + 25.0), Align2::CENTER_CENTER, &d2, &e.id, "in2");
                match self.o.mon { Some(mm) => self.mon_val(Pos2::new(cx, ry + 40.0), mm.get(&format!("v{}.in2", e.id)), &dt, Align2::CENTER_CENTER), None => { if !d2.addr.is_empty() { self.text(Pos2::new(cx, ry + 38.0), Align2::CENTER_CENTER, &d2.addr, f_addr(), Color32::from_rgb(0x55, 0x61, 0x6b)); } } }
            }
            Cls::Box => {
                let g = self.g[&e.id].clone();
                let bx = x + g.lw;
                let (top, bot) = (y + g.box_top, y + g.box_bot);
                let bst = self.mon_on(in_key);
                let br = Rect::from_min_max(Pos2::new(bx, top), Pos2::new(bx + g.bw, bot));
                self.p.rect(br, 0, Color32::WHITE, Stroke::new(if bst == Some(true) { 2.2 } else { 1.4 }, match bst { None => WIRE, Some(true) => ON, Some(false) => OFF }), StrokeKind::Inside);
                let name = self.box_name(e);
                let nr = self.text(Pos2::new(bx + g.bw / 2.0, top + 11.0), Align2::CENTER_CENTER, &name, f_name(), if e.k == "EMPTY" { Color32::from_rgb(0xcc, 0x10, 0x10) } else { Color32::BLACK });
                if e.k == "EMPTY" { self.hits.push(HitR { r: nr.expand(4.0), h: Hit::BoxName(e.id.clone()), anchor: 0.5 }); }
                let sub = self.box_sub(e);
                if !sub.is_empty() {
                    let dt_click = lad::spec(&e.k).dt.is_some() || e.k == "CONV";
                    let sr = self.text(Pos2::new(bx + g.bw / 2.0, top + 26.0), Align2::CENTER_CENTER, &sub, FontId::proportional(10.5), if dt_click { Color32::from_rgb(0x2c, 0x74, 0xc9) } else { Color32::from_rgb(0x2c, 0x74, 0xc9) });
                    if dt_click { self.hits.push(HitR { r: sr.expand(2.0), h: Hit::Dt(e.id.clone()), anchor: 0.5 }); }
                }
                if let Some(td) = &g.top_d {
                    if !td.addr.is_empty() { self.text(Pos2::new(bx + g.bw / 2.0, top - 22.0), Align2::CENTER_CENTER, &td.addr, f_addr(), Color32::from_rgb(0x55, 0x61, 0x6b)); }
                    let key = if lad::spec(&e.k).top { "op" } else { "inst" };
                    self.op_text(Pos2::new(bx + g.bw / 2.0, top - 9.0), Align2::CENTER_CENTER, td, &e.id, key);
                }
                let dt = e.c.as_ref().map(|c| c.dt.clone()).unwrap_or_else(|| "Int".into());
                for (i, p) in g.inputs.iter().enumerate() {
                    let py = ry + i as f32 * PIN;
                    if !p.n.is_empty() { self.text(Pos2::new(bx + 4.0, py), Align2::LEFT_CENTER, &p.n, f_pin(), Color32::from_rgb(0x33, 0x33, 0x33)); }
                    if i == 0 && p.rung { self.wire(Pos2::new(x, py), Pos2::new(bx, py), in_key); continue; }
                    self.p.line_segment([Pos2::new(bx - 12.0, py), Pos2::new(bx, py)], Stroke::new(1.4, WIRE));
                    if let Some(d) = &g.in_d[i] { self.op_text(Pos2::new(bx - 14.0, py), Align2::RIGHT_CENTER, d, &e.id, &p.n); }
                    if let Some(mm) = self.o.mon { let t = if p.ty == "num" || p.ty == "any" { dt.clone() } else { p.ty.clone() }; self.mon_val(Pos2::new(bx - 14.0, py - 12.0), mm.get(&format!("v{}.{}", e.id, p.n)), &t, Align2::RIGHT_CENTER); }
                }
                for (i, p) in g.outputs.iter().enumerate() {
                    let py = ry + i as f32 * PIN;
                    if !p.n.is_empty() { self.text(Pos2::new(bx + g.bw - 4.0, py), Align2::RIGHT_CENTER, &p.n, f_pin(), Color32::from_rgb(0x33, 0x33, 0x33)); }
                    if i == 0 && p.rung { self.wire(Pos2::new(bx + g.bw, py), Pos2::new(x + m.w, py), &ok); continue; }
                    self.p.line_segment([Pos2::new(bx + g.bw, py), Pos2::new(bx + g.bw + 12.0, py)], Stroke::new(1.4, WIRE));
                    if let Some(d) = &g.out_d[i] { self.op_text(Pos2::new(bx + g.bw + 14.0, py), Align2::LEFT_CENTER, d, &e.id, &p.n); }
                    if let Some(mm) = self.o.mon { let t = if p.ty == "num" || p.ty == "any" { dt.clone() } else { p.ty.clone() }; self.mon_val(Pos2::new(bx + g.bw + 14.0, py - 12.0), mm.get(&format!("v{}.{}", e.id, p.n)), &t, Align2::LEFT_CENTER); }
                }
            }
        }
        ok
    }
}

/// Measure a network without painting (size only).
pub fn size(p: &Painter, net: &Network, o: &Opts) -> Vec2 {
    let mut l = L { p, o, m: HashMap::new(), g: HashMap::new(), hits: vec![] };
    let m = l.measure_series(&net.rung, true);
    Vec2::new(o.min_w.max(16.0 + m.w + 120.0), 4.0 + m.h + 4.0)
}

/// Paint a network at `origin`. Returns hit regions (in screen coordinates).
pub fn paint(p: &Painter, origin: Pos2, net: &Network, o: &Opts) -> Vec<HitR> {
    let mut l = L { p, o, m: HashMap::new(), g: HashMap::new(), hits: vec![] };
    let m = l.measure_series(&net.rung, true);
    let w = o.min_w.max(16.0 + m.w + 120.0);
    let (x0, y0) = (origin.x + 16.0, origin.y + 4.0);
    let rail_on = l.mon_on(&format!("r{}", net.id));
    p.line_segment([Pos2::new(x0, y0), Pos2::new(x0, y0 + m.h)], Stroke::new(3.0, if rail_on == Some(true) { ON } else { WIRE }));
    l.series(&net.rung, x0, y0, &format!("r{}", net.id), true, Some(origin.x + w - 10.0));
    l.hits
}
