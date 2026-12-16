//! HMI runtime simulation windows ("RT Simulator").

use egui::{Align2, Color32, Context, FontId, Pos2, Rect, Sense, Vec2};

use crate::app::{App, Core};
use crate::hmi::{self, Runtime};
use crate::model::Item;
use crate::ui::theme;
use crate::types::Value;
use crate::ui::hmi_draw::{self, Look};

pub fn windows(app: &mut App, ctx: &Context) {
    let ids: Vec<String> = app.core.rts.keys().cloned().collect();
    for id in ids {
        let title = app.core.rts.get(&id).map(|r| format!("RT Simulator - {}", r.dev.name)).unwrap_or_default();
        let mut open = true;
        egui::Window::new(title).id(egui::Id::unique(("rt", &id))).open(&mut open).default_pos([60.0, 50.0]).resizable(false).collapsible(true)
            .frame(egui::Frame::window(&ctx.global_style()).inner_margin(0).fill(Color32::from_rgb(0x8d, 0x99, 0xa4)))
            .show(ctx, |ui| runtime_ui(&mut app.core, ui, &id));
        if !open { app.core.rts.remove(&id); }
    }
}

fn runtime_ui(core: &mut Core, ui: &mut egui::Ui, id: &str) {
    let Core { rts, sims, proj, .. } = core;
    let Some(rt) = rts.get_mut(id) else { return };
    let Some(p) = proj.as_ref() else { return };
    let h = rt.dev.hmi().unwrap().clone();
    let screen_max = ui.ctx().content_rect();
    let z = ((screen_max.width() - 140.0) / (h.w as f32 + 60.0)).min((screen_max.height() - 180.0) / (h.h as f32 + 120.0)).min(1.0) as f32;
    let border = 26.0;
    let size = Vec2::new(h.w as f32 * z + border * 2.0 + 20.0, h.h as f32 * z + border * 2.0 + if h.keys > 0.0 { 44.0 } else { 0.0 } + 20.0);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let (_, disp) = hmi_draw::bezel(ui.painter(), area.min + Vec2::splat(10.0), h.w as f32, h.h as f32, z, h.keys as u32, &rt.dev.model);
    let Some(scr) = rt.screen().cloned() else { return };
    ui.painter().rect_filled(disp, 0, crate::ui::theme::hex(&scr.bg));
    let painter = ui.painter().with_clip_rect(disp);
    let blink = (rt.t0.elapsed().as_millis() / 400) % 2 == 0;
    let now = rt.t0.elapsed().as_secs_f64();
    let alarms = rt.alarm_list();
    let any_released = ui.input(|i| i.pointer.any_released());
    let mut pending_fns: Vec<(Vec<crate::model::FnCall>, &'static str)> = vec![];
    let mut writes: Vec<(String, Value)> = vec![];
    for it in &scr.items {
        let r = Rect::from_min_size(disp.min + Vec2::new(it.x as f32, it.y as f32) * z, Vec2::new(it.w as f32, it.h.max(1.0) as f32) * z);
        let tag = it.ps("tag");
        let value = if tag.is_empty() { None } else { rt.val(&tag, p, sims) };
        let ty = rt.tag_type(&tag);
        let anim = { let mut f = |n: &str| rt.val(n, p, sims); hmi::anim_state(it, &mut f) };
        let editing = rt.edit.as_ref().filter(|(i, t)| *i == it.id && !t.starts_with('\u{0}')).map(|(_, t)| t.clone());
        let trend = rt.trends.get(&it.id).cloned();
        let look = Look { rt: true, value: value.clone(), ty: ty.clone(), anim: anim.clone(), blink, pressed: rt.pressed.as_deref() == Some(it.id.as_str()), editing: editing.as_deref(), alarms: &alarms, trend: trend.as_ref(), now };
        hmi_draw::paint(&painter, r, z, it, &look);
        if !anim.visible || it.visible == Some(false) { continue; }
        // interaction
        let has_ev = !it.ev.click.is_empty() || !it.ev.press.is_empty() || !it.ev.release.is_empty();
        let resp = ui.interact(r.intersect(disp), ui.scope_id().with(("rti", &it.id)), Sense::click_and_drag());
        if has_ev || it.ty == "button" {
            if (resp.is_pointer_button_down_on() || resp.clicked()) && rt.pressed.is_none() {
                rt.pressed = Some(it.id.clone());
                pending_fns.push((it.ev.press.clone(), "press"));
                // press and release within one frame: keep it pressed briefly so the PLC sees it
                rt.release_at = if resp.is_pointer_button_down_on() { None } else { Some(std::time::Instant::now() + std::time::Duration::from_millis(120)) };
            }
            let tap_done = rt.release_at.map(|t| std::time::Instant::now() >= t).unwrap_or(false);
            if ((any_released && rt.release_at.is_none()) || tap_done) && rt.pressed.as_deref() == Some(it.id.as_str()) {
                rt.pressed = None;
                let tapped = rt.release_at.take().is_some();
                let sbwp: Vec<_> = it.ev.press.iter().filter(|f| f.func == "SetBitWhileKeyPressed").cloned().collect();
                pending_fns.push((sbwp, "release"));
                pending_fns.push((it.ev.release.clone(), "release"));
                if tapped || resp.hovered() || resp.clicked() { pending_fns.push((it.ev.click.clone(), "click")); }
            }
        }
        match it.ty.as_str() {
            "iofield" if it.ps("mode") != "out" => {
                if editing.is_some() {
                    let mut text = editing.unwrap();
                    let er = crate::ui::place(ui, r, egui::TextEdit::singleline(&mut text).font(FontId::monospace((it.pf("size") as f32 * z).max(8.0))).align(egui::Align2::RIGHT_CENTER).id_salt(("rtedit", &it.id)));
                    er.request_focus();
                    let (enter, esc) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
                    if esc || er.lost_focus() && !enter { rt.edit = None; }
                    else if enter {
                        rt.edit = None;
                        match hmi::parse_input(&text, it, &ty) { Ok(v) => writes.push((tag.clone(), v)), Err(e) => rt.flash(format!("Invalid input: {e}")) }
                    } else { rt.edit = Some((it.id.clone(), text)); }
                } else if resp.clicked() {
                    let cur = value.as_ref().map(|v| match v { Value::Real(f) => format!("{:.*}", it.pf("dec").max(0.0) as usize, f), o => o.to_string() }).unwrap_or_default();
                    rt.edit = Some((it.id.clone(), cur));
                }
            }
            "symio" if it.ps("mode") == "io" => {
                let menu_open = rt.edit.as_ref().map(|(i, t)| *i == it.id && t == "\u{0}menu").unwrap_or(false);
                if resp.clicked() { rt.edit = if menu_open { None } else { Some((it.id.clone(), "\u{0}menu".into())) }; }
                if menu_open {
                    let mut chosen: Option<Value> = None;
                    let ar = egui::Area::new(ui.scope_id().with(("symmenu", &it.id))).order(egui::Order::Foreground).fixed_pos(r.left_bottom()).show(ui.ctx(), |ui| {
                        egui::Frame::popup(ui.style()).show(ui, |ui| {
                            ui.set_min_width(r.width());
                            for (v, t) in hmi::parse_list(&it.ps("list")) {
                                if ui.add(egui::Button::new(t).frame(false)).clicked() { chosen = Some(if ty == "Bool" { Value::Bool(v != 0) } else { Value::Int(v) }); }
                            }
                        });
                    });
                    if let Some(v) = chosen { writes.push((tag.clone(), v)); rt.edit = None; }
                    else if ui.input(|i| i.pointer.any_click()) && !ar.response.hovered() && !resp.hovered() { rt.edit = None; }
                }
            }
            "switch" => { if resp.clicked() { writes.push((tag.clone(), Value::Bool(!value.as_ref().map(|v| v.truthy()).unwrap_or(false)))); } }
            "slider" => {
                if resp.dragged() || resp.clicked() {
                    if let Some(pp) = resp.interact_pointer_pos() {
                        let f = ((pp.x - r.left() - 8.0) / (r.width() - 16.0)).clamp(0.0, 1.0) as f64;
                        let (mn, mx) = (it.pf("min"), it.pf("max"));
                        writes.push((tag.clone(), Value::Real(mn + (mx - mn) * f)));
                    }
                }
            }
            "alarmview" => {
                let br = Rect::from_min_size(Pos2::new(r.right() - 56.0 * z, r.bottom() - 26.0 * z), Vec2::new(50.0 * z, 22.0 * z));
                if resp.clicked() && resp.interact_pointer_pos().map(|pp| br.contains(pp)).unwrap_or(false) { rt.ack_all(); }
            }
            _ => {}
        }
    }
    for (fns, phase) in pending_fns { rt.run_fns(&fns, phase, p, sims); }
    for (t, v) in writes { rt.write(&t, v, p, sims); }
    // flash message
    if let Some((m, t)) = rt.msg.clone() {
        if t.elapsed().as_secs_f32() < 3.0 {
            let mr = Rect::from_center_size(Pos2::new(disp.center().x, disp.top() + 16.0), Vec2::new(disp.width().min(620.0), 22.0));
            ui.painter().rect(mr, 2, Color32::from_rgb(0xff, 0xf3, 0xcd), egui::Stroke::new(1.0, Color32::from_rgb(0xcc, 0x99, 0x00)), egui::StrokeKind::Inside);
            ui.painter().text(mr.center(), Align2::CENTER_CENTER, m, FontId::proportional(12.0), Color32::from_rgb(0x33, 0x33, 0x33));
        } else { rt.msg = None; }
    }
    // status line
    let status: Vec<String> = h.connections.iter().map(|c| {
        let pl = p.dev(&c.plc_id);
        let st = match sims.get(&c.plc_id) { Some(s) => if s.state == crate::plc::Mode::Run { "connected (CPU RUN)" } else { "connected (CPU STOP)" }, None => "NO CONNECTION - start the PLC simulation" };
        format!("{} \u{2192} {}: {st}", c.name, pl.map(|x| x.name.clone()).unwrap_or("?".into()))
    }).collect();
    egui::Frame::new().fill(theme::toolbar()).inner_margin(egui::Margin::symmetric(8, 3)).show(ui, |ui| {
        ui.set_width(size.x - 16.0);
        ui.label(egui::RichText::new(if status.is_empty() { "No PLC connection configured (internal tags only).".to_string() } else { status.join("   |   ") }).size(11.5));
    });
    if rt.stop { return; }
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
    let _: Option<&Item> = None;
    let _ = Runtime::new;
}
