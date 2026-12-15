//! LAD (ladder) block editor.

use std::collections::HashMap;

use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};

use crate::app::{Action, Clip, Core, Ed, LadSel, OpEdit, Sel};
use crate::lad::{self, Cls};
use crate::model::{self, Block, Elem, Network, Node, Plc, Series, Tag, Var};
use crate::plc::{self, MsgType};
use crate::types::{self, Addr, Value};
use crate::ui::dialogs::{self, CallThen, DefTag, Dialog};
use crate::ui::lad_view::{self, Hit, HitR};
use crate::ui::{self, theme, Drag};

/// Internal drag payload: moving an element inside the editor.
#[derive(Clone, Debug)]
struct LadMove { nid: String, eid: String }

fn plc_of<'a>(core: &'a Core, ed: &Ed) -> Option<&'a Plc> { core.proj.as_ref()?.dev(&ed.dev)?.plc() }
fn plc_mut<'a>(core: &'a mut Core, ed: &Ed) -> Option<&'a mut Plc> { core.proj.as_mut()?.dev_mut(&ed.dev)?.plc_mut() }
fn blk_mut<'a>(core: &'a mut Core, ed: &Ed) -> Option<&'a mut Block> { plc_mut(core, ed)?.block_mut(&ed.obj) }

/* ---------------- operands ---------------- */

/// Suggestions for operand autocomplete: (text, description)
pub fn operand_list(plc: &Plc, blk: Option<&Block>) -> Vec<(String, String)> {
    let mut out = vec![];
    for t in plc.all_tags() { out.push((format!("\"{}\"", t.name), format!("{}  {}", t.ty, t.addr))); }
    for c in plc.all_consts() { out.push((format!("\"{}\"", c.name), format!("{} constant", c.ty))); }
    if let Some(b) = blk.filter(|b| !b.is_db()) { for s in model::SECTIONS { for v in b.iface.sec(s) { out.push((format!("#{}", v.name), format!("{}  ({s})", v.ty))); } } }
    for b in plc.blocks.iter().filter(|b| b.is_db()) {
        if b.instance_of.as_deref().map(|x| types::sys_kind(x).is_some()).unwrap_or(false) { out.push((format!("\"{}\"", b.name), b.instance_of.clone().unwrap())); }
        for v in plc.instance_vars(b) { out.push((format!("\"{}\".{}", b.name, v.name), v.ty.clone())); }
    }
    out
}

/// Normalize typed operand text. A bare address creates a new tag "Tag_n".
pub fn norm_operand(core: &mut Core, plc_dev: &str, text: &str, pin_ty: &str) -> String {
    let s = text.trim();
    if s.is_empty() { return String::new(); }
    let Some(plc) = core.proj.as_mut().and_then(|p| p.dev_mut(plc_dev)).and_then(|d| d.plc_mut()) else { return s.into() };
    if let Some(a) = Addr::parse(s) {
        if let Some(t) = plc.find_tag_by_addr(s) { return format!("\"{}\"", t.name); }
        let mut ty = types::default_type(a.size).to_string();
        if !pin_ty.is_empty() && pin_ty != "num" && pin_ty != "any" && types::size_for(pin_ty) == Some(a.size) { ty = pin_ty.into(); }
        else if a.size == 'W' && (pin_ty == "num" || pin_ty == "any") { ty = "Int".into(); }
        else if a.size == 'D' && (pin_ty == "num" || pin_ty == "any") { ty = "DInt".into(); }
        let names: Vec<String> = plc.all_tags().map(|t| t.name.clone()).collect();
        let name = model::unique_name(&names, "Tag_1");
        plc.add_tag(Tag::new(&name, &ty, &a.to_string(), ""));
        core.status(format!("Tag \"{name}\" ({a}) was created in the default tag table."), MsgType::Info);
        return format!("\"{name}\"");
    }
    if let Some(l) = types::parse_literal(s) {
        if l.ty == "Time" { return types::fmt_time(l.value.as_i64()); }
        if s.eq_ignore_ascii_case("true") || s.eq_ignore_ascii_case("false") { return s.to_uppercase(); }
        return s.into();
    }
    if s.starts_with('#') { return s.into(); }
    // "Name"(.rest) or Name(.rest)
    let (head, rest) = if let Some(stripped) = s.strip_prefix('"') {
        match stripped.find('"') { Some(i) => (stripped[..i].to_string(), stripped[i + 1..].to_string()), None => (stripped.to_string(), String::new()) }
    } else {
        match s.find('.') { Some(i) => (s[..i].to_string(), s[i..].to_string()), None => (s.to_string(), String::new()) }
    };
    if let Some(t) = plc.find_tag(&head) { if rest.is_empty() { return format!("\"{}\"", t.name); } }
    if let Some(b) = plc.block_by_name(&head) { return format!("\"{}\"{}", b.name, rest); }
    if let Some(c) = plc.all_consts().find(|c| c.name.eq_ignore_ascii_case(&head)) { return format!("\"{}\"", c.name); }
    format!("\"{head}\"{rest}")
}

/// Operand keys of an element in display order with their pin type and "required" flag.
fn op_keys(e: &Elem, plc: &Plc) -> Vec<(String, String, bool)> {
    let sp = lad::spec(&e.k);
    let mut keys = vec![];
    match sp.cls {
        Cls::Contact | Cls::Coil => { if !sp.noop { keys.push(("op".into(), "Bool".into(), true)); } if sp.edge { keys.push(("mem".into(), "Bool".into(), true)); } }
        Cls::Cmp => { keys.push(("in1".into(), "num".into(), true)); keys.push(("in2".into(), "num".into(), true)); }
        Cls::Box => {
            if sp.top { keys.push(("op".into(), "Bool".into(), true)); }
            if sp.inst.is_some() || (e.k == "CALL" && e.ops.contains_key("inst")) { keys.push(("inst".into(), "inst".into(), true)); }
            let (ins, outs) = lad::pins(e, Some(plc));
            for (i, p) in ins.iter().enumerate() { if i == 0 && p.rung { continue; } keys.push((p.n.clone(), p.ty.clone(), p.req)); }
            for (i, p) in outs.iter().enumerate() { if i == 0 && p.rung { continue; } keys.push((p.n.clone(), p.ty.clone(), p.req)); }
        }
    }
    keys
}

/// Open the operand editor on the first empty required operand (or the first operand).
pub fn start_first_operand(ed: &mut Ed, b: &Block, nid: &str, eid: &str) {
    let _ = b;
    ed.op_edit = Some(OpEdit { nid: nid.into(), eid: eid.into(), key: String::new(), text: String::new(), pin_ty: String::new(), fresh: true });
}
fn resolve_first_operand(ed: &mut Ed, plc: &Plc, blk: &Block) {
    let Some(oe) = &ed.op_edit else { return };
    if !oe.key.is_empty() { return; }
    let Some(e) = blk.networks.iter().find(|n| n.id == oe.nid).and_then(|n| lad::elem(&n.rung, &oe.eid)) else { ed.op_edit = None; return };
    let keys = op_keys(e, plc);
    let pick = keys.iter().find(|(k, _, req)| *req && !e.ops.contains_key(k)).or(keys.first()).cloned();
    match pick {
        Some((k, ty, _)) => { let t = e.ops.get(&k).cloned().unwrap_or_default(); let oe = ed.op_edit.as_mut().unwrap(); oe.key = k; oe.pin_ty = ty; oe.text = t; }
        None => ed.op_edit = None,
    }
}

