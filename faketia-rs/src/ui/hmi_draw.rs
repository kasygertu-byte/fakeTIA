//! Painting of HMI screen objects (used by the screen editor and the runtime).

use std::collections::{HashMap, VecDeque};

use egui::{epaint::PathShape, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};

use crate::hmi::{self, AlarmState, AnimState};
use crate::model::Item;
use crate::types::Value;
use crate::ui::theme::hex;

pub struct Look<'a> {
    pub rt: bool,
    pub value: Option<Value>,
    pub ty: String,
    pub anim: AnimState,
    pub blink: bool,
    pub pressed: bool,
    pub editing: Option<&'a str>,
    pub alarms: &'a [AlarmState],
    pub trend: Option<&'a HashMap<String, VecDeque<(f64, f64)>>>,
    pub now: f64,
}
impl Default for Look<'_> {
    fn default() -> Self { Look { rt: false, value: None, ty: String::new(), anim: AnimState { visible: true, ..Default::default() }, blink: true, pressed: false, editing: None, alarms: &[], trend: None, now: 0.0 } }
}

fn font(sz: f64, z: f32, bold: bool) -> FontId { let _ = bold; FontId::proportional((sz as f32 * z).max(6.0)) }

/// Draw graphic `shape` in rect `r` with main color `c`.
pub fn graphic(p: &Painter, r: Rect, shape: &str, c: Color32) {
    let dark = Color32::from_rgb(0x33, 0x33, 0x33);
    let st = Stroke::new((r.width().min(r.height()) / 50.0).clamp(1.0, 3.0), dark);
    let keep = |w: f32, h: f32| -> Rect { let s = (r.width() / w).min(r.height() / h); Rect::from_center_size(r.center(), Vec2::new(w * s, h * s)) };
    match shape {
        "pump" => {
            let q = keep(100.0, 100.0); let m = |x: f32, y: f32| q.min + Vec2::new(x, y) * q.width() / 100.0;
            p.circle(m(50.0, 50.0), q.width() * 0.38, c, st);
            p.add(Shape::Path(PathShape::convex_polygon(vec![m(30.0, 24.0), m(84.0, 50.0), m(30.0, 76.0)], Color32::from_white_alpha(140), st)));
        }
        "valve" => {
            let q = keep(100.0, 100.0); let m = |x: f32, y: f32| q.min + Vec2::new(x, y) * q.width() / 100.0;
            p.add(Shape::Path(PathShape::convex_polygon(vec![m(8.0, 30.0), m(50.0, 52.0), m(8.0, 74.0)], c, st)));
            p.add(Shape::Path(PathShape::convex_polygon(vec![m(92.0, 30.0), m(50.0, 52.0), m(92.0, 74.0)], c, st)));
            p.line_segment([m(50.0, 52.0), m(50.0, 20.0)], st);
            p.rect(Rect::from_min_max(m(34.0, 10.0), m(66.0, 22.0)), 0, c, st, StrokeKind::Middle);
        }
        "tank" => {
            p.rect(r.shrink2(Vec2::new(r.width() * 0.1, r.height() * 0.06)), r.width() * 0.18, c, st, StrokeKind::Middle);
            p.add(Shape::ellipse_stroke(Pos2::new(r.center().x, r.top() + r.height() * 0.1), Vec2::new(r.width() * 0.4, r.height() * 0.04), Stroke::new(st.width * 0.7, dark)));
        }
        "fan" => {
            let q = keep(100.0, 100.0); let m = |x: f32, y: f32| q.min + Vec2::new(x, y) * q.width() / 100.0;
            p.circle(m(50.0, 50.0), q.width() * 0.44, c, st);
            for k in 0..3 {
                let a = k as f32 * std::f32::consts::TAU / 3.0;
                let tip = m(50.0, 50.0) + Vec2::angled(a) * q.width() * 0.36;
                let side = m(50.0, 50.0) + Vec2::angled(a + 0.6) * q.width() * 0.22;
                p.add(Shape::Path(PathShape::convex_polygon(vec![m(50.0, 50.0), side, tip], Color32::from_white_alpha(150), Stroke::new(1.0, dark))));
            }
            p.circle_filled(m(50.0, 50.0), q.width() * 0.06, dark);
        }
        "lamp" => {
            let q = keep(100.0, 100.0);
            p.circle(q.center(), q.width() * 0.44, Color32::from_rgb(0x55, 0x55, 0x55), st);
            p.circle(q.center(), q.width() * 0.34, c, Stroke::new(st.width * 0.7, Color32::from_rgb(0x22, 0x22, 0x22)));
            p.add(Shape::ellipse_filled(q.center() + Vec2::new(-q.width() * 0.1, -q.width() * 0.12), Vec2::new(q.width() * 0.12, q.width() * 0.08), Color32::from_white_alpha(100)));
        }
        "conveyor" => {
            let rr = r.shrink2(Vec2::new(2.0, r.height() * 0.22));
            p.rect(rr, rr.height() / 2.0, c, st, StrokeKind::Middle);
            let n = 5;
            for k in 0..n {
                let x = rr.left() + rr.width() * (k as f32 + 0.5) / n as f32;
                p.circle(Pos2::new(x, rr.center().y), rr.height() * 0.32, Color32::from_rgb(0xdd, 0xdd, 0xdd), Stroke::new(st.width * 0.7, dark));
            }
        }
        "pipe" => {
            p.rect(r, 0, c, st, StrokeKind::Inside);
            p.rect_filled(Rect::from_min_size(r.min + Vec2::new(0.0, r.height() * 0.2), Vec2::new(r.width(), r.height() * 0.2)), 0, Color32::from_white_alpha(80));
        }
        "sensor" => {
            let q = keep(100.0, 100.0); let m = |x: f32, y: f32| q.min + Vec2::new(x, y) * q.width() / 100.0;
            p.rect(Rect::from_min_max(m(20.0, 30.0), m(80.0, 70.0)), 6.0, c, st, StrokeKind::Middle);
            p.line_segment([m(80.0, 50.0), m(96.0, 50.0)], Stroke::new(st.width, Color32::from_rgb(0xd4, 0x20, 0x20)));
        }
        _ => { // motor
            let q = keep(100.0, 100.0); let m = |x: f32, y: f32| q.min + Vec2::new(x, y) * q.width() / 100.0;
            p.rect(Rect::from_min_max(m(8.0, 28.0), m(70.0, 72.0)), q.width() * 0.06, c, st, StrokeKind::Middle);
            for k in 0..7 { let x = 14.0 + k as f32 * 8.0; p.line_segment([m(x, 28.0), m(x, 72.0)], Stroke::new(st.width * 0.8, Color32::from_black_alpha(50))); }
            p.rect(Rect::from_min_max(m(70.0, 44.0), m(92.0, 56.0)), 0, Color32::from_rgb(0x99, 0x99, 0x99), st, StrokeKind::Middle);
            p.rect_filled(Rect::from_min_max(m(16.0, 72.0), m(62.0, 82.0)), 0, Color32::from_rgb(0x66, 0x66, 0x66));
            p.circle(m(39.0, 50.0), q.width() * 0.13, Color32::WHITE, st);
            p.text(m(39.0, 50.0), Align2::CENTER_CENTER, "M", FontId::proportional(q.width() * 0.16), dark);
        }
    }
}

