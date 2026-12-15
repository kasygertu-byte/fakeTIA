//! Device configuration, network view, online & diagnostics, HMI runtime settings.

use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::app::{Action, Core, Ed, EdKind, Sel};
use crate::model::{DevType, Plc, Pos, Tag};
use crate::plc::Mode;
use crate::ui::{icons, theme};

/// Live LED state for the CPU picture: (input image, output image, running, error)
pub struct Leds<'a> { pub i: &'a [u8], pub q: &'a [u8], pub run: bool, pub err: bool, pub di_start: usize, pub dq_start: usize }

/// Picture of a compact CPU.
pub fn paint_plc(p: &egui::Painter, r: Rect, model: &str, leds: Option<Leds>) {
    p.rect(r, 3, Color32::from_rgb(0x3d, 0x46, 0x4e), Stroke::new(1.5, Color32::from_rgb(0x22, 0x28, 0x2d)), StrokeKind::Inside);
    let tb = Rect::from_min_size(r.min + Vec2::new(4.0, 4.0), Vec2::new(r.width() - 8.0, r.height() * 0.13));
    p.rect_filled(tb, 1, Color32::from_rgb(0x25, 0x2b, 0x30));
    for k in 0..((tb.width() / 9.0) as usize) { p.rect_filled(Rect::from_min_size(tb.min + Vec2::new(3.0 + k as f32 * 9.0, 3.0), Vec2::new(6.0, tb.height() - 6.0)), 1, Color32::from_rgb(0x58, 0x62, 0x6b)); }
    let bb = Rect::from_min_size(Pos2::new(r.left() + 4.0, r.bottom() - 4.0 - r.height() * 0.13), Vec2::new(r.width() - 8.0, r.height() * 0.13));
    p.rect_filled(bb, 1, Color32::from_rgb(0x25, 0x2b, 0x30));
    for k in 0..((bb.width() / 9.0) as usize) { p.rect_filled(Rect::from_min_size(bb.min + Vec2::new(3.0 + k as f32 * 9.0, 3.0), Vec2::new(6.0, bb.height() - 6.0)), 1, Color32::from_rgb(0x58, 0x62, 0x6b)); }
    let face = Rect::from_min_max(Pos2::new(r.left() + 8.0, tb.bottom() + 6.0), Pos2::new(r.right() - 8.0, bb.top() - 6.0));
    p.rect_filled(face, 2, Color32::from_rgb(0xc9, 0xd0, 0xd6));
    let s = face.height() / 100.0;
    let (run, err) = leds.as_ref().map(|l| (Some(l.run), l.err)).unwrap_or((None, false));
    for (i, (label, on)) in [("RUN/STOP", run.map(|r| if r { Color32::from_rgb(0x33, 0xcc, 0x33) } else { Color32::from_rgb(0xf0, 0xa0, 0x20) })), ("ERROR", if err { Some(Color32::from_rgb(0xee, 0x33, 0x33)) } else { None }), ("MAINT", None)].iter().enumerate() {
        let x = face.left() + 6.0 + i as f32 * face.width() * 0.32;
        let lr = Rect::from_min_size(Pos2::new(x, face.top() + 6.0 * s), Vec2::new(10.0 * s.max(0.6), 6.0 * s.max(0.6)));
        p.rect_filled(lr, 1, on.unwrap_or(Color32::from_rgb(0x55, 0x5e, 0x66)));
        p.text(Pos2::new(lr.right() + 3.0, lr.center().y), Align2::LEFT_CENTER, *label, FontId::proportional((7.0 * s).max(6.0)), Color32::from_rgb(0x22, 0x22, 0x22));
    }
    let short: String = model.trim_start_matches("CPU ").split(' ').next().unwrap_or("").to_string();
    p.text(Pos2::new(face.center().x - face.width() * 0.08, face.top() + 30.0 * s), Align2::CENTER_CENTER, format!("CPU {short}"), FontId::proportional((15.0 * s).max(8.0)), Color32::from_rgb(0x1d, 0x2a, 0x33));
    p.text(Pos2::new(face.center().x - face.width() * 0.08, face.top() + 44.0 * s), Align2::CENTER_CENTER, model.split(' ').skip(2).collect::<Vec<_>>().join(" "), FontId::proportional((9.0 * s).max(6.0)), Color32::from_rgb(0x44, 0x4e, 0x58));
    // port
    p.rect(Rect::from_min_size(Pos2::new(face.right() - 22.0 * s.max(0.6), face.top() + 26.0 * s), Vec2::new(16.0 * s.max(0.6), 12.0 * s.max(0.6))), 1, Color32::from_rgb(0x88, 0x94, 0x9e), Stroke::new(1.0, Color32::from_rgb(0x33, 0x33, 0x33)), StrokeKind::Inside);
    // I/O LEDs
    for (row, (label, n, buf, start)) in [("DI", 14usize, leds.as_ref().map(|l| l.i), leds.as_ref().map(|l| l.di_start).unwrap_or(0)), ("DQ", 10usize, leds.as_ref().map(|l| l.q), leds.as_ref().map(|l| l.dq_start).unwrap_or(0))].iter().enumerate() {
        let y = face.top() + (62.0 + row as f32 * 18.0) * s;
        p.text(Pos2::new(face.left() + 6.0, y), Align2::LEFT_CENTER, *label, FontId::proportional((8.0 * s).max(6.0)), Color32::from_rgb(0x22, 0x22, 0x22));
        for k in 0..*n {
            let on = buf.map(|b| b.get(start + k / 8).map(|x| (x >> (k % 8)) & 1 == 1).unwrap_or(false)).unwrap_or(false);
            let lr = Rect::from_min_size(Pos2::new(face.left() + 22.0 + k as f32 * (face.width() - 30.0) / 14.0, y - 3.0 * s.max(0.6)), Vec2::new(6.0 * s.max(0.6), 6.0 * s.max(0.6)));
            p.rect_filled(lr, 1, if on { Color32::from_rgb(0x33, 0xdd, 0x33) } else { Color32::from_rgb(0x55, 0x5e, 0x66) });
        }
    }
}