/* ---------------- structural editing ---------------- */

/// Insertion point after the current selection: (network id, series id, index).
fn target_point(ed: &Ed, b: &Block) -> Option<(String, String, usize)> {
    let net_of = |nid: &str| b.networks.iter().find(|n| n.id == nid);
    match &ed.sel {
        LadSel::Slot { nid, sid, idx } => return Some((nid.clone(), sid.clone(), *idx)),
        LadSel::Elem { nid, ids, .. } => { if let Some(n) = net_of(nid) { if let Some((sid, i)) = lad::find_loc(&n.rung, ids.last().unwrap()) { return Some((nid.clone(), sid, i + 1)); } } }
        LadSel::Par { nid, pid } => { if let Some(n) = net_of(nid) { if let Some((sid, i)) = lad::find_loc(&n.rung, pid) { return Some((nid.clone(), sid, i + 1)); } } }
        _ => {}
    }
    let n = ed.sel.nid().and_then(net_of).or(b.networks.last())?;
    Some((n.id.clone(), n.rung.id.clone(), n.rung.items.len()))
}

/// Insert instruction `k` (or a CALL of `call_block`) at `at` (or after the selection).
pub fn insert(ed: &mut Ed, core: &mut Core, k: &str, at: Option<(String, String, usize)>, call_block: Option<String>) {
    if !lad::has_spec(k) { return; }
    let Some(b) = plc_of(core, ed).and_then(|p| p.block(&ed.obj)).cloned() else { return };
    let mut at = at.or_else(|| target_point(ed, &b));
    if at.is_none() { cmd(ed, core, "insertNetwork"); let b2 = plc_of(core, ed).and_then(|p| p.block(&ed.obj)).cloned().unwrap(); at = target_point(ed, &b2); }
    let Some((nid, sid, idx)) = at else { return };
    let mut e = lad::new_elem(k);
    let sp = lad::spec(k);
    let plc = plc_of(core, ed).unwrap().clone();
    if k == "CALL" {
        let Some(cb) = call_block.as_deref().and_then(|id| plc.block(id)) else { return };
        e.block = Some(cb.id.clone());
        if cb.ty == "FB" {
            let d = dialogs::call_opts(&plc, &ed.dev, &ed.obj, k, Some(cb), CallThen::Insert { ed: ed.id, nid, sid, idx, elem: e });
            core.dialogs.push(d);
            return;
        }
    } else if sp.inst.is_some() {
        let d = dialogs::call_opts(&plc, &ed.dev, &ed.obj, k, None, CallThen::Insert { ed: ed.id, nid, sid, idx, elem: e });
        core.dialogs.push(d);
        return;
    }
    let eid = e.id.clone();
    let Some(blk) = blk_mut(core, ed) else { return };
    let Some(net) = blk.networks.iter_mut().find(|n| n.id == nid) else { return };
    let Some(s) = lad::series_mut(&mut net.rung, &sid) else { return };
    let i = idx.min(s.items.len());
    s.items.insert(i, Node::Elem(e));
    ed.sel = LadSel::Elem { nid: nid.clone(), sid, i, j: i, ids: vec![eid.clone()] };
    core.mark(&format!("Insert {k}"));
    core.sel = Sel::Elem(ed.dev.clone(), ed.obj.clone(), eid.clone());
    ed.op_edit = Some(OpEdit { nid, eid, key: String::new(), text: String::new(), pin_ty: String::new(), fresh: true });
}

fn open_branch(ed: &mut Ed, core: &mut Core) {
    let Some(nid) = ed.sel.nid().map(|s| s.to_string()) else { core.alert("Select an element (or a range with Shift+click) around which the branch should be opened."); return };
    let sel = ed.sel.clone();
    let Some(blk) = blk_mut(core, ed) else { return };
    let Some(net) = blk.networks.iter_mut().find(|n| n.id == nid) else { return };
    match sel {
        LadSel::Par { pid, .. } => {
            if let Some(Node::Par { branches, .. }) = lad::node_mut(&mut net.rung, &pid) {
                let nb = Series::new(vec![]);
                let nsid = nb.id.clone();
                branches.push(nb);
                ed.sel = LadSel::Slot { nid, sid: nsid, idx: 0 };
            }
            core.mark("Add branch");
            return;
        }
        LadSel::Elem { sid, i, j, .. } => do_open(ed, net, &nid, &sid, i, j),
        LadSel::Slot { sid, idx, .. } => {
            let len = lad::series(&net.rung, &sid).map(|s| s.items.len()).unwrap_or(0);
            if len == 0 { return; }
            let i = idx.saturating_sub(1).min(len - 1);
            do_open(ed, net, &nid, &sid, i, i);
        }
        _ => { core.alert("Select an element first."); return; }
    }
    core.mark("Open branch");
    core.status("Branch opened. Now insert an element into the new (lower) branch.", MsgType::Info);
}
fn do_open(ed: &mut Ed, net: &mut Network, nid: &str, sid: &str, i: usize, j: usize) {
    let Some(s) = lad::series_mut(&mut net.rung, sid) else { return };
    if i >= s.items.len() { return; }
    let j = j.min(s.items.len() - 1);
    let moved: Vec<Node> = s.items.drain(i..=j).collect();
    let nb = Series::new(vec![]);
    let nsid = nb.id.clone();
    s.items.insert(i, lad::new_par(vec![Series::new(moved), nb]));
    ed.sel = LadSel::Slot { nid: nid.into(), sid: nsid, idx: 0 };
}

/// The parallel branch related to the selection: (series id containing it, index).
fn par_of_sel(ed: &Ed, rung: &Series) -> Option<(String, usize)> {
    match &ed.sel {
        LadSel::Par { pid, .. } => lad::find_loc(rung, pid),
        LadSel::Elem { sid, .. } | LadSel::Slot { sid, .. } => lad::parent_par(rung, sid).map(|(s, i, _)| (s, i)),
        _ => None,
    }
}
fn close_branch(ed: &mut Ed, core: &mut Core) {
    let Some(nid) = ed.sel.nid().map(|s| s.to_string()) else { return };
    let edc = Ed { sel: ed.sel.clone(), ..Ed::new(ed.kind, &ed.dev, &ed.obj) };
    let Some(blk) = blk_mut(core, ed) else { return };
    let Some(net) = blk.networks.iter_mut().find(|n| n.id == nid) else { return };
    let Some((sid, idx)) = par_of_sel(&edc, &net.rung) else { core.alert("Select a branch (click its vertical line) or an element inside a branch."); return };
    let s = lad::series_mut(&mut net.rung, &sid).unwrap();
    if idx + 1 >= s.items.len() { core.alert("There is no element to the right of the branch."); return; }
    let next = s.items.remove(idx + 1);
    if let Node::Par { branches, .. } = &mut s.items[idx] { branches[0].items.push(next); }
    core.mark("Close branch");
}