fn halign(a: &str) -> (Align2, f32) { match a { "center" => (Align2::CENTER_CENTER, 0.5), "right" => (Align2::RIGHT_CENTER, 1.0), _ => (Align2::LEFT_CENTER, 0.0) } }

/// Paint an item into screen rect `r` (already scaled); `z` = zoom factor.
pub fn paint(p: &Painter, r: Rect, z: f32, it: &Item, look: &Look) {
    if look.rt && (!look.anim.visible || it.visible == Some(false)) { return; }
    if look.rt && look.anim.flash && !look.blink { return; }
    let bg = |def: &str| -> Color32 { look.anim.bg.as_deref().map(hex).unwrap_or_else(|| hex(def)) };
    let fg = |def: &str| -> Color32 { look.anim.fg.as_deref().map(hex).unwrap_or_else(|| hex(def)) };
    let pclip = p.with_clip_rect(r.expand(2.0).intersect(p.clip_rect()));
    let p = &pclip;
    match it.ty.as_str() {
        "rect" | "circle" | "ellipse" => {
            let bw = it.pf("bw") as f32 * z;
            let stroke = if bw > 0.0 { Stroke::new(bw, hex(&it.ps("border"))) } else { Stroke::NONE };
            let fill = bg(&it.ps("fill"));
            if it.ty == "rect" { p.rect(r, (it.pf("radius") as f32 * z).min(r.height() / 2.0), fill, stroke, StrokeKind::Inside); }
            else { p.add(Shape::ellipse_filled(r.center(), r.size() / 2.0, fill)); if bw > 0.0 { p.add(Shape::ellipse_stroke(r.center(), r.size() / 2.0 - Vec2::splat(bw / 2.0), stroke)); } }
        }
        "line" => { p.line_segment([r.left_center(), r.right_center()], Stroke::new(it.pf("width").max(1.0) as f32 * z, fg(&it.ps("color")))); }
        "text" => {
            p.rect_filled(r, 0, bg(&it.ps("fill")));
            let (al, fx) = halign(&it.ps("align"));
            let pos = Pos2::new(r.left() + 2.0 * z + (r.width() - 4.0 * z) * fx, r.center().y);
            let txt = it.ps("text");
            let f = font(it.pf("size"), z, it.pb("bold"));
            p.text(pos, al, &txt, f.clone(), fg(&it.ps("color")));
            if it.pb("bold") { p.text(pos + Vec2::new(0.6, 0.0), al, &txt, f, fg(&it.ps("color"))); }
        }
        "graphic" => graphic(p, r, &it.ps("shape"), bg(&it.ps("color"))),
        "iofield" => {
            p.rect(r, 0, bg(&it.ps("fill")), Stroke::new(1.0, Color32::from_rgb(0x66, 0x73, 0x7f)), StrokeKind::Inside);
            if look.rt && it.ps("mode") != "out" { p.rect_stroke(r.shrink(1.0), 0, Stroke::new(1.0, Color32::from_rgb(0xb0, 0xbc, 0xc8)), StrokeKind::Inside); }
            let txt = if let Some(e) = look.editing { e.to_string() } else if look.rt { hmi::fmt_io(look.value.as_ref(), it, &look.ty) } else if it.ps("tag").is_empty() { "000".into() } else { hmi::fmt_io(Some(&Value::Int(0)), it, "") };
            let al = it.ps("align");
            let (a, fx) = halign(if al.is_empty() { "right" } else { &al });
            let pos = Pos2::new(r.left() + 4.0 * z + (r.width() - 8.0 * z) * fx, r.center().y);
            p.text(pos, a, txt, FontId::monospace((it.pf("size") as f32 * z).max(6.0)), fg(&it.ps("color")));
            if look.editing.is_some() { p.rect_stroke(r.expand(1.0), 0, Stroke::new(2.0, Color32::from_rgb(0xf5, 0xc5, 0x18)), StrokeKind::Outside); }
        }
        "button" => {
            let fill = look.anim.bg.as_deref().map(hex).unwrap_or_else(|| hex(&it.ps("fill")));
            let (top, bot) = if look.pressed { (fill.linear_multiply(0.8), fill) } else { (Color32::from_rgb(fill.r().saturating_add(18), fill.g().saturating_add(18), fill.b().saturating_add(18)), fill) };
            let mut mesh = egui::Mesh::default();
            mesh.colored_vertex(r.left_top(), top); mesh.colored_vertex(r.right_top(), top); mesh.colored_vertex(r.right_bottom(), bot); mesh.colored_vertex(r.left_bottom(), bot);
            mesh.add_triangle(0, 1, 2); mesh.add_triangle(0, 2, 3);
            p.add(Shape::mesh(mesh));
            p.rect_stroke(r, 2.0 * z, Stroke::new(1.0, Color32::from_rgb(0x6c, 0x78, 0x84)), StrokeKind::Inside);
            let off = if look.pressed { Vec2::splat(1.0) } else { Vec2::ZERO };
            p.text(r.center() + off, Align2::CENTER_CENTER, it.ps("text"), font(it.pf("size"), z, false), fg(&it.ps("color")));
        }
        "symio" => {
            p.rect(r, 0, bg(&it.ps("fill")), Stroke::new(1.0, Color32::from_rgb(0x66, 0x73, 0x7f)), StrokeKind::Inside);
            let list = hmi::parse_list(&it.ps("list"));
            let txt = if look.rt {
                match &look.value { None => "#####".into(), Some(v) => { let n = v.as_i64(); list.iter().find(|x| x.0 == n).map(|x| x.1.clone()).unwrap_or_else(|| n.to_string()) } }
            } else { list.first().map(|x| x.1.clone()).unwrap_or_else(|| "Text".into()) };
            p.text(r.left_center() + Vec2::new(4.0 * z, 0.0), Align2::LEFT_CENTER, txt, font(it.pf("size"), z, false), fg(&it.ps("color")));
            if it.ps("mode") == "io" { p.text(r.right_center() - Vec2::new(8.0 * z, 0.0), Align2::CENTER_CENTER, "\u{25BE}", font(it.pf("size"), z, false), Color32::from_rgb(0x44, 0x44, 0x44)); }
        }
        "switch" => {
            let on = look.rt && look.value.as_ref().map(|v| v.truthy()).unwrap_or(false);
            let rr = Rect::from_min_size(r.min, Vec2::new(r.height() * 1.6, r.height()));
            p.rect(rr, rr.height() / 2.0, if on { Color32::from_rgb(0x2f, 0xae, 0x2f) } else { Color32::from_rgb(0xa9, 0xb3, 0xbc) }, Stroke::new(1.0, Color32::from_rgb(0x66, 0x73, 0x7f)), StrokeKind::Inside);
            let kx = if on { rr.right() - rr.height() / 2.0 } else { rr.left() + rr.height() / 2.0 };
            p.circle(Pos2::new(kx, rr.center().y), rr.height() * 0.4, Color32::WHITE, Stroke::new(1.0, Color32::from_rgb(0x55, 0x55, 0x55)));
            p.text(Pos2::new(rr.right() + 6.0 * z, r.center().y), Align2::LEFT_CENTER, if on { it.ps("on") } else { it.ps("off") }, font(14.0, z, true), Color32::from_rgb(0x22, 0x22, 0x22));
        }
        "bar" => {
            p.rect(r, 0, hex(&it.ps("fill")), Stroke::new(1.0, Color32::from_rgb(0x66, 0x73, 0x7f)), StrokeKind::Inside);
            let (mn, mx) = (it.pf("min"), it.pf("max"));
            let v = if look.rt { look.value.as_ref().map(|v| v.as_f64()).unwrap_or(0.0) } else { (mn + mx) / 2.0 };
            let f = (((v - mn) / if mx - mn == 0.0 { 1.0 } else { mx - mn }).clamp(0.0, 1.0)) as f32;
            let inner = r.shrink(1.0);
            let fr = if it.ps("dir") == "right" { Rect::from_min_size(inner.min, Vec2::new(inner.width() * f, inner.height())) } else { Rect::from_min_max(Pos2::new(inner.left(), inner.bottom() - inner.height() * f), inner.max) };
            p.rect_filled(fr, 0, bg(&it.ps("color")).max_by_fill(look.anim.bg.as_deref().map(hex).unwrap_or_else(|| hex(&it.ps("color")))));
            if look.rt { p.text(Pos2::new(r.center().x, r.top() + 8.0 * z), Align2::CENTER_CENTER, match &look.value { Some(v) => hmi::fmt_short(v.as_f64()), None => "###".into() }, font(11.0, z, false), Color32::from_rgb(0x33, 0x33, 0x33)); }
        }
        "gauge" => {
            let c = r.center(); let rad = r.width().min(r.height()) / 2.0 - 2.0;
            p.circle(c, rad, Color32::from_rgb(0xf4, 0xf6, 0xf8), Stroke::new(2.0 * z, Color32::from_rgb(0x55, 0x55, 0x55)));
            let (mn, mx) = (it.pf("min"), it.pf("max"));
            for i in 0..=10 {
                let a = (-135.0 + i as f32 * 27.0).to_radians();
                let d = Vec2::new(a.sin(), -a.cos());
                p.line_segment([c + d * rad * 0.77, c + d * rad * 0.9], Stroke::new(if i % 5 == 0 { 2.0 } else { 1.0 }, Color32::from_rgb(0x33, 0x33, 0x33)));
                if i % 5 == 0 { p.text(c + d * rad * 0.6, Align2::CENTER_CENTER, hmi::fmt_short(mn + (mx - mn) * i as f64 / 10.0), font(10.0, z * rad / 70.0, false), Color32::from_rgb(0x33, 0x33, 0x33)); }
            }
            let v = if look.rt { look.value.as_ref().map(|v| v.as_f64()) } else { Some((mn + mx) / 2.0) };
            let f = v.map(|v| ((v - mn) / if mx - mn == 0.0 { 1.0 } else { mx - mn }).clamp(0.0, 1.0)).unwrap_or(0.0) as f32;
            let a = (-135.0 + f * 270.0).to_radians();
            p.text(c + Vec2::new(0.0, rad * 0.45), Align2::CENTER_CENTER, it.ps("title"), font(10.0, z * rad / 70.0, false), Color32::from_rgb(0x33, 0x33, 0x33));
            p.text(c + Vec2::new(0.0, rad * 0.7), Align2::CENTER_CENTER, format!("{} {}", v.map(hmi::fmt_short).unwrap_or_else(|| "###".into()), it.ps("unit")), font(12.0, z * rad / 70.0, true), Color32::from_rgb(0x22, 0x22, 0x22));
            p.line_segment([c, c + Vec2::new(a.sin(), -a.cos()) * rad * 0.72], Stroke::new(2.5 * z, Color32::from_rgb(0xd4, 0x20, 0x20)));
            p.circle_filled(c, 4.0 * z, Color32::from_rgb(0x33, 0x33, 0x33));
        }
        "slider" => {
            let (mn, mx) = (it.pf("min"), it.pf("max"));
            let v = if look.rt { look.value.as_ref().map(|v| v.as_f64()).unwrap_or(mn) } else { (mn + mx) / 2.0 };
            let f = (((v - mn) / if mx - mn == 0.0 { 1.0 } else { mx - mn }).clamp(0.0, 1.0)) as f32;
            let y = r.center().y;
            p.line_segment([Pos2::new(r.left() + 8.0, y), Pos2::new(r.right() - 8.0, y)], Stroke::new(4.0 * z, Color32::from_rgb(0xa9, 0xb3, 0xbc)));
            p.line_segment([Pos2::new(r.left() + 8.0, y), Pos2::new(r.left() + 8.0 + (r.width() - 16.0) * f, y)], Stroke::new(4.0 * z, Color32::from_rgb(0x2c, 0x74, 0xc9)));
            p.circle(Pos2::new(r.left() + 8.0 + (r.width() - 16.0) * f, y), 8.0 * z, Color32::WHITE, Stroke::new(1.5, Color32::from_rgb(0x2c, 0x74, 0xc9)));
        }
        "datetime" => {
            p.rect(r, 0, hex(&it.ps("fill")), Stroke::new(1.0, Color32::from_rgb(0x66, 0x73, 0x7f)), StrokeKind::Inside);
            p.text(r.center(), Align2::CENTER_CENTER, chrono::Local::now().format("%m/%d/%Y %H:%M:%S").to_string(), FontId::monospace((it.pf("size") as f32 * z).max(6.0)), hex(&it.ps("color")));
        }
        "alarmview" => {
            p.rect(r, 0, Color32::WHITE, Stroke::new(1.0, Color32::from_rgb(0x66, 0x73, 0x7f)), StrokeKind::Inside);
            let rh = 20.0 * z;
            let hr = Rect::from_min_size(r.min, Vec2::new(r.width(), rh));
            p.rect_filled(hr, 0, Color32::from_rgb(0xdd, 0xe4, 0xea));
            let cols = [(0.0, "No."), (0.08, "Time"), (0.25, "Date"), (0.42, "Status"), (0.52, "Text")];
            for (fx, h) in cols { p.text(Pos2::new(r.left() + 6.0 + r.width() * fx, hr.center().y), Align2::LEFT_CENTER, h, font(12.0, z, true), Color32::from_rgb(0x22, 0x22, 0x22)); }
            let sample = [AlarmState { a: crate::model::Alarm { id: 1.0, text: "Alarm text".into(), cls: "Errors".into(), ..Default::default() }, st: "I", t: chrono::Local::now() }];
            let list: &[AlarmState] = if look.rt { look.alarms } else { &sample };
            for (i, a) in list.iter().enumerate() {
                let y = r.top() + rh * (i as f32 + 1.5);
                if y > r.bottom() - rh * 1.5 { break; }
                let col = if a.a.cls == "Errors" && a.st != "IA" { Color32::from_rgb(0xc8, 0x10, 0x10) } else { Color32::from_rgb(0x22, 0x22, 0x22) };
                let vals = [format!("{}", a.a.id), a.t.format("%H:%M:%S").to_string(), a.t.format("%m/%d/%Y").to_string(), a.st.to_string(), a.a.text.clone()];
                for (k, (fx, _)) in cols.iter().enumerate() { p.text(Pos2::new(r.left() + 6.0 + r.width() * fx, y), Align2::LEFT_CENTER, &vals[k], font(12.0, z, false), col); }
            }
            let br = Rect::from_min_size(Pos2::new(r.right() - 56.0 * z, r.bottom() - 26.0 * z), Vec2::new(50.0 * z, 22.0 * z));
            p.rect(br, 2.0, Color32::from_rgb(0xe6, 0xeb, 0xef), Stroke::new(1.0, Color32::from_rgb(0x88, 0x94, 0xa0)), StrokeKind::Inside);
            p.text(br.center(), Align2::CENTER_CENTER, "Ack", font(12.0, z, false), Color32::from_rgb(0x22, 0x22, 0x22));
            p.hline(r.x_range(), r.bottom() - 30.0 * z, Stroke::new(1.0, Color32::from_rgb(0xcc, 0xd3, 0xd9)));
        }
        "trendview" => {
            p.rect(r, 0, Color32::WHITE, Stroke::new(1.0, Color32::from_rgb(0x66, 0x73, 0x7f)), StrokeKind::Inside);
            for i in 1..5 {
                p.hline(r.x_range(), r.top() + r.height() * i as f32 / 5.0, Stroke::new(1.0, Color32::from_rgb(0xe2, 0xe6, 0xea)));
                p.vline(r.left() + r.width() * i as f32 / 5.0, r.y_range(), Stroke::new(1.0, Color32::from_rgb(0xe2, 0xe6, 0xea)));
            }
            let (mn, mx) = (it.pf("min"), it.pf("max"));
            p.text(r.left_top() + Vec2::new(3.0, 7.0), Align2::LEFT_CENTER, hmi::fmt_short(mx), font(10.0, z, false), Color32::from_rgb(0x55, 0x55, 0x55));
            p.text(r.left_bottom() + Vec2::new(3.0, -7.0), Align2::LEFT_CENTER, hmi::fmt_short(mn), font(10.0, z, false), Color32::from_rgb(0x55, 0x55, 0x55));
            let cols = [Color32::from_rgb(0xd4, 0x20, 0x20), Color32::from_rgb(0x2c, 0x64, 0xa8), Color32::from_rgb(0x19, 0xa0, 0x19), Color32::from_rgb(0xc0, 0x80, 0x00)];
            let span = it.pf("span").max(1.0);
            for (ti, tg) in it.ps("tags").split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).enumerate() {
                let c = cols[ti % 4];
                p.text(r.right_top() + Vec2::new(-6.0, 9.0 + ti as f32 * 13.0), Align2::RIGHT_CENTER, tg, font(11.0, z, false), c);
                let Some(data) = look.trend.and_then(|t| t.get(tg)) else { continue };
                let pts: Vec<Pos2> = data.iter().map(|(t, v)| {
                    let x = r.right() - ((look.now - t) / span) as f32 * r.width();
                    let y = r.bottom() - (((v - mn) / if mx - mn == 0.0 { 1.0 } else { mx - mn }) as f32) * r.height();
                    Pos2::new(x.max(r.left()), y.clamp(r.top(), r.bottom()))
                }).collect();
                if pts.len() > 1 { p.add(Shape::line(pts, Stroke::new(2.0, c))); }
            }
        }
        _ => {}
    }
}