/// Picture of a panel.
pub fn paint_hmi(p: &egui::Painter, r: Rect, model: &str, keys: u32) {
    p.rect(r, 8, Color32::from_rgb(0x3a, 0x40, 0x46), Stroke::new(1.5, Color32::from_rgb(0x22, 0x26, 0x2a)), StrokeKind::Inside);
    let kh = if keys > 0 { r.height() * 0.14 } else { 0.0 };
    let d = Rect::from_min_max(r.min + Vec2::splat(r.width() * 0.06), Pos2::new(r.right() - r.width() * 0.06, r.bottom() - r.width() * 0.06 - kh));
    p.rect_filled(d, 1, Color32::from_rgb(0xd6, 0xe9, 0xf6));
    p.rect_filled(Rect::from_min_size(d.min, Vec2::new(d.width(), d.height() * 0.15)), 0, Color32::from_rgb(0x2d, 0x4a, 0x5c));
    p.rect_filled(Rect::from_min_size(d.min + Vec2::new(d.width() * 0.08, d.height() * 0.3), Vec2::new(d.width() * 0.25, d.height() * 0.18)), 1, Color32::from_rgb(0x7b, 0xd0, 0x7b));
    p.rect_filled(Rect::from_min_size(d.min + Vec2::new(d.width() * 0.08, d.height() * 0.55), Vec2::new(d.width() * 0.25, d.height() * 0.18)), 1, Color32::from_rgb(0xf0, 0x80, 0x80));
    for k in 0..keys { let kw = d.width() / keys as f32; p.rect_filled(Rect::from_min_size(Pos2::new(d.left() + k as f32 * kw + kw * 0.15, d.bottom() + kh * 0.35), Vec2::new(kw * 0.7, kh * 0.4)), 1, Color32::from_rgb(0x55, 0x5e, 0x66)); }
    p.text(r.right_bottom() - Vec2::new(8.0, 6.0), Align2::RIGHT_BOTTOM, model.to_uppercase(), FontId::proportional(8.0), Color32::from_rgb(0xaa, 0xb2, 0xba));
}