/// Editor commands (delete, copy, cut, paste, insertNetwork, deleteNetwork, openBranch, closeBranch).
pub fn cmd(ed: &mut Ed, core: &mut Core, c: &str) {
    let sel = ed.sel.clone();
    let nid = sel.nid().map(|s| s.to_string());
    match c {
        "openBranch" => return open_branch(ed, core),
        "closeBranch" => return close_branch(ed, core),
        "insertNetwork" => {
            let Some(blk) = blk_mut(core, ed) else { return };
            let n = Network::new();
            let i = nid.as_ref().and_then(|x| blk.networks.iter().position(|n| &n.id == x)).map(|i| i + 1).unwrap_or(blk.networks.len());
            ed.sel = LadSel::Slot { nid: n.id.clone(), sid: n.rung.id.clone(), idx: 0 };
            ed.scroll_to = Some(n.id.clone());
            blk.networks.insert(i, n);
            core.mark("Insert network");
        }
        "deleteNetwork" => {
            let Some(nid) = nid else { core.alert("Select a network first."); return };
            let Some(blk) = blk_mut(core, ed) else { return };
            blk.networks.retain(|n| n.id != nid);
            if blk.networks.is_empty() { blk.networks.push(Network::new()); }
            ed.sel = LadSel::None;
            core.mark("Delete network");
        }
        "delete" => {
            let Some(nid) = nid else { return };
            let Some(blk) = blk_mut(core, ed) else { return };
            let Some(net) = blk.networks.iter_mut().find(|n| n.id == nid) else { return };
            match sel {
                LadSel::Elem { ids, .. } => { for id in ids { lad::remove(&mut net.rung, &id); } ed.sel = LadSel::None; core.mark("Delete"); }
                LadSel::Par { pid, .. } => {
                    if let Some((sid, i)) = lad::find_loc(&net.rung, &pid) {
                        let s = lad::series_mut(&mut net.rung, &sid).unwrap();
                        if let Node::Par { branches, .. } = s.items.remove(i) { let first = branches.into_iter().next().map(|b| b.items).unwrap_or_default(); s.items.splice(i..i, first); }
                        ed.sel = LadSel::None;
                        core.mark("Delete branch");
                    }
                }
                LadSel::Net(_) => cmd(ed, core, "deleteNetwork"),
                _ => {}
            }
        }
        "copy" | "cut" => {
            let Some(nid) = nid else { return };
            let Some(net) = plc_of(core, ed).and_then(|p| p.block(&ed.obj)).and_then(|b| b.networks.iter().find(|n| n.id == nid)).cloned() else { return };
            match &sel {
                LadSel::Elem { sid, i, j, .. } => { if let Some(s) = lad::series(&net.rung, sid) { core.clip = Some(Clip::LadElems(s.items[*i..=(*j).min(s.items.len() - 1)].to_vec())); core.status("Copied.", MsgType::Info); } }
                LadSel::Net(_) => { core.clip = Some(Clip::LadNet(net)); core.status("Network copied.", MsgType::Info); }
                _ => {}
            }
            if c == "cut" { cmd(ed, core, "delete"); }
        }
        "paste" => {
            let Some(clip) = core.clip.clone() else { return };
            let b = plc_of(core, ed).and_then(|p| p.block(&ed.obj)).cloned();
            let Some(b) = b else { return };
            match clip {
                Clip::LadNet(n) => {
                    let mut n = n;
                    n.id = model::uid();
                    lad::re_id_series(&mut n.rung);
                    let blk = blk_mut(core, ed).unwrap();
                    let i = nid.as_ref().and_then(|x| blk.networks.iter().position(|n| &n.id == x)).map(|i| i + 1).unwrap_or(blk.networks.len());
                    ed.sel = LadSel::Net(n.id.clone());
                    blk.networks.insert(i, n);
                }
                Clip::LadElems(items) => {
                    let Some((nid, sid, idx)) = target_point(ed, &b) else { return };
                    let mut items = items;
                    for it in items.iter_mut() { lad::re_id_node(it); }
                    let blk = blk_mut(core, ed).unwrap();
                    if let Some(s) = blk.networks.iter_mut().find(|n| n.id == nid).and_then(|n| lad::series_mut(&mut n.rung, &sid)) { let i = idx.min(s.items.len()); s.items.splice(i..i, items); }
                }
                _ => return,
            }
            core.mark("Paste");
        }
        _ => {}
    }
}

/* ---------------- editor UI ---------------- */

enum Ev {
    Click { nid: String, hit: Option<Hit>, shift: bool },
    Dbl { nid: String, hit: Option<Hit> },
    Drop { nid: String, hit: Option<Hit>, drag: Drag },
    Move { nid: String, hit: Option<Hit>, mv: LadMove },
    Ctx(String),
}

fn hit_at(hits: &[HitR], p: Pos2) -> Option<Hit> {
    let order = |h: &Hit| match h { Hit::Op(..) => 0, Hit::Dt(_) => 1, Hit::BoxName(_) => 1, Hit::Par(_) => 2, Hit::Slot(..) => 3, Hit::Elem(_) => 4 };
    hits.iter().filter(|h| h.r.contains(p) && !matches!(&h.h, Hit::Op(e, _) if e.starts_with('!'))).min_by_key(|h| order(&h.h)).map(|h| h.h.clone())
}

