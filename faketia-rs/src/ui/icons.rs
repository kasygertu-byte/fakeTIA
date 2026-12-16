//! Vector icons (16x16 design grid), drawn with the painter.

use egui::{epaint::PathShape, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};

/// Line color of icons (lighter in dark mode).
fn ink() -> Color32 { if super::theme::dark() { Color32::from_rgb(0xc8, 0xd2, 0xdb) } else { Color32::from_rgb(0x35, 0x45, 0x52) } }
const BLUE: Color32 = Color32::from_rgb(0x2c, 0x74, 0xc9);
const GREEN: Color32 = Color32::from_rgb(0x1f, 0xa0, 0x3c);
const RED: Color32 = Color32::from_rgb(0xd4, 0x2a, 0x2a);
const YELLOW: Color32 = Color32::from_rgb(0xf3, 0xc0, 0x3c);
const TEAL: Color32 = Color32::from_rgb(0x1c, 0x9a, 0xa6);
const GREY: Color32 = Color32::from_rgb(0x9a, 0xa6, 0xb1);

struct G<'a> { p: &'a Painter, o: Pos2, s: f32 }
impl G<'_> {
    fn pt(&self, x: f32, y: f32) -> Pos2 { self.o + Vec2::new(x, y) * self.s }
    fn r(&self, x: f32, y: f32, w: f32, h: f32) -> Rect { Rect::from_min_size(self.pt(x, y), Vec2::new(w, h) * self.s) }
    fn fill(&self, x: f32, y: f32, w: f32, h: f32, c: Color32) { self.p.rect_filled(self.r(x, y, w, h), 1.0 * self.s, c); }
    fn frame(&self, x: f32, y: f32, w: f32, h: f32, fill: Color32, c: Color32) { self.p.rect(self.r(x, y, w, h), 1.0 * self.s, fill, Stroke::new(1.0, c), StrokeKind::Inside); }
    fn line(&self, pts: &[(f32, f32)], w: f32, c: Color32) { let v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.pt(x, y)).collect(); self.p.add(Shape::line(v, Stroke::new(w * self.s.max(0.75), c))); }
    fn poly(&self, pts: &[(f32, f32)], fill: Color32, c: Color32) { let v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.pt(x, y)).collect(); self.p.add(Shape::Path(PathShape::convex_polygon(v, fill, Stroke::new(1.0, c)))); }
    fn circle(&self, x: f32, y: f32, r: f32, fill: Color32, c: Color32) { self.p.circle(self.pt(x, y), r * self.s, fill, Stroke::new(1.0, c)); }
    fn text(&self, x: f32, y: f32, t: &str, size: f32, c: Color32) { self.p.text(self.pt(x, y), Align2::CENTER_CENTER, t, FontId::proportional(size * self.s), c); }
    fn badge(&self, t: &str, c: Color32) { self.fill(0.5, 2.5, 15.0, 11.0, c); self.text(8.0, 8.0, t, 7.5, Color32::WHITE); }
}