trait MaxByFill { fn max_by_fill(self, other: Color32) -> Color32; }
impl MaxByFill for Color32 { fn max_by_fill(self, other: Color32) -> Color32 { if other == Color32::TRANSPARENT { self } else { other } } }

/// Bezel + display + function keys of a panel. Returns the display rect.
pub fn bezel(p: &Painter, origin: Pos2, w: f32, h: f32, z: f32, keys: u32, model: &str) -> (Rect, Rect) {
    let border = 26.0;
    let key_h = if keys > 0 { 44.0 } else { 0.0 };
    let outer = Rect::from_min_size(origin, Vec2::new(w * z + border * 2.0, h * z + border * 2.0 + key_h));
    p.rect(outer, 14.0, Color32::from_rgb(0x3a, 0x40, 0x46), Stroke::new(2.0, Color32::from_rgb(0x22, 0x26, 0x2a)), StrokeKind::Inside);
    let disp = Rect::from_min_size(origin + Vec2::splat(border), Vec2::new(w * z, h * z));
    p.rect_filled(disp.expand(4.0), 2, Color32::from_rgb(0x1e, 0x22, 0x26));
    if keys > 0 {
        let ky = disp.bottom() + 14.0;
        for k in 0..keys {
            let kw = (disp.width() / keys as f32).min(90.0);
            let x = disp.left() + (disp.width() - kw * keys as f32) / 2.0 + kw * k as f32 + kw * 0.2;
            let kr = Rect::from_min_size(Pos2::new(x, ky), Vec2::new(kw * 0.6, 22.0));
            p.rect(kr, 3, Color32::from_rgb(0x4a, 0x52, 0x5a), Stroke::new(1.0, Color32::from_rgb(0x1e, 0x22, 0x26)), StrokeKind::Inside);
            p.text(kr.center(), Align2::CENTER_CENTER, format!("F{}", k + 1), FontId::proportional(11.0), Color32::from_rgb(0xdd, 0xdd, 0xdd));
        }
    }
    p.text(outer.right_bottom() - Vec2::new(18.0, 10.0), Align2::RIGHT_CENTER, model.to_uppercase(), FontId::proportional(10.0), Color32::from_rgb(0xaa, 0xb2, 0xba));
    (outer, disp)
}