pub fn show(ed: &mut Ed, core: &mut Core, ui: &mut Ui) {
    let Some(_) = plc_of(core, ed).and_then(|p| p.block(&ed.obj)) else { return };
    toolbar(ed, core, ui);
    // monitoring state
    let online = core.is_online(&ed.dev);
    let blk_src = plc_of(core, ed).and_then(|p| p.block(&ed.obj)).cloned().unwrap();
    let same = core.block_state(&ed.dev, &blk_src) == Some(true);
    let _ = online; // monitoring shows data only while online (the flag survives going online)
    let mon_map: Option<HashMap<String, Value>> = if ed.mon && same {
        core.sims.get(&ed.dev).map(|s| {
            let recent = s.mem.mon.get(&format!("b{}", blk_src.id)).map(|v| v.as_i64() as u64 + 50 >= s.scan).unwrap_or(false);
            if s.state == crate::plc::Mode::Run && recent { s.mem.mon.clone() } else { HashMap::new() }
        })
    } else { None };
    if ed.mon && !same {
        egui::Frame::new().fill(Color32::from_rgb(0xff, 0xf3, 0xd6)).inner_margin(6).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("The online and offline versions of the block are different. Monitoring is not possible. Compile and download the block (Ctrl+L).").color(Color32::from_rgb(0x8a, 0x5a, 0x00)));
        });
    }
    // paint source: compiled block while monitoring (has data types), else the offline block
    let (plc, blk): (Plc, Block) = {
        let plc = plc_of(core, ed).unwrap().clone();
        let mut b = blk_src.clone();
        if mon_map.is_some() { if let Some(cb) = core.sims.get(&ed.dev).and_then(|s| s.prog.as_ref()).and_then(|p| p.block(&ed.obj)) { b = cb.clone(); } }
        (plc, b)
    };
    resolve_first_operand(ed, &plc, &blk);
    let mut events: Vec<Ev> = vec![];
    let drag_payload = egui::DragAndDrop::payload::<Drag>(ui.ctx());
    let move_payload = egui::DragAndDrop::payload::<LadMove>(ui.ctx());
    let released = ui.input(|i| i.pointer.any_released());
    let hover_pos = ui.ctx().pointer_hover_pos();
    egui::ScrollArea::both().id_salt(("ladscroll", ed.id)).auto_shrink([false, false]).show(ui, |ui| {
        iface_editor(ed, core, ui);
        // title & comment
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            ui.label(RichText::new("Block title:").strong());
            if let Some(b) = blk_mut(core, ed) {
                let r = ui.add_sized([500.0, 20.0], egui::TextEdit::singleline(&mut b.title).frame(egui::Frame::NONE).hint_text("Block title"));
                if r.changed() { core.mark("Title"); }
            }
        });
        ui.horizontal(|ui| {
            ui.add_space(70.0);
            if let Some(b) = blk_mut(core, ed) {
                let r = ui.add_sized([500.0, 20.0], egui::TextEdit::singleline(&mut b.comment).frame(egui::Frame::NONE).hint_text(RichText::new("Comment").italics()));
                if r.changed() { core.mark("Comment"); }
            }
        });
        ui.add_space(4.0);
        let min_w = ui.available_width() - 4.0;
        for (ni, net) in blk.networks.iter().enumerate() {
            let collapsed = ed.collapsed.contains(&net.id);
            // header
            let (hr, hresp) = ui.allocate_exact_size(Vec2::new(min_w, 24.0), Sense::click());
            let net_sel = matches!(&ed.sel, LadSel::Net(n) if *n == net.id);
            ui.painter().rect_filled(hr, 0, if net_sel { theme::SEL } else { theme::HEAD2 });
            ui.painter().hline(hr.x_range(), hr.top(), Stroke::new(1.0, Color32::from_rgb(0xd0, 0xd8, 0xe0)));
            let tg = Rect::from_center_size(Pos2::new(hr.left() + 12.0, hr.center().y), Vec2::splat(14.0));
            ui.painter().text(tg.center(), Align2::CENTER_CENTER, if collapsed { "\u{25B7}" } else { "\u{25E2}" }, FontId::proportional(9.0), theme::MUTED);
            ui.painter().text(Pos2::new(hr.left() + 24.0, hr.center().y), Align2::LEFT_CENTER, format!("Network {}:", ni + 1), FontId::proportional(13.0), theme::TEXT);
            let title_rect = Rect::from_min_max(Pos2::new(hr.left() + 100.0, hr.top() + 2.0), Pos2::new(hr.right() - 10.0, hr.bottom() - 2.0));
            if let Some(b) = blk_mut(core, ed) {
                if let Some(n) = b.networks.iter_mut().find(|n| n.id == net.id) {
                    let r = crate::ui::place(ui, title_rect, egui::TextEdit::singleline(&mut n.title).frame(egui::Frame::NONE).hint_text("....."));
                    if r.changed() { core.mark("Network title"); }
                }
            }
            if hresp.clicked() {
                if ui.input(|i| i.pointer.interact_pos()).map(|p| tg.expand(4.0).contains(p)).unwrap_or(false) { if collapsed { ed.collapsed.remove(&net.id); } else { ed.collapsed.insert(net.id.clone()); } }
                else { ed.sel = LadSel::Net(net.id.clone()); core.sel = Sel::Network(ed.dev.clone(), ed.obj.clone(), net.id.clone()); }
            }
            if ed.scroll_to.as_deref() == Some(net.id.as_str()) { hresp.scroll_to_me(Some(egui::Align::TOP)); ed.scroll_to = None; }
            if collapsed { continue; }
            ui.horizontal(|ui| {
                ui.add_space(24.0);
                if let Some(b) = blk_mut(core, ed) {
                    if let Some(n) = b.networks.iter_mut().find(|n| n.id == net.id) {
                        let r = ui.add(egui::TextEdit::singleline(&mut n.comment).frame(egui::Frame::NONE).hint_text(RichText::new("Comment").italics()).desired_width(min_w - 40.0));
                        if r.changed() { core.mark("Network comment"); }
                    }
                }
            });
            // rung
            let hot_hit: Option<Hit> = None;
            let sel = ed.sel.clone();
            let opts = lad_view::Opts { plc: &plc, blk: &blk, mon: mon_map.as_ref(), sel: &sel, hot: hot_hit.as_ref(), min_w };
            let size = lad_view::size(ui.painter(), net, &opts);
            let (rr, resp) = ui.allocate_exact_size(Vec2::new(size.x.max(min_w), size.y), Sense::click_and_drag());
            // drop target highlight: compute hits once without hot, then repaint with hot
            let hits_probe = lad_view::paint(&ui.painter().with_clip_rect(Rect::NOTHING), rr.min, net, &opts);
            let hot = if (drag_payload.is_some() || move_payload.is_some()) && hover_pos.map(|p| rr.contains(p)).unwrap_or(false) { hover_pos.and_then(|p| hit_at(&hits_probe, p)) } else { None };
            let opts = lad_view::Opts { hot: hot.as_ref(), ..opts };
            let hits = lad_view::paint(ui.painter(), rr.min, net, &opts);
            // tooltip for invalid operands
            if let Some(p) = hover_pos { if let Some(h) = hits.iter().find(|h| h.r.contains(p) && matches!(&h.h, Hit::Op(e, _) if e.starts_with('!'))) { if let Hit::Op(t, _) = &h.h { resp.clone().on_hover_text(t.trim_start_matches('!').to_string()); } } }
            let pos = resp.interact_pointer_pos();
            if resp.clicked() { events.push(Ev::Click { nid: net.id.clone(), hit: pos.and_then(|p| hit_at(&hits, p)), shift: ui.input(|i| i.modifiers.shift) }); }
            if resp.double_clicked() { events.push(Ev::Dbl { nid: net.id.clone(), hit: pos.and_then(|p| hit_at(&hits, p)) }); }
            if resp.secondary_clicked() {
                let h = pos.and_then(|p| hit_at(&hits, p));
                if let Some(Hit::Elem(e)) | Some(Hit::Op(e, _)) = &h { if !matches!(&ed.sel, LadSel::Elem { ids, .. } if ids.contains(e)) { events.push(Ev::Click { nid: net.id.clone(), hit: Some(Hit::Elem(e.clone())), shift: false }); } }
                ui.data_mut(|d| d.insert_temp(resp.id.with("ctxhit"), h));
            }
            if resp.drag_started() {
                if let Some(Hit::Elem(eid)) = pos.and_then(|p| hit_at(&hits, p)) { resp.dnd_set_drag_payload(LadMove { nid: net.id.clone(), eid }); }
            }
            if resp.dragged() && move_payload.is_some() { ui::drag_tip(ui.ctx(), "Move element"); }
            let over = hover_pos.map(|p| rr.contains(p)).unwrap_or(false);
            if released && over {
                if let Some(d) = drag_payload.clone() { events.push(Ev::Drop { nid: net.id.clone(), hit: hot.clone(), drag: (*d).clone() }); egui::DragAndDrop::clear_payload(ui.ctx()); }
                if let Some(m) = move_payload.clone() { events.push(Ev::Move { nid: net.id.clone(), hit: hot.clone(), mv: (*m).clone() }); egui::DragAndDrop::clear_payload(ui.ctx()); }
            }
            let ctx_hit: Option<Hit> = ui.data(|d| d.get_temp(resp.id.with("ctxhit"))).flatten();
            resp.context_menu(|ui| context_menu(ed, core, ui, &net.id, ctx_hit.clone(), &plc, online, &mut events));
            // operand editor overlay
            if let Some(oe) = ed.op_edit.clone() {
                if oe.nid == net.id && !oe.key.is_empty() {
                    if let Some(h) = hits.iter().find(|h| h.h == Hit::Op(oe.eid.clone(), oe.key.clone())) {
                        op_editor(ed, core, ui, h, &plc, &blk);
                    } else { ed.op_edit = None; }
                }
            }
            ui.add_space(6.0);
        }
        ui.add_space(30.0);
    });
    // dt / box picker popups
    pickers(ed, core, ui);
    for ev in events { handle(ed, core, ui, ev, &plc); }
    keys(ed, core, ui);
}