/// Paint icon `name` into `r` (square).
pub fn paint(p: &Painter, r: Rect, name: &str) {
    let g = G { p, o: r.min, s: r.width() / 16.0 };
    match name {
        "folder" => { g.poly(&[(1.0, 4.0), (6.0, 4.0), (7.5, 5.5), (15.0, 5.5), (15.0, 13.5), (1.0, 13.5)], YELLOW, Color32::from_rgb(0xc9, 0x96, 0x1a)); }
        "project" => { g.frame(1.5, 2.5, 13.0, 11.0, Color32::WHITE, BLUE); g.fill(1.5, 2.5, 13.0, 3.0, BLUE); g.fill(3.5, 7.5, 4.0, 4.0, TEAL); g.fill(8.5, 7.5, 4.0, 2.0, GREY); }
        "add" => { g.frame(2.5, 1.5, 10.0, 13.0, Color32::WHITE, GREY); g.circle(11.5, 11.5, 4.0, GREEN, GREEN); g.line(&[(11.5, 9.3), (11.5, 13.7)], 1.6, Color32::WHITE); g.line(&[(9.3, 11.5), (13.7, 11.5)], 1.6, Color32::WHITE); }
        "plc" => { g.frame(1.5, 3.5, 13.0, 9.0, Color32::from_rgb(0xdd, 0xe3, 0xe8), ink()); g.fill(3.0, 5.0, 4.0, 2.5, TEAL); g.fill(3.0, 9.0, 1.5, 1.5, GREEN); g.fill(5.5, 9.0, 1.5, 1.5, YELLOW); for i in 0..4 { g.fill(8.5 + i as f32 * 1.5, 5.0, 0.8, 6.0, GREY); } }
        "hmi" => { g.frame(1.0, 2.5, 14.0, 10.0, ink(), ink()); g.fill(2.5, 4.0, 11.0, 7.0, Color32::from_rgb(0x7f, 0xc7, 0xf0)); g.fill(6.0, 12.5, 4.0, 1.5, ink()); }
        "network" => { g.frame(1.0, 1.5, 5.0, 4.0, Color32::WHITE, ink()); g.frame(10.0, 1.5, 5.0, 4.0, Color32::WHITE, ink()); g.frame(5.5, 10.5, 5.0, 4.0, Color32::WHITE, ink()); g.line(&[(3.5, 5.5), (3.5, 8.0), (12.5, 8.0), (12.5, 5.5)], 1.2, GREEN); g.line(&[(8.0, 8.0), (8.0, 10.5)], 1.2, GREEN); }
        "devcfg" => { g.frame(1.5, 2.5, 13.0, 11.0, Color32::WHITE, ink()); for i in 0..4 { g.fill(3.0 + i as f32 * 3.0, 4.0, 2.0, 8.0, if i == 0 { TEAL } else { GREY }); } }
        "diag" | "pv-diag" => { g.circle(8.0, 8.0, 6.5, Color32::WHITE, GREEN); g.line(&[(2.5, 8.5), (5.0, 8.5), (6.5, 5.0), (9.0, 11.5), (10.5, 8.5), (13.5, 8.5)], 1.3, GREEN); }
        "ob" => g.badge("OB", Color32::from_rgb(0x6a, 0x4f, 0xb5)),
        "fb" => g.badge("FB", BLUE),
        "fc" => g.badge("FC", Color32::from_rgb(0x1f, 0x8a, 0x5a)),
        "db" => g.badge("DB", Color32::from_rgb(0xc8, 0x7a, 0x14)),
        "tags" | "hmitags" => { g.frame(1.5, 2.5, 13.0, 11.0, Color32::WHITE, ink()); g.fill(1.5, 2.5, 13.0, 2.5, if name == "tags" { TEAL } else { BLUE }); for i in 0..3 { g.line(&[(3.0, 7.0 + i as f32 * 2.2), (13.0, 7.0 + i as f32 * 2.2)], 0.8, GREY); } }
        "watch" | "glasses" => { g.circle(4.5, 9.0, 3.0, Color32::from_rgb(0xd5, 0xec, 0xf9), ink()); g.circle(11.5, 9.0, 3.0, Color32::from_rgb(0xd5, 0xec, 0xf9), ink()); g.line(&[(7.5, 8.5), (8.5, 8.5)], 1.2, ink()); g.line(&[(1.5, 8.0), (1.0, 5.5)], 1.0, ink()); g.line(&[(14.5, 8.0), (15.0, 5.5)], 1.0, ink()); }
        "screen" => { g.frame(1.5, 2.5, 13.0, 10.0, Color32::from_rgb(0xd6, 0xe9, 0xf6), BLUE); g.fill(3.0, 4.0, 4.0, 3.0, GREEN); g.fill(8.5, 4.0, 4.5, 1.5, GREY); g.fill(8.5, 6.5, 4.5, 1.5, GREY); }
        "conn" => { g.line(&[(1.0, 8.0), (5.0, 8.0)], 1.5, ink()); g.fill(5.0, 5.0, 3.0, 6.0, GREEN); g.fill(8.5, 5.0, 3.0, 6.0, GREY); g.line(&[(11.5, 8.0), (15.0, 8.0)], 1.5, ink()); }
        "alarm" => { g.poly(&[(8.0, 1.5), (11.5, 4.5), (12.5, 11.0), (3.5, 11.0), (4.5, 4.5)], YELLOW, Color32::from_rgb(0xb8, 0x8a, 0x10)); g.circle(8.0, 13.0, 1.6, Color32::from_rgb(0xb8, 0x8a, 0x10), Color32::from_rgb(0xb8, 0x8a, 0x10)); }
        "gear" | "props" => { g.circle(8.0, 8.0, 5.5, GREY, ink()); g.circle(8.0, 8.0, 2.2, Color32::WHITE, ink()); for (x, y) in [(8.0, 1.0), (8.0, 15.0), (1.0, 8.0), (15.0, 8.0)] { g.circle(x, y, 1.2, ink(), ink()); } }
        "new" | "page" => { g.poly(&[(3.0, 1.5), (10.0, 1.5), (13.0, 4.5), (13.0, 14.5), (3.0, 14.5)], Color32::WHITE, ink()); g.line(&[(10.0, 1.5), (10.0, 4.5), (13.0, 4.5)], 1.0, ink()); }
        "open" => { g.poly(&[(1.0, 4.0), (6.0, 4.0), (7.0, 5.5), (13.0, 5.5), (13.0, 13.0), (1.0, 13.0)], YELLOW, Color32::from_rgb(0xc9, 0x96, 0x1a)); g.poly(&[(3.0, 8.0), (15.5, 8.0), (13.0, 13.0), (1.0, 13.0)], Color32::from_rgb(0xf7, 0xd5, 0x6b), Color32::from_rgb(0xc9, 0x96, 0x1a)); }
        "save" => { g.frame(1.5, 1.5, 13.0, 13.0, BLUE, Color32::from_rgb(0x1d, 0x4f, 0x8f)); g.fill(4.0, 2.0, 8.0, 4.5, Color32::WHITE); g.fill(4.0, 9.0, 8.0, 5.0, Color32::from_rgb(0xd5, 0xe3, 0xf2)); }
        "print" => { g.frame(4.0, 1.5, 8.0, 4.0, Color32::WHITE, ink()); g.frame(1.5, 5.5, 13.0, 6.0, GREY, ink()); g.frame(4.0, 9.5, 8.0, 5.0, Color32::WHITE, ink()); }
        "cut" => { g.circle(4.5, 12.0, 2.3, Color32::WHITE, ink()); g.circle(11.5, 12.0, 2.3, Color32::WHITE, ink()); g.line(&[(5.5, 10.0), (11.0, 1.5)], 1.3, ink()); g.line(&[(10.5, 10.0), (5.0, 1.5)], 1.3, ink()); }
        "copy" => { g.frame(1.5, 1.5, 8.5, 10.0, Color32::WHITE, ink()); g.frame(6.0, 4.5, 8.5, 10.0, Color32::WHITE, ink()); }
        "paste" => { g.frame(2.0, 2.5, 10.0, 12.0, Color32::from_rgb(0xd9, 0xb3, 0x6b), Color32::from_rgb(0x8a, 0x64, 0x1c)); g.frame(5.0, 1.0, 4.0, 3.0, GREY, ink()); g.frame(7.0, 6.5, 7.5, 8.0, Color32::WHITE, ink()); }
        "del" | "net-del" => { g.line(&[(3.0, 3.0), (13.0, 13.0)], 2.2, RED); g.line(&[(13.0, 3.0), (3.0, 13.0)], 2.2, RED); }
        "undo" => { g.line(&[(13.5, 12.0), (13.5, 8.0), (11.5, 5.5), (4.5, 5.5)], 1.6, BLUE); g.poly(&[(1.5, 5.5), (5.5, 2.5), (5.5, 8.5)], BLUE, BLUE); }
        "redo" => { g.line(&[(2.5, 12.0), (2.5, 8.0), (4.5, 5.5), (11.5, 5.5)], 1.6, BLUE); g.poly(&[(14.5, 5.5), (10.5, 2.5), (10.5, 8.5)], BLUE, BLUE); }
        "compile" => { g.frame(2.0, 1.5, 10.0, 13.0, Color32::WHITE, ink()); for i in 0..3 { g.line(&[(4.0, 4.5 + i as f32 * 2.5), (10.0, 4.5 + i as f32 * 2.5)], 0.8, GREY); } g.line(&[(8.0, 11.5), (10.0, 13.5), (15.0, 7.5)], 1.8, GREEN); }
        "download" => { g.frame(2.0, 10.5, 12.0, 4.0, GREY, ink()); g.line(&[(8.0, 1.0), (8.0, 9.0)], 2.0, GREEN); g.poly(&[(4.5, 6.0), (11.5, 6.0), (8.0, 10.0)], GREEN, GREEN); }
        "upload" => { g.frame(2.0, 10.5, 12.0, 4.0, GREY, ink()); g.line(&[(8.0, 3.0), (8.0, 10.0)], 2.0, BLUE); g.poly(&[(4.5, 5.0), (11.5, 5.0), (8.0, 1.0)], BLUE, BLUE); }
        "simstart" => { g.frame(1.0, 2.5, 12.0, 9.0, Color32::from_rgb(0xdd, 0xe3, 0xe8), ink()); g.circle(11.5, 11.5, 4.0, GREEN, GREEN); g.poly(&[(10.3, 9.5), (13.8, 11.5), (10.3, 13.5)], Color32::WHITE, Color32::WHITE); }
        "simstop" => { g.frame(1.0, 2.5, 12.0, 9.0, Color32::from_rgb(0xdd, 0xe3, 0xe8), ink()); g.circle(11.5, 11.5, 4.0, RED, RED); g.fill(10.0, 10.0, 3.0, 3.0, Color32::WHITE); }
        "online" => { g.fill(1.0, 6.0, 5.0, 4.0, ORANGE()); g.fill(10.0, 6.0, 5.0, 4.0, ORANGE()); g.line(&[(6.0, 8.0), (10.0, 8.0)], 2.0, ORANGE()); }
        "offline" => { g.fill(1.0, 6.0, 5.0, 4.0, GREY); g.fill(10.0, 6.0, 5.0, 4.0, GREY); g.line(&[(6.0, 8.0), (7.5, 8.0)], 2.0, GREY); g.line(&[(8.5, 8.0), (10.0, 8.0)], 2.0, GREY); }
        "accdev" => { g.circle(7.0, 7.0, 4.5, Color32::WHITE, ink()); g.line(&[(10.5, 10.5), (14.5, 14.5)], 2.0, ink()); }
        "cpurun" => { g.circle(8.0, 8.0, 6.0, GREEN, GREEN); g.poly(&[(6.0, 4.5), (11.5, 8.0), (6.0, 11.5)], Color32::WHITE, Color32::WHITE); }
        "cpustop" => { g.circle(8.0, 8.0, 6.0, RED, RED); g.fill(5.5, 5.5, 5.0, 5.0, Color32::WHITE); }
        "modify" => { g.line(&[(3.0, 13.0), (12.0, 4.0)], 2.5, ORANGE()); g.poly(&[(2.0, 14.0), (2.5, 11.5), (4.5, 13.5)], ink(), ink()); }
        "ok" | "same" => { g.circle(8.0, 8.0, 6.5, GREEN, GREEN); g.line(&[(4.5, 8.0), (7.0, 10.5), (11.5, 5.5)], 1.8, Color32::WHITE); }
        "warn" => { g.poly(&[(8.0, 1.5), (15.0, 14.0), (1.0, 14.0)], YELLOW, Color32::from_rgb(0xb8, 0x8a, 0x10)); g.text(8.0, 9.5, "!", 9.0, ink()); }
        "err" => { g.circle(8.0, 8.0, 6.5, RED, RED); g.line(&[(5.5, 5.5), (10.5, 10.5)], 1.8, Color32::WHITE); g.line(&[(10.5, 5.5), (5.5, 10.5)], 1.8, Color32::WHITE); }
        "info" => { g.circle(8.0, 8.0, 6.5, BLUE, BLUE); g.text(8.0, 8.5, "i", 10.0, Color32::WHITE); }
        "diff" => { g.circle(5.5, 8.0, 4.5, ORANGE(), ORANGE()); g.circle(10.5, 8.0, 4.5, BLUE, BLUE); }
        "offl" => { g.circle(8.0, 8.0, 5.5, Color32::WHITE, GREY); }
        "instr" | "lad-box" | "tb-box" => { g.frame(3.5, 2.5, 9.0, 11.0, Color32::WHITE, ink()); g.line(&[(0.5, 6.0), (3.5, 6.0)], 1.0, ink()); g.line(&[(12.5, 6.0), (15.5, 6.0)], 1.0, ink()); g.text(8.0, 6.0, "??", 5.0, ink()); }
        "lad-no" | "lad-nc" | "lad-p" => { g.line(&[(0.5, 8.0), (6.0, 8.0)], 1.2, ink()); g.line(&[(10.0, 8.0), (15.5, 8.0)], 1.2, ink()); g.line(&[(6.0, 3.0), (6.0, 13.0)], 1.5, ink()); g.line(&[(10.0, 3.0), (10.0, 13.0)], 1.5, ink()); if name == "lad-nc" { g.line(&[(4.0, 12.5), (12.0, 3.5)], 1.2, ink()); } }
        "lad-coil" => { g.line(&[(0.5, 8.0), (5.0, 8.0)], 1.2, ink()); g.line(&[(11.0, 8.0), (15.5, 8.0)], 1.2, ink()); g.text(8.0, 7.6, "(  )", 11.0, ink()); }
        "lad-open" => { g.line(&[(1.0, 4.0), (15.0, 4.0)], 1.2, ink()); g.line(&[(3.0, 4.0), (3.0, 12.0), (9.0, 12.0)], 1.2, BLUE); g.poly(&[(9.0, 9.5), (13.0, 12.0), (9.0, 14.5)], BLUE, BLUE); }
        "lad-close" => { g.line(&[(1.0, 4.0), (15.0, 4.0)], 1.2, ink()); g.line(&[(2.0, 12.0), (13.0, 12.0), (13.0, 4.0)], 1.2, BLUE); g.poly(&[(10.5, 7.5), (13.0, 3.5), (15.5, 7.5)], BLUE, BLUE); }
        "lad-net" => { g.frame(1.5, 3.5, 13.0, 9.0, Color32::WHITE, ink()); g.line(&[(3.0, 8.0), (13.0, 8.0)], 1.0, GREEN); g.circle(12.5, 12.0, 3.5, GREEN, GREEN); g.line(&[(12.5, 10.3), (12.5, 13.7)], 1.3, Color32::WHITE); g.line(&[(10.8, 12.0), (14.2, 12.0)], 1.3, Color32::WHITE); }
        "tb-line" => g.line(&[(2.0, 13.0), (14.0, 3.0)], 1.6, ink()),
        "tb-rect" => g.frame(2.0, 4.0, 12.0, 8.0, Color32::from_rgb(0x9f, 0xc6, 0xe7), ink()),
        "tb-circle" => g.circle(8.0, 8.0, 6.0, Color32::from_rgb(0x9f, 0xc6, 0xe7), ink()),
        "tb-ellipse" => { g.p.add(Shape::ellipse_filled(g.pt(8.0, 8.0), Vec2::new(7.0, 4.5) * g.s, Color32::from_rgb(0x9f, 0xc6, 0xe7))); g.p.add(Shape::ellipse_stroke(g.pt(8.0, 8.0), Vec2::new(7.0, 4.5) * g.s, Stroke::new(1.0, ink()))); }
        "tb-text" => g.text(8.0, 8.0, "A", 14.0, BLUE),
        "tb-graphic" => { g.frame(1.5, 2.5, 13.0, 11.0, Color32::WHITE, ink()); g.poly(&[(2.5, 12.5), (6.5, 6.5), (9.5, 10.5), (11.0, 8.5), (13.5, 12.5)], GREEN, GREEN); g.circle(11.0, 5.5, 1.5, YELLOW, YELLOW); }
        "tb-io" => { g.frame(1.0, 4.0, 14.0, 8.0, Color32::WHITE, ink()); g.text(8.0, 8.0, "123", 6.5, ink()); }
        "tb-button" => { g.frame(1.0, 4.0, 14.0, 8.0, Color32::from_rgb(0xdf, 0xe5, 0xea), ink()); g.line(&[(4.0, 8.0), (12.0, 8.0)], 1.0, ink()); }
        "tb-symio" => { g.frame(1.0, 4.0, 14.0, 8.0, Color32::WHITE, ink()); g.poly(&[(10.0, 7.0), (14.0, 7.0), (12.0, 10.0)], ink(), ink()); g.line(&[(3.0, 8.0), (8.0, 8.0)], 1.0, ink()); }
        "tb-switch" => { g.fill(1.0, 5.0, 14.0, 6.0, GREEN); g.circle(12.0, 8.0, 3.0, Color32::WHITE, ink()); }
        "tb-bar" => { g.frame(5.0, 1.5, 6.0, 13.0, Color32::WHITE, ink()); g.fill(5.5, 8.0, 5.0, 6.0, GREEN); }
        "tb-gauge" => { g.circle(8.0, 8.5, 6.5, Color32::WHITE, ink()); g.line(&[(8.0, 8.5), (12.0, 4.5)], 1.4, RED); }
        "tb-slider" => { g.line(&[(1.0, 8.0), (15.0, 8.0)], 1.5, ink()); g.fill(6.0, 4.0, 3.0, 8.0, BLUE); }
        "tb-date" => { g.frame(1.5, 2.5, 13.0, 11.5, Color32::WHITE, ink()); g.fill(1.5, 2.5, 13.0, 3.0, RED); for i in 0..3 { g.fill(3.5 + i as f32 * 3.5, 7.5, 2.0, 2.0, GREY); } }
        "tb-alarm" => { g.frame(1.0, 2.0, 14.0, 12.0, Color32::WHITE, ink()); for i in 0..3 { g.line(&[(3.0, 5.0 + i as f32 * 3.0), (13.0, 5.0 + i as f32 * 3.0)], 1.2, if i == 0 { RED } else { GREY }); } }
        "tb-trend" => { g.frame(1.0, 2.0, 14.0, 12.0, Color32::WHITE, ink()); g.line(&[(2.5, 11.5), (6.0, 7.0), (9.0, 9.5), (13.5, 4.0)], 1.3, BLUE); }
        "front" => { g.frame(1.5, 1.5, 8.0, 8.0, GREY, ink()); g.frame(6.5, 6.5, 8.0, 8.0, BLUE, ink()); }
        "back" => { g.frame(6.5, 6.5, 8.0, 8.0, BLUE, ink()); g.frame(1.5, 1.5, 8.0, 8.0, GREY, ink()); }
        "grid" => { for i in 0..4 { let v = 2.0 + i as f32 * 4.0; g.line(&[(v, 1.0), (v, 15.0)], 0.7, GREY); g.line(&[(1.0, v), (15.0, v)], 0.7, GREY); } }
        "portal" | "start" => { g.circle(8.0, 8.0, 6.5, TEAL, TEAL); g.poly(&[(6.0, 4.5), (11.5, 8.0), (6.0, 11.5)], Color32::WHITE, Color32::WHITE); }
        "overview" => { for (x, y) in [(1.5, 1.5), (8.5, 1.5), (1.5, 8.5), (8.5, 8.5)] { g.frame(x, y, 6.0, 6.0, Color32::WHITE, GREY); } }
        "pv-dev" => { g.frame(1.0, 2.0, 6.0, 5.0, Color32::TRANSPARENT, Color32::WHITE); g.frame(9.0, 2.0, 6.0, 5.0, Color32::TRANSPARENT, Color32::WHITE); g.frame(5.0, 10.0, 6.0, 5.0, Color32::TRANSPARENT, Color32::WHITE); g.line(&[(4.0, 7.0), (4.0, 8.5), (12.0, 8.5), (12.0, 7.0)], 1.2, Color32::WHITE); }
        "pv-plc" => { g.line(&[(1.0, 2.0), (1.0, 14.0)], 1.4, Color32::WHITE); g.line(&[(1.0, 5.0), (5.0, 5.0)], 1.2, Color32::WHITE); g.line(&[(5.0, 2.5), (5.0, 7.5)], 1.4, Color32::WHITE); g.line(&[(8.0, 2.5), (8.0, 7.5)], 1.4, Color32::WHITE); g.line(&[(8.0, 5.0), (15.0, 5.0)], 1.2, Color32::WHITE); g.line(&[(1.0, 11.0), (15.0, 11.0)], 1.2, Color32::WHITE); }
        "pv-hmi" => { g.frame(1.0, 2.5, 14.0, 10.0, Color32::TRANSPARENT, Color32::WHITE); g.fill(6.0, 13.0, 4.0, 1.5, Color32::WHITE); }
        "pv-motion" => { g.circle(8.0, 8.0, 6.0, Color32::TRANSPARENT, Color32::WHITE); g.line(&[(8.0, 8.0), (11.5, 4.5)], 1.6, Color32::WHITE); }
        _ => { g.frame(3.0, 1.5, 10.0, 13.0, Color32::WHITE, GREY); }
    }
}

#[allow(non_snake_case)]
fn ORANGE() -> Color32 { Color32::from_rgb(0xf3, 0x9a, 0x1e) }
