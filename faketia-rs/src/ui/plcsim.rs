//! PLCSIM window: operating mode, LEDs, and an I/O panel to drive inputs and watch outputs.

use egui::{Align2, Color32, Context, FontId, Rect, RichText, Sense, Stroke, Vec2};

use crate::app::App;
use crate::model::Plc;
use crate::plc::{rd_bytes, Mode};
use crate::types::{Addr, Value};
use crate::ui::{dialogs, icons, theme};

struct Chan { a: Addr, ty: String, name: String }

fn channels(plc: &Plc, area: char, word: bool) -> Vec<Chan> {
    let mut out: Vec<Chan> = vec![];
    let tag_for = |a: &Addr| plc.all_tags().find(|t| Addr::parse(&t.addr).map(|x| x == *a).unwrap_or(false)).map(|t| (t.name.clone(), t.ty.clone()));
    let push = |out: &mut Vec<Chan>, a: Addr| {
        if out.iter().any(|c| c.a == a) { return; }
        let (name, ty) = tag_for(&a).unwrap_or((String::new(), if word { "Int".into() } else { "Bool".into() }));
        out.push(Chan { a, ty, name });
    };
    if word {
        let (n, start) = if area == 'I' { (plc.io.ai, plc.io.ai_start) } else { (plc.io.aq, plc.io.aq_start) };
        for k in 0..n as usize { push(&mut out, Addr { area, size: 'W', byte: start + k * 2, bit: 0 }); }
    } else {
        let (n, start) = if area == 'I' { (plc.io.di, plc.io.di_start) } else { (plc.io.dq, plc.io.dq_start) };
        for k in 0..n as usize { push(&mut out, Addr { area, size: 'X', byte: start + k / 8, bit: (k % 8) as u8 }); }
    }
    for t in plc.all_tags() {
        if let Some(a) = Addr::parse(&t.addr) {
            if a.area == area && ((word && a.size == 'W') || (!word && a.size == 'X')) { push(&mut out, a); }
        }
    }
    out.sort_by_key(|c| (c.a.byte, c.a.bit));
    out
}