fn toolbar(ed: &mut Ed, core: &mut Core, ui: &mut Ui) {
    egui::Frame::new().fill(Color32::from_rgb(0xf4, 0xf6, 0xf8)).inner_margin(egui::Margin::symmetric(6, 2)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            if theme::icon_btn(ui, "lad-net", "Insert network (Ctrl+R)", false).clicked() { cmd(ed, core, "insertNetwork"); }
            if theme::icon_btn(ui, "net-del", "Delete network", false).clicked() { cmd(ed, core, "deleteNetwork"); }
            theme::sep(ui);
            if theme::icon_btn(ui, "compile", "Compile (Ctrl+B)", false).clicked() { core.act(Action::Compile(Some(ed.dev.clone()))); }
            if theme::icon_btn(ui, "glasses", "Monitoring on/off", ed.mon).clicked() {
                if !ed.mon && !core.is_online(&ed.dev) { core.act(Action::GoOnline(Some(ed.dev.clone()))); }
                ed.mon = !ed.mon;
            }
            theme::sep(ui);
            for (k, ic, tip) in [("NO", "lad-no", "Normally open contact (Shift+F2)"), ("NC", "lad-nc", "Normally closed contact (Shift+F3)"), ("COIL", "lad-coil", "Assignment (Shift+F7)"), ("EMPTY", "lad-box", "Empty box (Shift+F5)")] {
                let r = theme::icon_btn(ui, ic, tip, false).interact(Sense::click_and_drag());
                if r.clicked() { insert(ed, core, k, None, None); }
                if r.drag_started() { r.dnd_set_drag_payload(Drag::Instr(k.into())); }
                if r.dragged() { ui::drag_tip(ui.ctx(), lad::spec(k).name); }
            }
            if theme::icon_btn(ui, "lad-open", "Open branch (Shift+F8)", false).clicked() { open_branch(ed, core); }
            if theme::icon_btn(ui, "lad-close", "Close branch (Shift+F9)", false).clicked() { close_branch(ed, core); }
        });
    });
}

pub fn iface_editor_pub(ed: &mut Ed, core: &mut Core, ui: &mut Ui) { iface_editor(ed, core, ui) }

fn iface_editor(ed: &mut Ed, core: &mut Core, ui: &mut Ui) {
    let (hr, hresp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
    ui.painter().rect_filled(hr, 0, Color32::from_rgb(0xe8, 0xed, 0xf2));
    ui.painter().text(hr.left_center() + Vec2::new(12.0, 0.0), Align2::CENTER_CENTER, if ed.iface_open { "\u{25E2}" } else { "\u{25B7}" }, FontId::proportional(9.0), theme::MUTED);
    ui.painter().text(hr.left_center() + Vec2::new(24.0, 0.0), Align2::LEFT_CENTER, "Block interface", FontId::proportional(13.0), theme::TEXT);
    if hresp.clicked() { ed.iface_open = !ed.iface_open; }
    if !ed.iface_open { return; }
    let fbs: Vec<String> = plc_of(core, ed).map(|p| p.blocks.iter().filter(|b| b.ty == "FB").map(|b| b.name.clone()).collect()).unwrap_or_default();
    let Some(b) = blk_mut(core, ed) else { return };
    let sections: Vec<&str> = b.iface_sections().to_vec();
    let mut changed = false;
    let mut err: Option<String> = None;
    egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
        egui::Grid::new(("iface", ed.id)).striped(true).num_columns(5).spacing([8.0, 2.0]).min_col_width(20.0).show(ui, |ui| {
            for h in ["", "Name", "Data type", "Default value", "Comment"] { ui.label(RichText::new(h).strong()); }
            ui.end_row();
            for sec in sections {
                ui.label(RichText::new("\u{25E2}").size(9.0).color(theme::MUTED));
                ui.label(RichText::new(sec).strong().color(theme::TEAL));
                ui.end_row();
                let list = b.iface.sec_mut(sec);
                let mut del = None;
                for (i, v) in list.iter_mut().enumerate() {
                    if v.sys { ui.label(""); } else if ui.add(egui::Button::new(RichText::new("\u{2715}").color(theme::RED)).frame(false)).on_hover_text("Delete").clicked() { del = Some(i); }
                    if v.sys { ui.label(&v.name); ui.label(&v.ty); ui.label(""); } else {
                        changed |= ui.add_sized([160.0, 20.0], egui::TextEdit::singleline(&mut v.name)).changed();
                        egui::ComboBox::from_id_salt(("ty", &v.id)).width(120.0).selected_text(v.ty.clone()).show_ui(ui, |ui| {
                            for t in types::ELEMENTARY.iter().chain(types::SYSTEM.iter()).map(|s| s.to_string()).chain(fbs.iter().cloned()) {
                                if ui.selectable_label(v.ty == t, &t).clicked() { v.ty = t; changed = true; }
                            }
                        });
                        changed |= ui.add_enabled(types::is_elementary(&v.ty), egui::TextEdit::singleline(&mut v.def).desired_width(90.0)).changed();
                    }
                    changed |= ui.add_sized([240.0, 20.0], egui::TextEdit::singleline(&mut v.comment)).changed();
                    ui.end_row();
                }
                if let Some(i) = del { list.remove(i); changed = true; }
                ui.label("");
                let key = ui.scope_id().with(("addvar", sec));
                let mut s: String = ui.data(|d| d.get_temp(key)).unwrap_or_default();
                let r = ui.add_sized([160.0, 20.0], egui::TextEdit::singleline(&mut s).hint_text(RichText::new("<Add new>").italics()));
                if r.lost_focus() && !s.trim().is_empty() {
                    let n = s.trim().to_string();
                    let ok = n.chars().next().map(|c| c.is_ascii_alphabetic() || c == '_').unwrap_or(false) && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
                    if !ok { err = Some("Invalid name.".into()); }
                    else { b.iface.sec_mut(sec).push(Var::new(&n, "Bool")); changed = true; }
                    s.clear();
                }
                ui.data_mut(|d| d.insert_temp(key, s));
                ui.end_row();
            }
        });
    });
    if let Some(e) = err { core.alert(e); }
    if changed { core.mark("Interface"); }
    ui.painter().hline(ui.max_rect().x_range(), ui.cursor().top(), Stroke::new(2.0, Color32::from_rgb(0xc5, 0xce, 0xd7)));
    ui.add_space(6.0);
}