/// Create tags for the enabled system and clock memory bits.
pub fn add_sys_tags(plc: &mut Plc) {
    let (sm, cm) = (plc.sys_mem.clone(), plc.clock_mem.clone());
    let mut add = |name: &str, addr: String| { if plc.find_tag(name).is_none() && plc.find_tag_by_addr(&addr).is_none() { plc.tag_tables[0].tags.push(Tag::new(name, "Bool", &addr, "System/clock memory")); } };
    if sm.on { add("FirstScan", format!("%M{}.0", sm.byte)); add("AlwaysTRUE", format!("%M{}.2", sm.byte)); add("AlwaysFALSE", format!("%M{}.3", sm.byte)); }
    if cm.on { for (i, n) in ["Clock_10Hz", "Clock_5Hz", "Clock_2.5Hz", "Clock_2Hz", "Clock_1.25Hz", "Clock_1Hz", "Clock_0.625Hz", "Clock_0.5Hz"].iter().enumerate() { add(&n.replace('.', "_"), format!("%M{}.{i}", cm.byte)); } }
}

pub fn devcfg(ed: &mut Ed, core: &mut Core, ui: &mut Ui) {
    ui.add_space(2.0);
    if let Some(i) = theme::tabs(ui, &["Topology view", "Network view", "Device view"], 2) { if i < 2 { core.act(Action::OpenEditor { kind: EdKind::NetView, dev: ed.dev.clone(), obj: "net".into(), net: None, line: None }); } }
    let Some(d) = core.proj.as_ref().and_then(|p| p.dev(&ed.dev)).cloned() else { return };
    egui::ScrollArea::both().id_salt(("dev", ed.id)).auto_shrink([false, false]).show(ui, |ui| {
        ui.horizontal_top(|ui| {
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.label(RichText::new("Rack_0").color(theme::MUTED));
                let (r, resp) = ui.allocate_exact_size(Vec2::new(300.0, 260.0), Sense::click());
                ui.painter().rect(r, 0, Color32::from_rgb(0xe4, 0xe9, 0xee), Stroke::new(1.0, theme::LINE), StrokeKind::Inside);
                ui.painter().text(r.min + Vec2::new(8.0, 10.0), Align2::LEFT_CENTER, "Slot 1", FontId::proportional(11.0), theme::MUTED);
                if let Some(plc) = d.plc() {
                    let leds = core.sims.get(&d.id).map(|s| Leds { i: &s.mem.i, q: &s.mem.q, run: s.state == Mode::Run, err: s.error, di_start: plc.io.di_start, dq_start: plc.io.dq_start });
                    paint_plc(ui.painter(), Rect::from_center_size(r.center() + Vec2::new(0.0, 8.0), Vec2::new(220.0, 210.0)), &d.model, leds);
                } else if let Some(h) = d.hmi() {
                    paint_hmi(ui.painter(), Rect::from_center_size(r.center(), Vec2::new(270.0, 200.0)), &d.model, h.keys as u32);
                }
                if resp.clicked() { core.sel = Sel::Device(d.id.clone()); }
            });
            ui.add_space(16.0);
            ui.vertical(|ui| {
                ui.label(RichText::new("Device overview").strong().color(theme::TEAL));
                egui::Grid::new("devov").striped(true).num_columns(7).spacing([16.0, 4.0]).show(ui, |ui| {
                    for h in ["Module", "Slot", "I address", "Q address", "Type", "Article no.", "Firmware"] { ui.label(RichText::new(h).strong()); }
                    ui.end_row();
                    if let Some(plc) = d.plc() {
                        let rows = [
                            (d.name.clone(), "1", String::new(), String::new(), d.model.clone(), d.order.clone(), d.fw.clone()),
                            (format!("DI {}/DQ {}_1", plc.io.di, plc.io.dq), "1 1", if plc.io.di > 0 { format!("{}...{}", plc.io.di_start, plc.io.di_start + (plc.io.di as usize).div_ceil(8) - 1) } else { String::new() }, if plc.io.dq > 0 { format!("{}...{}", plc.io.dq_start, plc.io.dq_start + (plc.io.dq as usize).div_ceil(8) - 1) } else { String::new() }, format!("DI {}/DQ {}", plc.io.di, plc.io.dq), String::new(), String::new()),
                            (format!("AI {}_1", plc.io.ai), "1 2", if plc.io.ai > 0 { format!("{}...{}", plc.io.ai_start, plc.io.ai_start + plc.io.ai as usize * 2 - 1) } else { String::new() }, String::new(), format!("AI {}", plc.io.ai), String::new(), String::new()),
                            ("PROFINET interface_1".to_string(), "1 X1", String::new(), String::new(), "PROFINET interface".into(), String::new(), String::new()),
                        ];
                        for r in rows { ui.label(r.0); ui.label(r.1); ui.label(r.2); ui.label(r.3); ui.label(r.4); ui.label(r.5); ui.label(r.6); ui.end_row(); }
                    } else {
                        ui.label(&d.name); ui.label("1"); ui.label(""); ui.label(""); ui.label(&d.model); ui.label(&d.order); ui.label(&d.fw); ui.end_row();
                        ui.label("PROFINET interface_1"); ui.label("1 X1"); ui.label(""); ui.label(""); ui.label("PROFINET interface"); ui.label(""); ui.label(""); ui.end_row();
                    }
                });
                ui.add_space(8.0);
                if let Some(plc) = d.plc() {
                    theme::hint(ui, &format!("Onboard inputs: %I{}.0 ...; outputs: %Q{}.0 ...; analog inputs: %IW{}, %IW{}. When the simulation runs, the I/O LEDs on the picture show the live states.", plc.io.di_start, plc.io.dq_start, plc.io.ai_start, plc.io.ai_start + 2));
                    theme::hint(ui, "Edit IP address, I/O start addresses and clock memory in the Inspector (Properties).");
                } else { theme::hint(ui, "Edit the IP address and start screen in the Inspector (Properties)."); }
            });
        });
    });
    if core.sel == Sel::None { core.sel = Sel::Device(d.id.clone()); }
}