pub fn windows(app: &mut App, ctx: &Context) {
    let ids: Vec<String> = app.core.simwins.iter().cloned().collect();
    for id in ids {
        let Some(dev) = app.core.proj.as_ref().and_then(|p| p.dev(&id)).cloned() else { app.core.simwins.remove(&id); continue };
        if !app.core.sims.contains_key(&id) { app.core.simwins.remove(&id); continue; }
        let mut open = true;
        let screen = ctx.content_rect();
        egui::Window::new(format!("PLCSIM - {}", dev.name)).id(egui::Id::unique(("plcsim", &id))).open(&mut open).default_size([390.0, 560.0]).default_pos([screen.right() - 420.0, 70.0]).resizable(true).collapsible(true)
            .frame(egui::Frame::window(&ctx.global_style()).inner_margin(0))
            .show(ctx, |ui| {
                let plc = dev.plc().unwrap();
                let mut mres = false;
                {
                    let sim = app.core.sims.get_mut(&id).unwrap();
                    // header
                    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().max(380.0), 104.0), Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(r, 0, Color32::from_rgb(0x2f, 0x44, 0x53));
                    icons::paint(p, Rect::from_min_size(r.min + Vec2::new(12.0, 30.0), Vec2::splat(40.0)), "plc");
                    let tx = r.left() + 64.0;
                    let lc = Color32::from_rgb(0xcf, 0xe7, 0xee);
                    p.text(egui::pos2(tx, r.top() + 14.0), Align2::LEFT_CENTER, &sim.name, FontId::proportional(14.0), Color32::WHITE);
                    p.text(egui::pos2(tx, r.top() + 30.0), Align2::LEFT_CENTER, &sim.model, FontId::proportional(11.5), lc);
                    p.text(egui::pos2(tx, r.top() + 44.0), Align2::LEFT_CENTER, format!("IP {}", sim.ip), FontId::proportional(11.5), lc);
                    let run = sim.state == Mode::Run;
                    p.text(egui::pos2(tx, r.top() + 64.0), Align2::LEFT_CENTER, if run { "RUN" } else { "STOP" }, FontId::proportional(20.0), if run { Color32::from_rgb(0x55, 0xe0, 0x55) } else { theme::orange() });
                    let cyc = if run { format!("Cycle: {:.2} ms (max {:.2} ms)\nScans: {}", sim.cyc_last, sim.cyc_max, sim.scan) } else if sim.prog.is_some() { "Program loaded".into() } else { "No program loaded".into() };
                    p.text(egui::pos2(tx, r.top() + 88.0), Align2::LEFT_CENTER, cyc, FontId::proportional(10.5), lc);
                    let lx = r.right() - 160.0;
                    for (i, (label, c)) in [("RUN/STOP", if run { Color32::from_rgb(0x33, 0xdd, 0x33) } else { theme::orange() }), ("ERROR", if sim.error { Color32::from_rgb(0xff, 0x44, 0x44) } else { Color32::from_rgb(0x44, 0x4c, 0x52) }), ("MAINT", Color32::from_rgb(0x44, 0x4c, 0x52))].iter().enumerate() {
                        let y = r.top() + 30.0 + i as f32 * 15.0;
                        p.rect(Rect::from_min_size(egui::pos2(lx, y - 4.0), Vec2::new(14.0, 8.0)), 1, *c, Stroke::new(1.0, Color32::BLACK), egui::StrokeKind::Inside);
                        p.text(egui::pos2(lx + 20.0, y), Align2::LEFT_CENTER, *label, FontId::proportional(10.5), Color32::WHITE);
                    }
                    let bx = r.right() - 70.0;
                    let b1 = crate::ui::place(ui, Rect::from_min_size(egui::pos2(bx, r.top() + 14.0), Vec2::new(60.0, 22.0)), egui::Button::new("RUN"));
                    let b2 = crate::ui::place(ui, Rect::from_min_size(egui::pos2(bx, r.top() + 40.0), Vec2::new(60.0, 22.0)), egui::Button::new("STOP"));
                    let b3 = crate::ui::place(ui, Rect::from_min_size(egui::pos2(bx, r.top() + 66.0), Vec2::new(60.0, 22.0)), egui::Button::new("MRES"));
                    if b1.clicked() { sim.set_mode(true, false); }
                    if b2.clicked() { sim.set_mode(false, false); }
                    if b3.clicked() { mres = true; }
                }
                if mres { app.core.dialogs.push(dialogs::Dialog::confirm("MRES", "Perform a memory reset (MRES)? The program will be deleted from the simulated CPU.", "MRES", dialogs::ConfirmAct::Mres(id.clone()))); }
                let sim = app.core.sims.get_mut(&id).unwrap();
                egui::ScrollArea::vertical().id_salt(("simio", &id)).auto_shrink([false, false]).show(ui, |ui| {
                    egui::Frame::new().inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                        let head = |ui: &mut egui::Ui, t: &str| { ui.add_space(6.0); ui.label(RichText::new(t).strong().color(theme::teal())); };
                        head(ui, "Digital inputs (click to switch)");
                        for c in channels(plc, 'I', false) {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(c.a.to_string()).monospace().color(theme::muted()));
                                ui.add_sized([150.0, 20.0], egui::Label::new(if c.name.is_empty() { String::new() } else { format!("\"{}\"", c.name) }).truncate());
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let on = sim.get_input(&c.a, "Bool").truthy();
                                    let (r, sw) = ui.allocate_exact_size(Vec2::new(38.0, 18.0), Sense::click());
                                    ui.painter().rect_filled(r, 9, if on { theme::green() } else { Color32::from_rgb(0xb5, 0xbe, 0xc6) });
                                    ui.painter().circle_filled(egui::pos2(if on { r.right() - 9.0 } else { r.left() + 9.0 }, r.center().y), 7.0, Color32::WHITE);
                                    if sw.clicked() { sim.set_input(&c.a, "Bool", &Value::Bool(!on)); }
                                    let pb = ui.add(egui::Button::new("push").sense(Sense::click_and_drag()));
                                    if pb.is_pointer_button_down_on() { sim.set_input(&c.a, "Bool", &Value::Bool(true)); }
                                    else if pb.drag_stopped() || pb.clicked() { sim.set_input(&c.a, "Bool", &Value::Bool(false)); }
                                });
                            });
                        }
                        let ai = channels(plc, 'I', true);
                        if !ai.is_empty() {
                            head(ui, "Analog inputs (0..27648)");
                            for c in ai {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(c.a.to_string()).monospace().color(theme::muted()));
                                    ui.add_sized([110.0, 20.0], egui::Label::new(if c.name.is_empty() { String::new() } else { format!("\"{}\"", c.name) }).truncate());
                                    let mut v = sim.get_input(&c.a, &c.ty).as_i64();
                                    let s = ui.add(egui::Slider::new(&mut v, 0..=27648).show_value(false));
                                    let n = ui.add(egui::DragValue::new(&mut v).range(-32768..=32767));
                                    if s.changed() || n.changed() { sim.set_input(&c.a, &c.ty, &Value::Int(v)); }
                                });
                            }
                        }
                        head(ui, "Digital outputs");
                        for c in channels(plc, 'Q', false) {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(c.a.to_string()).monospace().color(theme::muted()));
                                ui.add_sized([150.0, 20.0], egui::Label::new(if c.name.is_empty() { String::new() } else { format!("\"{}\"", c.name) }).truncate());
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let on = rd_bytes(&sim.mem.q, &c.a, "Bool").truthy();
                                    let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                                    ui.painter().circle(r.center(), 8.0, if on { Color32::from_rgb(0x33, 0xdd, 0x33) } else { Color32::from_rgb(0x55, 0x5e, 0x66) }, Stroke::new(1.0, Color32::from_rgb(0x22, 0x2a, 0x30)));
                                });
                            });
                        }
                        let aq = channels(plc, 'Q', true);
                        if !aq.is_empty() {
                            head(ui, "Analog outputs");
                            for c in aq {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(c.a.to_string()).monospace().color(theme::muted()));
                                    ui.add_sized([150.0, 20.0], egui::Label::new(if c.name.is_empty() { String::new() } else { format!("\"{}\"", c.name) }).truncate());
                                    ui.label(rd_bytes(&sim.mem.q, &c.a, &c.ty).to_string());
                                });
                            }
                        }
                    });
                });
            });
        if !open { app.core.simwins.remove(&id); }
    }
}