fn op_editor(ed: &mut Ed, core: &mut Core, ui: &mut Ui, h: &HitR, plc: &Plc, blk: &Block) {
    let Some(mut oe) = ed.op_edit.clone() else { return };
    let w = (h.r.width() + 30.0).max(140.0);
    let left = match h.anchor { a if a >= 1.0 => h.r.right() - w, a if a > 0.0 => h.r.center().x - w / 2.0, _ => h.r.left() };
    let r = Rect::from_min_size(Pos2::new(left, h.r.top() - 2.0), Vec2::new(w, 20.0));
    let id = egui::Id::unique(("opedit", &oe.eid, &oe.key));
    let resp = crate::ui::place(ui, r, egui::TextEdit::singleline(&mut oe.text).id(id).font(FontId::proportional(12.0)));
    if oe.fresh { resp.request_focus(); oe.fresh = false; }
    // autocomplete
    let q = oe.text.trim().trim_start_matches('"').to_lowercase();
    let list: Vec<(String, String)> = operand_list(plc, Some(blk)).into_iter().filter(|(v, _)| q.is_empty() || v.to_lowercase().replace('"', "").contains(&q)).take(40).collect();
    let ac_key = id.with("ac");
    let mut ac: i32 = ui.data(|d| d.get_temp(ac_key)).unwrap_or(-1);
    let (down, up, enter, tab, esc, shift) = ui.input(|i| (i.key_pressed(egui::Key::ArrowDown), i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Tab), i.key_pressed(egui::Key::Escape), i.modifiers.shift));
    if down { ac = (ac + 1).min(list.len() as i32 - 1); }
    if up { ac = (ac - 1).max(-1); }
    if resp.changed() { ac = -1; }
    let mut picked: Option<String> = None;
    if resp.has_focus() && !list.is_empty() {
        egui::Area::new(id.with("acl")).order(egui::Order::Foreground).fixed_pos(r.left_bottom() + Vec2::new(0.0, 1.0)).show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_min_width(260.0);
                egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    for (i, (v, d)) in list.iter().enumerate() {
                        let r = ui.horizontal(|ui| {
                            let l = ui.selectable_label(i as i32 == ac, v);
                            ui.label(RichText::new(d).color(theme::MUTED).size(11.0));
                            l
                        }).inner;
                        if i as i32 == ac { r.scroll_to_me(None); }
                        if r.clicked() { picked = Some(v.clone()); }
                    }
                });
            });
        });
    }
    ui.data_mut(|d| d.insert_temp(ac_key, ac));
    if enter && ac >= 0 && (ac as usize) < list.len() { picked = Some(list[ac as usize].0.clone()); }
    let mut commit = false;
    let mut next: i32 = 0;
    if let Some(p) = picked { oe.text = p; commit = true; }
    else if enter { commit = true; }
    else if tab { commit = true; next = if shift { -1 } else { 1 }; }
    else if esc { ed.op_edit = None; return; }
    else if resp.lost_focus() { commit = true; }
    if !commit { ed.op_edit = Some(oe); return; }
    // commit
    let v = norm_operand(core, &ed.dev, &oe.text, &oe.pin_ty);
    if let Some(b) = blk_mut(core, ed) {
        if let Some(e) = b.networks.iter_mut().find(|n| n.id == oe.nid).and_then(|n| lad::elem_mut(&mut n.rung, &oe.eid)) {
            if v.is_empty() { e.ops.remove(&oe.key); } else { e.ops.insert(oe.key.clone(), v); }
        }
    }
    core.mark("!Operand");
    ed.op_edit = None;
    if next != 0 {
        // move to the next operand of this network (in element order)
        if let Some(b) = plc_of(core, ed).and_then(|p| p.block(&ed.obj)) {
            if let Some(n) = b.networks.iter().find(|n| n.id == oe.nid) {
                let plc2 = plc_of(core, ed).unwrap();
                let all: Vec<(String, String, String)> = lad::elems(&n.rung).iter().flat_map(|e| op_keys(e, plc2).into_iter().map(move |(k, t, _)| (e.id.clone(), k, t))).collect();
                if let Some(i) = all.iter().position(|(e, k, _)| *e == oe.eid && *k == oe.key) {
                    let j = i as i32 + next;
                    if j >= 0 && (j as usize) < all.len() {
                        let (e2, k2, t2) = all[j as usize].clone();
                        let txt = lad::elem(&n.rung, &e2).and_then(|e| e.ops.get(&k2).cloned()).unwrap_or_default();
                        ed.op_edit = Some(OpEdit { nid: oe.nid.clone(), eid: e2, key: k2, text: txt, pin_ty: t2, fresh: true });
                    }
                }
            }
        }
    }
}