pub fn netview(ed: &mut Ed, core: &mut Core, ui: &mut Ui) {
    ui.add_space(2.0);
    if let Some(i) = theme::tabs(ui, &["Topology view", "Network view", "Device view"], 1) { if i == 2 { if let Some(d) = core.proj.as_ref().and_then(|p| p.devices.first()).map(|d| d.id.clone()) { core.act(Action::OpenEditor { kind: EdKind::DevCfg, dev: d.clone(), obj: d, net: None, line: None }); } } }
    let Some(p) = core.proj.as_mut() else { return };
    for (i, d) in p.devices.iter_mut().enumerate() { if d.pos.is_none() { d.pos = Some(Pos { x: 40.0 + i as f64 * 220.0, y: 50.0 }); } }
    let (area, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
    let painter = ui.painter_at(area);
    painter.rect_filled(area, 0, Color32::WHITE);
    for x in (0..(area.width() as i32)).step_by(20) { for y in (0..(area.height() as i32)).step_by(20) { painter.circle_filled(area.min + Vec2::new(x as f32, y as f32), 0.7, Color32::from_rgb(0xd8, 0xde, 0xe4)); } }
    let pos = |d: &crate::model::Device| { let p = d.pos.clone().unwrap_or_default(); area.min + Vec2::new(p.x as f32, p.y as f32) };
    let devs = p.devices.clone();
    // PN/IE subnet
    let nd: Vec<&crate::model::Device> = devs.iter().filter(|d| d.networked).collect();
    if nd.len() >= 2 {
        let ys = nd.iter().map(|d| pos(d).y).fold(0.0, f32::max) + 100.0;
        let xs: Vec<f32> = nd.iter().map(|d| pos(d).x + 26.0).collect();
        let (x1, x2) = (xs.iter().cloned().fold(f32::MAX, f32::min), xs.iter().cloned().fold(0.0, f32::max));
        painter.line_segment([Pos2::new(x1, ys), Pos2::new(x2, ys)], Stroke::new(4.0, theme::GREEN));
        for d in &nd { let pp = pos(d); painter.line_segment([Pos2::new(pp.x + 26.0, pp.y + 72.0), Pos2::new(pp.x + 26.0, ys)], Stroke::new(3.0, theme::GREEN)); }
        painter.text(Pos2::new(x2 + 6.0, ys), Align2::LEFT_CENTER, "PN/IE_1", FontId::proportional(11.0), theme::GREEN);
    }
    for hm in devs.iter().filter(|d| d.dtype() == DevType::Hmi) {
        for c in &hm.hmi().unwrap().connections {
            if let Some(pl) = devs.iter().find(|d| d.id == c.plc_id) {
                let (a, b) = (pos(hm) + Vec2::new(75.0, 30.0), pos(pl) + Vec2::new(75.0, 30.0));
                painter.add(egui::Shape::dashed_line(&[a, b], Stroke::new(2.0, theme::BLUE), 6.0, 4.0));
                painter.text(Pos2::new((a.x + b.x) / 2.0, a.y.min(b.y) - 40.0), Align2::CENTER_CENTER, &c.name, FontId::proportional(11.0), theme::BLUE);
            }
        }
    }
    let mut moved: Option<(String, Vec2)> = None;
    let mut open: Option<String> = None;
    for d in &devs {
        let r = Rect::from_min_size(pos(d), Vec2::new(150.0, 60.0));
        let resp = ui.interact(r, ui.scope_id().with(("nd", &d.id)), Sense::click_and_drag());
        let sel = core.sel == Sel::Device(d.id.clone());
        painter.rect(r, 3, Color32::from_rgb(0xf3, 0xf6, 0xf8), Stroke::new(if sel { 2.0 } else { 1.0 }, if sel { theme::TEAL2 } else { Color32::from_rgb(0x8e, 0x9b, 0xa7) }), StrokeKind::Inside);
        painter.text(r.min + Vec2::new(8.0, 12.0), Align2::LEFT_CENTER, &d.name, FontId::proportional(13.0), theme::TEXT);
        painter.text(r.min + Vec2::new(8.0, 28.0), Align2::LEFT_CENTER, &d.model, FontId::proportional(10.5), theme::MUTED);
        painter.text(r.min + Vec2::new(8.0, 42.0), Align2::LEFT_CENTER, if d.dtype() == DevType::Plc { "PLC" } else { "HMI" }, FontId::proportional(10.5), theme::MUTED);
        icons::paint(&painter, Rect::from_min_size(r.right_top() + Vec2::new(-24.0, 6.0), Vec2::splat(16.0)), if d.dtype() == DevType::Plc { "plc" } else { "hmi" });
        let port = Rect::from_min_size(Pos2::new(r.left() + 20.0, r.bottom() - 2.0), Vec2::new(12.0, 12.0));
        painter.rect_filled(port, 1, theme::GREEN);
        let presp = ui.interact(port.expand(3.0), ui.scope_id().with(("port", &d.id)), Sense::click());
        if presp.clicked() { if let Some(dd) = core.proj.as_mut().and_then(|p| p.dev_mut(&d.id)) { dd.networked = !dd.networked; core.mark("Network"); } }
        let presp = presp.on_hover_text("Click the green port to connect/disconnect the device to PN/IE_1");
        let _ = presp;
        if resp.clicked() { core.sel = Sel::Device(d.id.clone()); core.tree_dev = Some(d.id.clone()); }
        if resp.double_clicked() { open = Some(d.id.clone()); }
        if resp.dragged() { moved = Some((d.id.clone(), resp.drag_delta())); }
        if resp.drag_stopped() { core.mark("Move device"); }
    }
    if let Some((id, dv)) = moved { if let Some(dd) = core.proj.as_mut().and_then(|p| p.dev_mut(&id)) { let pp = dd.pos.get_or_insert(Pos::default()); pp.x = (pp.x + dv.x as f64).max(0.0); pp.y = (pp.y + dv.y as f64).max(0.0); } }
    if let Some(id) = open { core.act(Action::OpenEditor { kind: EdKind::DevCfg, dev: id.clone(), obj: id, net: None, line: None }); }
    painter.text(area.left_bottom() + Vec2::new(10.0, -12.0), Align2::LEFT_CENTER, "Drag devices to arrange them. Click a green port to connect it to the subnet. HMI connections are shown dashed. Double-click a device to open its device view.", FontId::proportional(12.0), theme::MUTED);
    let _ = ed;
}

pub fn diag(ed: &mut Ed, core: &mut Core, ui: &mut Ui) {
    let Some(d) = core.proj.as_ref().and_then(|p| p.dev(&ed.dev)).cloned() else { return };
    egui::ScrollArea::vertical().id_salt(("diag", ed.id)).auto_shrink([false, false]).show(ui, |ui| {
        egui::Frame::new().inner_margin(12).show(ui, |ui| {
            ui.label(RichText::new("Online access").size(18.0).color(theme::TEAL));
            let online = core.is_online(&d.id);
            ui.horizontal(|ui| {
                ui.label(format!("Status: {}", if online { "Online" } else { "Offline" }));
                if online { if ui.button("Go offline").clicked() { core.act(Action::GoOffline(Some(d.id.clone()))); } }
                else if ui.button("Go online").clicked() { core.act(Action::GoOnline(Some(d.id.clone()))); }
            });
            ui.add_space(10.0);
            let Some(s) = core.sims.get_mut(&d.id) else { theme::hint(ui, "The device is not simulated. Start the simulation (PLCSIM) and go online to see diagnostics."); return };
            ui.label(RichText::new("Diagnostics > General").strong().color(theme::TEAL));
            theme::form_row(ui, "Module", |ui| ui.label(&d.model));
            theme::form_row(ui, "Article number", |ui| ui.label(&d.order));
            theme::form_row(ui, "Firmware", |ui| ui.label(&d.fw));
            theme::form_row(ui, "Operating mode", |ui| ui.label(RichText::new(if s.state == Mode::Run { "RUN" } else { "STOP" }).strong().color(if s.state == Mode::Run { theme::GREEN } else { theme::ORANGE })));
            ui.add_space(8.0);
            ui.label(RichText::new("CPU operator panel").strong().color(theme::TEAL));
            ui.horizontal(|ui| {
                if ui.button("RUN").clicked() { s.set_mode(true, false); }
                if ui.button("STOP").clicked() { s.set_mode(false, false); }
            });
            ui.add_space(8.0);
            ui.label(RichText::new("Cycle time").strong().color(theme::TEAL));
            theme::form_row(ui, "Shortest / current / longest", |ui| ui.label(format!("{:.3} ms / {:.3} ms / {:.3} ms", s.cyc_min, s.cyc_last, s.cyc_max)));
            ui.add_space(8.0);
            ui.label(RichText::new("Diagnostics buffer").strong().color(theme::TEAL));
            egui::Grid::new("dbuf").striped(true).num_columns(4).spacing([12.0, 3.0]).show(ui, |ui| {
                for h in ["No.", "Date and time", "", "Event"] { ui.label(RichText::new(h).strong()); }
                ui.end_row();
                for (i, e) in s.diag.iter().enumerate().take(100) {
                    ui.label(format!("{}", i + 1));
                    ui.label(e.time.format("%m/%d/%Y %H:%M:%S%.3f").to_string());
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    icons::paint(ui.painter(), r, theme::msg_icon(e.ty));
                    ui.label(&e.text);
                    ui.end_row();
                }
            });
        });
    });
}

pub fn rtset(ed: &mut Ed, core: &mut Core, ui: &mut Ui) {
    let Some(h) = core.proj.as_mut().and_then(|p| p.dev_mut(&ed.dev)).and_then(|d| d.hmi_mut()) else { return };
    let mut changed = false;
    egui::Frame::new().inner_margin(14).show(ui, |ui| {
        ui.label(RichText::new("General").size(18.0).color(theme::TEAL));
        ui.add_space(6.0);
        let screens: Vec<(String, String)> = h.screens.iter().map(|s| (s.id.clone(), s.name.clone())).collect();
        let cur = h.start_screen.clone().unwrap_or_default();
        theme::form_row(ui, "Start screen", |ui| {
            egui::ComboBox::from_id_salt("rtstart").selected_text(screens.iter().find(|s| s.0 == cur).map(|s| s.1.clone()).unwrap_or_default()).show_ui(ui, |ui| {
                for (id, n) in &screens { if ui.selectable_label(cur == *id, n).clicked() { h.start_screen = Some(id.clone()); changed = true; } }
            });
        });
        theme::form_row(ui, "Resolution", |ui| ui.label(format!("{} x {}", h.w, h.h)));
        theme::form_row(ui, "Function keys", |ui| ui.label(format!("{}", h.keys)));
    });
    if changed { core.mark("Runtime settings"); }
}