fn context_menu(ed: &mut Ed, core: &mut Core, ui: &mut Ui, nid: &str, hit: Option<Hit>, plc: &Plc, online: bool, _events: &mut Vec<Ev>) {
    let mut close = false;
    if ui.button("Delete").clicked() { cmd(ed, core, "delete"); close = true; }
    if ui.button("Cut").clicked() { cmd(ed, core, "cut"); close = true; }
    if ui.button("Copy").clicked() { cmd(ed, core, "copy"); close = true; }
    if ui.button("Paste").clicked() { cmd(ed, core, "paste"); close = true; }
    ui.separator();
    if ui.button("Insert network").clicked() { ed.sel = LadSel::Net(nid.into()); cmd(ed, core, "insertNetwork"); close = true; }
    if ui.button("Delete network").clicked() { ed.sel = LadSel::Net(nid.into()); cmd(ed, core, "deleteNetwork"); close = true; }
    ui.separator();
    if ui.button("Open branch").clicked() { open_branch(ed, core); close = true; }
    if ui.button("Close branch").clicked() { close_branch(ed, core); close = true; }
    if let Some(Hit::Op(eid, key)) = &hit {
        let txt = plc.block(&ed.obj).and_then(|b| b.networks.iter().find(|n| n.id == nid)).and_then(|n| lad::elem(&n.rung, eid)).and_then(|e| e.ops.get(key).cloned()).unwrap_or_default();
        let r = plc::resolve(plc, plc.block(&ed.obj), &txt, false);
        ui.separator();
        if !txt.is_empty() && r.err.is_some() && !txt.starts_with('#') {
            if ui.button("Define tag...").clicked() {
                let name = txt.trim_matches('"').to_string();
                let used: Vec<usize> = plc.all_tags().filter_map(|t| Addr::parse(&t.addr)).filter(|a| a.area == 'M').map(|a| a.byte).collect();
                let byte = (10..).find(|b| !used.contains(b)).unwrap_or(100);
                core.dialogs.push(Dialog::DefineTag(Box::new(DefTag { dev: ed.dev.clone(), name, ty: "Bool".into(), addr: format!("%M{byte}.0"), table: plc.tag_tables[0].id.clone(), ed: ed.id, nid: nid.into(), eid: eid.clone(), key: key.clone() })));
                close = true;
            }
        }
        if online && r.err.is_none() && r.ty == "Bool" && !matches!(r.r, Some(plc::Ref::Const { .. })) {
            if ui.button("Modify \u{25B8} Modify to 1").clicked() { if let (Some(s), Some(rf)) = (core.sims.get_mut(&ed.dev), &r.r) { s.ext_write(rf, &Value::Bool(true)); } close = true; }
            if ui.button("Modify \u{25B8} Modify to 0").clicked() { if let (Some(s), Some(rf)) = (core.sims.get_mut(&ed.dev), &r.r) { s.ext_write(rf, &Value::Bool(false)); } close = true; }
        }
    }
    if close { ui.close(); }
}

fn pickers(ed: &mut Ed, core: &mut Core, ui: &mut Ui) {
    let Some((nid, eid, pos, kind)) = ed.box_pick.clone() else { return };
    let mut done = false;
    let mut choose: Option<String> = None;
    let area = egui::Area::new(ui.scope_id().with(("pick", &eid))).order(egui::Order::Foreground).fixed_pos(pos).show(ui.ctx(), |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            if kind == "dt" {
                let is_conv = plc_of(core, ed).and_then(|p| p.block(&ed.obj)).and_then(|b| b.networks.iter().find(|n| n.id == nid)).and_then(|n| lad::elem(&n.rung, &eid)).map(|e| e.k == "CONV").unwrap_or(false);
                let list: &[&str] = if is_conv { &["Int", "DInt", "Real", "UInt", "USInt", "SInt", "UDInt", "Byte", "Word", "DWord"] } else { &["Auto", "Int", "DInt", "Real", "SInt", "UInt", "USInt", "UDInt", "Byte", "Word", "DWord", "Time"] };
                for t in list { if ui.button(*t).clicked() { choose = Some(t.to_string()); } }
            } else {
                ui.label(RichText::new("Instruction name:").size(11.0));
                let r = ui.add_sized([180.0, 20.0], egui::TextEdit::singleline(&mut ed.new_text).id(egui::Id::unique(("boxpick", &eid))));
                r.request_focus();
                let q = ed.new_text.trim().to_uppercase();
                let items: Vec<&str> = lad::CATEGORIES.iter().flat_map(|c| c.1.iter().copied()).filter(|k| matches!(lad::spec(k).cls, Cls::Box | Cls::Cmp) && *k != "EMPTY").filter(|k| q.is_empty() || k.contains(&q) || lad::spec(k).name.to_uppercase().contains(&q)).collect();
                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    for k in &items { if ui.button(format!("{k}  -  {}", lad::spec(k).desc)).clicked() { choose = Some(k.to_string()); } }
                });
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) { if let Some(k) = items.first() { choose = Some(k.to_string()); } }
            }
        });
    });
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) || (ui.input(|i| i.pointer.any_click()) && !area.response.hovered() && choose.is_none() && ui.ctx().pointer_hover_pos().map(|p| (p - pos).length() > 4.0).unwrap_or(true)) { done = true; }
    if let Some(c) = choose {
        done = true;
        if kind == "dt" {
            if let Some(e) = blk_mut(core, ed).and_then(|b| b.networks.iter_mut().find(|n| n.id == nid)).and_then(|n| lad::elem_mut(&mut n.rung, &eid)) { e.dt = if c == "Auto" { None } else { Some(c) }; }
            core.mark("Data type");
        } else {
            let mut ne = lad::new_elem(&c);
            ne.id = eid.clone();
            if lad::spec(&c).inst.is_some() {
                let plc = plc_of(core, ed).unwrap().clone();
                core.dialogs.push(dialogs::call_opts(&plc, &ed.dev, &ed.obj, &c, None, CallThen::Replace { ed: ed.id, nid: nid.clone(), eid: eid.clone(), elem: ne }));
            } else {
                if let Some(Node::Elem(e)) = blk_mut(core, ed).and_then(|b| b.networks.iter_mut().find(|n| n.id == nid)).and_then(|n| lad::node_mut(&mut n.rung, &eid)) { *e = ne; }
                core.mark("Replace box");
                ed.op_edit = Some(OpEdit { nid: nid.clone(), eid: eid.clone(), key: String::new(), text: String::new(), pin_ty: String::new(), fresh: true });
            }
        }
    }
    if done { ed.box_pick = None; ed.new_text.clear(); }
}

fn handle(ed: &mut Ed, core: &mut Core, ui: &mut Ui, ev: Ev, plc: &Plc) {
    let Some(blk) = plc_of(core, ed).and_then(|p| p.block(&ed.obj)).cloned() else { return };
    match ev {
        Ev::Click { nid, hit, shift } => {
            let Some(net) = blk.networks.iter().find(|n| n.id == nid) else { return };
            match hit {
                Some(Hit::Op(eid, key)) => {
                    select_elem(ed, core, net, &eid, false);
                    let e = lad::elem(&net.rung, &eid).unwrap();
                    let ty = op_keys(e, plc).into_iter().find(|(k, _, _)| *k == key).map(|x| x.1).unwrap_or_default();
                    ed.op_edit = Some(OpEdit { nid, eid: eid.clone(), key: key.clone(), text: e.ops.get(&key).cloned().unwrap_or_default(), pin_ty: ty, fresh: true });
                }
                Some(Hit::Elem(eid)) => select_elem(ed, core, net, &eid, shift),
                Some(Hit::Slot(sid, idx)) => { ed.sel = LadSel::Slot { nid: nid.clone(), sid, idx }; core.sel = Sel::Network(ed.dev.clone(), ed.obj.clone(), nid); }
                Some(Hit::Par(pid)) => ed.sel = LadSel::Par { nid, pid },
                Some(Hit::Dt(eid)) => { if let Some(p) = ui.ctx().pointer_interact_pos() { ed.box_pick = Some((nid, eid, p, "dt".into())); } }
                Some(Hit::BoxName(eid)) => { if let Some(p) = ui.ctx().pointer_interact_pos() { ed.new_text.clear(); ed.box_pick = Some((nid, eid, p, "box".into())); } }
                None => { ed.sel = LadSel::Net(nid.clone()); core.sel = Sel::Network(ed.dev.clone(), ed.obj.clone(), nid); }
            }
        }
        Ev::Dbl { nid, hit } => {
            if let Some(Hit::Elem(eid)) = hit {
                let Some(net) = blk.networks.iter().find(|n| n.id == nid) else { return };
                if let Some(e) = lad::elem(&net.rung, &eid) {
                    if let Some((k, t, _)) = op_keys(e, plc).into_iter().next() { ed.op_edit = Some(OpEdit { nid, eid: eid.clone(), key: k.clone(), text: e.ops.get(&k).cloned().unwrap_or_default(), pin_ty: t, fresh: true }); }
                }
            }
        }
        Ev::Drop { nid, hit, drag } => {
            let Some(net) = blk.networks.iter().find(|n| n.id == nid) else { return };
            let at = drop_point(net, hit.as_ref());
            match drag {
                Drag::Instr(k) => insert(ed, core, &k, Some(at), None),
                Drag::Block(dev, bid) => {
                    if dev != ed.dev { return; }
                    let Some(cb) = plc.block(&bid) else { return };
                    if cb.ty == "OB" { core.alert("Organization blocks cannot be called."); return; }
                    if cb.is_db() { return; }
                    if cb.id == ed.obj { core.alert("A block cannot call itself."); return; }
                    insert(ed, core, "CALL", Some(at), Some(bid));
                }
                Drag::Operand(op) => {
                    if let Some(Hit::Op(eid, key)) = hit {
                        if let Some(e) = blk_mut(core, ed).and_then(|b| b.networks.iter_mut().find(|n| n.id == nid)).and_then(|n| lad::elem_mut(&mut n.rung, &eid)) { e.ops.insert(key, op); }
                        core.mark("Operand");
                    }
                }
                Drag::Hmi(..) => {}
            }
        }
        Ev::Move { nid, hit, mv } => {
            let Some(net) = blk.networks.iter().find(|n| n.id == nid) else { return };
            let (_, tsid, mut idx) = drop_point(net, hit.as_ref());
            let Some(b) = blk_mut(core, ed) else { return };
            let Some((ssid, si)) = b.networks.iter().find(|n| n.id == mv.nid).and_then(|n| lad::find_loc(&n.rung, &mv.eid)) else { return };
            if mv.eid == tsid { return; }
            if ssid == tsid && mv.nid == nid { if si < idx { idx -= 1; } if si == idx { return; } }
            let node = { let n = b.networks.iter_mut().find(|n| n.id == mv.nid).unwrap(); lad::series_mut(&mut n.rung, &ssid).unwrap().items.remove(si) };
            if let Some(s) = b.networks.iter_mut().find(|n| n.id == nid).and_then(|n| lad::series_mut(&mut n.rung, &tsid)) { let i = idx.min(s.items.len()); s.items.insert(i, node); }
            for n in b.networks.iter_mut() { if n.id == nid || n.id == mv.nid { lad::normalize(&mut n.rung); } }
            ed.sel = LadSel::None;
            core.mark("Move element");
        }
        Ev::Ctx(_) => {}
    }
}

fn drop_point(net: &Network, hit: Option<&Hit>) -> (String, String, usize) {
    match hit {
        Some(Hit::Slot(sid, idx)) => (net.id.clone(), sid.clone(), *idx),
        Some(Hit::Elem(eid)) | Some(Hit::Op(eid, _)) | Some(Hit::Dt(eid)) | Some(Hit::BoxName(eid)) => match lad::find_loc(&net.rung, eid) { Some((sid, i)) => (net.id.clone(), sid, i + 1), None => (net.id.clone(), net.rung.id.clone(), net.rung.items.len()) },
        Some(Hit::Par(pid)) => match lad::find_loc(&net.rung, pid) { Some((sid, i)) => (net.id.clone(), sid, i + 1), None => (net.id.clone(), net.rung.id.clone(), net.rung.items.len()) },
        None => (net.id.clone(), net.rung.id.clone(), net.rung.items.len()),
    }
}

fn select_elem(ed: &mut Ed, core: &mut Core, net: &Network, eid: &str, add: bool) {
    let Some((sid, i)) = lad::find_loc(&net.rung, eid) else { return };
    if add {
        if let LadSel::Elem { nid, sid: s0, i: i0, j: j0, .. } = &ed.sel {
            if *nid == net.id && *s0 == sid {
                let (a, b) = ((*i0).min(i), (*j0).max(i));
                let ids = lad::series(&net.rung, &sid).map(|s| s.items[a..=b].iter().map(|x| x.id().to_string()).collect()).unwrap_or_default();
                ed.sel = LadSel::Elem { nid: net.id.clone(), sid, i: a, j: b, ids };
                return;
            }
        }
    }
    ed.sel = LadSel::Elem { nid: net.id.clone(), sid, i, j: i, ids: vec![eid.into()] };
    if lad::elem(&net.rung, eid).is_some() { core.sel = Sel::Elem(ed.dev.clone(), ed.obj.clone(), eid.into()); }
}

fn keys(ed: &mut Ed, core: &mut Core, ui: &mut Ui) {
    if ed.op_edit.is_some() || ed.box_pick.is_some() || !core.dialogs.is_empty() { return; }
    if ui.ctx().memory(|m| m.focused().is_some()) { return; }
    use egui::Key;
    let (ctrl, shift) = ui.input(|i| (i.modifiers.command, i.modifiers.shift));
    let k = |key: Key| ui.input(|i| i.key_pressed(key));
    if k(Key::Delete) { cmd(ed, core, "delete"); }
    if ctrl && k(Key::C) { cmd(ed, core, "copy"); }
    if ctrl && k(Key::X) { cmd(ed, core, "cut"); }
    if ctrl && k(Key::V) { cmd(ed, core, "paste"); }
    if ctrl && k(Key::R) { cmd(ed, core, "insertNetwork"); }
    // egui delivers copy/cut/paste as events on some platforms
    for ev in ui.input(|i| i.events.clone()) {
        match ev { egui::Event::Copy => cmd(ed, core, "copy"), egui::Event::Cut => cmd(ed, core, "cut"), egui::Event::Paste(_) => cmd(ed, core, "paste"), _ => {} }
    }
    if shift {
        if k(Key::F2) { insert(ed, core, "NO", None, None); }
        if k(Key::F3) { insert(ed, core, "NC", None, None); }
        if k(Key::F7) { insert(ed, core, "COIL", None, None); }
        if k(Key::F5) { insert(ed, core, "EMPTY", None, None); }
        if k(Key::F8) { open_branch(ed, core); }
        if k(Key::F9) { close_branch(ed, core); }
    }
}
