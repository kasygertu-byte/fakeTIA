//! Inspector window: Properties, Info (General / Compile) and Diagnostics.

use egui::{Align2, Color32, FontId, Rect, RichText, Sense, Stroke, Ui, Vec2};

use crate::app::{Action, App, Core, InspTab, Sel};
use crate::model::DevType;
use crate::plc::MsgType;
use crate::types;
use crate::ui::{icons, theme};

pub fn show(app: &mut App, ui: &mut Ui) {
    let core = &mut app.core;
    // header: title (left) + tabs (right)
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::hover());
    ui.painter().rect_filled(r, 0, theme::head());
    ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, theme::line()));
    ui.painter().text(r.left_center() + Vec2::new(8.0, 0.0), Align2::LEFT_CENTER, sel_title(core), FontId::proportional(13.0), theme::text());
    let mut x = r.right() - 8.0;
    for (tab, label, icon) in [(InspTab::Diagnostics, "Diagnostics", "diag"), (InspTab::Info, "Info", "info"), (InspTab::Properties, "Properties", "props")] {
        let w = ui.painter().layout_no_wrap(label.into(), FontId::proportional(13.0), theme::text()).size().x + 34.0;
        let tr = Rect::from_min_size(egui::pos2(x - w, r.top() + 2.0), Vec2::new(w, r.height() - 3.0));
        x -= w + 4.0;
        let resp = ui.interact(tr, ui.scope_id().with(label), Sense::click());
        let on = core.insp_tab == tab;
        ui.painter().rect(tr, 2, if on { theme::content() } else if resp.hovered() { theme::hover() } else { theme::head() }, Stroke::new(1.0, if on { theme::line() } else { Color32::TRANSPARENT }), egui::StrokeKind::Inside);
        icons::paint(ui.painter(), Rect::from_min_size(tr.left_center() + Vec2::new(8.0, -8.0), Vec2::splat(16.0)), icon);
        ui.painter().text(tr.left_center() + Vec2::new(28.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(13.0), theme::text());
        if resp.clicked() { core.insp_tab = tab; }
    }
    match core.insp_tab {
        InspTab::Properties => properties(core, ui),
        InspTab::Info => info(core, ui),
        InspTab::Diagnostics => diagnostics(core, ui),
    }
}

fn sel_title(core: &Core) -> String {
    let Some(p) = &core.proj else { return String::new() };
    match &core.sel {
        Sel::Project => format!("{} [Project]", p.name),
        Sel::Device(d) => p.dev(d).map(|d| d.label()).unwrap_or_default(),
        Sel::Block(d, b) => p.dev(d).and_then(|d| d.plc()).and_then(|x| x.block(b)).map(|b| b.label()).unwrap_or_default(),
        Sel::Network(..) => "Network".into(),
        Sel::Elem(d, b, e) => p.dev(d).and_then(|d| d.plc()).and_then(|x| x.block(b)).and_then(|b| b.networks.iter().find_map(|n| crate::lad::elem(&n.rung, e))).map(|e| crate::lad::spec(&e.k).name.to_string()).unwrap_or_default(),
        Sel::Screen(d, s) => p.dev(d).and_then(|d| d.hmi()).and_then(|h| h.screens.iter().find(|x| &x.id == s)).map(|s| format!("{} [Screen]", s.name)).unwrap_or_default(),
        Sel::Item(d, s, i) => p.dev(d).and_then(|d| d.hmi()).and_then(|h| h.screens.iter().find(|x| &x.id == s)).and_then(|s| s.items.iter().find(|x| &x.id == i)).map(|it| format!("{} [{}]", it.name, crate::hmi::type_def(&it.ty).name)).unwrap_or_default(),
        Sel::Items(n) => format!("{n} objects"),
        Sel::None => String::new(),
    }
}

/// A two-column property section with a group list on the left.
fn grouped(core: &mut Core, ui: &mut Ui, groups: &[&str], body: impl FnOnce(&mut Core, &mut Ui, usize)) {
    let g = core.insp_group.min(groups.len().saturating_sub(1));
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(190.0);
            ui.add_space(4.0);
            for (i, n) in groups.iter().enumerate() {
                if ui.add_sized([186.0, 22.0], egui::Button::selectable(i == g, *n)).clicked() { core.insp_group = i; }
            }
        });
        ui.separator();
        ui.vertical(|ui| {
            ui.add_space(4.0);
            ui.label(RichText::new(groups[g]).strong().color(theme::teal()));
            ui.separator();
            body(core, ui, g);
        });
    });
}

fn edit_text(ui: &mut Ui, core: &mut Core, label: &str, v: &mut String, what: &str) {
    theme::form_row(ui, label, |ui| {
        let r = ui.add(egui::TextEdit::singleline(v).desired_width(300.0));
        if r.changed() { core.mark(what); }
    });
}

fn properties(core: &mut Core, ui: &mut Ui) {
    let sel = core.sel.clone();
    if core.proj.is_none() { return; }
    egui::ScrollArea::vertical().id_salt("props").auto_shrink([false, false]).show(ui, |ui| {
        match sel {
            Sel::None | Sel::Items(_) => { ui.add_space(8.0); theme::hint(ui, "  Select an object to display its properties."); }
            Sel::Project => {
                let p = core.proj.as_mut().unwrap();
                let (mut n, mut a, mut c) = (p.name.clone(), p.author.clone(), p.comment.clone());
                ui.add_space(4.0);
                edit_text(ui, core, "Project name", &mut n, "Project");
                edit_text(ui, core, "Author", &mut a, "Project");
                edit_text(ui, core, "Comment", &mut c, "Project");
                let p = core.proj.as_mut().unwrap();
                p.name = n; p.author = a; p.comment = c;
                theme::form_row(ui, "Created", |ui| ui.label(p.created.clone()));
            }
            Sel::Device(d) => device_props(core, ui, &d),
            Sel::Block(d, b) => block_props(core, ui, &d, &b),
            Sel::Network(d, b, n) => {
                let Some(net) = core.proj.as_mut().and_then(|p| p.dev_mut(&d)).and_then(|x| x.plc_mut()).and_then(|x| x.block_mut(&b)).and_then(|b| b.networks.iter_mut().find(|x| x.id == n)) else { return };
                let (mut t, mut c) = (net.title.clone(), net.comment.clone());
                ui.add_space(4.0);
                edit_text(ui, core, "Title", &mut t, "Network");
                edit_text(ui, core, "Comment", &mut c, "Network");
                if let Some(net) = core.proj.as_mut().and_then(|p| p.dev_mut(&d)).and_then(|x| x.plc_mut()).and_then(|x| x.block_mut(&b)).and_then(|b| b.networks.iter_mut().find(|x| x.id == n)) { net.title = t; net.comment = c; }
            }
            Sel::Elem(d, b, e) => elem_props(core, ui, &d, &b, &e),
            Sel::Screen(d, s) => crate::ui::ed_screen::screen_props(core, ui, &d, &s),
            Sel::Item(d, s, i) => crate::ui::ed_screen::item_props(core, ui, &d, &s, &i),
        }
    });
}

fn device_props(core: &mut Core, ui: &mut Ui, id: &str) {
    let Some(dev) = core.proj.as_ref().and_then(|p| p.dev(id)).cloned() else { return };
    if dev.dtype() == DevType::Plc {
        let groups = ["General", "PROFINET interface [X1]", "DI 14/DQ 10", "AI 2", "System and clock memory", "Cycle"];
        grouped(core, ui, &groups, |core, ui, g| {
            let p = core.proj.as_mut().unwrap();
            let d = p.dev_mut(id).unwrap();
            let mut changed = false;
            match g {
                0 => {
                    theme::form_row(ui, "Name", |ui| changed |= ui.text_edit_singleline(&mut d.name).changed());
                    theme::form_row(ui, "Article number", |ui| ui.label(&d.order));
                    theme::form_row(ui, "Firmware version", |ui| ui.label(&d.fw));
                    theme::form_row(ui, "Device type", |ui| ui.label(&d.model));
                    theme::form_row(ui, "Comment", |ui| changed |= ui.add(egui::TextEdit::multiline(&mut d.comment).desired_rows(2)).changed());
                }
                1 => {
                    theme::form_row(ui, "IP address", |ui| changed |= ui.text_edit_singleline(&mut d.ip).changed());
                    let plc = d.plc_mut().unwrap();
                    theme::form_row(ui, "Subnet mask", |ui| changed |= ui.text_edit_singleline(&mut plc.subnet).changed());
                    theme::form_row(ui, "Subnet", |ui| ui.label(if d.networked { "PN/IE_1" } else { "Not networked" }));
                }
                2 => {
                    let plc = d.plc_mut().unwrap();
                    theme::form_row(ui, "Input start address", |ui| changed |= ui.add(egui::DragValue::new(&mut plc.io.di_start).range(0..=1000)).changed());
                    theme::form_row(ui, "Output start address", |ui| changed |= ui.add(egui::DragValue::new(&mut plc.io.dq_start).range(0..=1000)).changed());
                    theme::form_row(ui, "Inputs / outputs", |ui| ui.label(format!("{} DI, {} DQ (%I{}.0 .. / %Q{}.0 ..)", plc.io.di, plc.io.dq, plc.io.di_start, plc.io.dq_start)));
                }
                3 => {
                    let plc = d.plc_mut().unwrap();
                    theme::form_row(ui, "Analog input start", |ui| changed |= ui.add(egui::DragValue::new(&mut plc.io.ai_start).range(0..=1000)).changed());
                    theme::form_row(ui, "Channels", |ui| ui.label(format!("{} AI (%IW{} ..), range 0..27648 = 0..10 V", plc.io.ai, plc.io.ai_start)));
                }
                4 => {
                    let plc = d.plc_mut().unwrap();
                    ui.label(RichText::new("System memory bits").strong());
                    theme::form_row(ui, "Enable system memory byte", |ui| changed |= ui.checkbox(&mut plc.sys_mem.on, "").changed());
                    theme::form_row(ui, "Address of system memory byte (MBx)", |ui| changed |= ui.add(egui::DragValue::new(&mut plc.sys_mem.byte).range(0..=8000)).changed());
                    if plc.sys_mem.on { theme::hint(ui, &format!("First cycle %M{0}.0, Always TRUE %M{0}.2", plc.sys_mem.byte)); }
                    ui.add_space(6.0);
                    ui.label(RichText::new("Clock memory bits").strong());
                    theme::form_row(ui, "Enable clock memory byte", |ui| changed |= ui.checkbox(&mut plc.clock_mem.on, "").changed());
                    theme::form_row(ui, "Address of clock memory byte (MBx)", |ui| changed |= ui.add(egui::DragValue::new(&mut plc.clock_mem.byte).range(0..=8000)).changed());
                    if plc.clock_mem.on { theme::hint(ui, &format!("10 Hz %M{0}.0, 5 Hz %M{0}.1, 2.5 Hz %M{0}.2, 2 Hz %M{0}.3, 1.25 Hz %M{0}.4, 1 Hz %M{0}.5, 0.625 Hz %M{0}.6, 0.5 Hz %M{0}.7", plc.clock_mem.byte)); }
                    ui.add_space(6.0);
                    if ui.button("Add tags for system/clock memory").clicked() { crate::ui::ed_dev::add_sys_tags(plc); changed = true; }
                }
                _ => {
                    let plc = d.plc_mut().unwrap();
                    theme::form_row(ui, "Maximum cycle time (ms)", |ui| changed |= ui.add(egui::DragValue::new(&mut plc.cycle_max).range(1.0..=6000.0)).changed());
                    theme::hint(ui, "If a program cycle takes longer (e.g. an endless loop), the simulated CPU goes to STOP with an error.");
                }
            }
            if changed { core.mark("Device properties"); }
        });
    } else {
        let groups = ["General", "PROFINET interface [X1]", "Runtime settings"];
        grouped(core, ui, &groups, |core, ui, g| {
            let p = core.proj.as_mut().unwrap();
            let d = p.dev_mut(id).unwrap();
            let mut changed = false;
            match g {
                0 => {
                    theme::form_row(ui, "Name", |ui| changed |= ui.text_edit_singleline(&mut d.name).changed());
                    theme::form_row(ui, "Article number", |ui| ui.label(&d.order));
                    theme::form_row(ui, "Device type", |ui| ui.label(&d.model));
                    let h = d.hmi().unwrap();
                    theme::form_row(ui, "Display", |ui| ui.label(format!("{} x {} pixels, {} function keys", h.w, h.h, h.keys)));
                }
                1 => { theme::form_row(ui, "IP address", |ui| changed |= ui.text_edit_singleline(&mut d.ip).changed()); }
                _ => {
                    let h = d.hmi_mut().unwrap();
                    let screens: Vec<(String, String)> = h.screens.iter().map(|s| (s.id.clone(), s.name.clone())).collect();
                    let cur = h.start_screen.clone().unwrap_or_default();
                    theme::form_row(ui, "Start screen", |ui| {
                        egui::ComboBox::from_id_salt("startscr").selected_text(screens.iter().find(|s| s.0 == cur).map(|s| s.1.clone()).unwrap_or_default()).show_ui(ui, |ui| {
                            for (sid, n) in &screens { if ui.selectable_label(cur == *sid, n).clicked() { h.start_screen = Some(sid.clone()); changed = true; } }
                        });
                    });
                }
            }
            if changed { core.mark("Device properties"); }
        });
    }
}

fn block_props(core: &mut Core, ui: &mut Ui, d: &str, b: &str) {
    let Some(blk) = core.proj.as_mut().and_then(|p| p.dev_mut(d)).and_then(|x| x.plc_mut()).and_then(|x| x.block_mut(b)) else { return };
    let mut changed = false;
    ui.add_space(4.0);
    ui.label(RichText::new("General").strong().color(theme::teal()));
    theme::form_row(ui, "Name", |ui| ui.label(&blk.name).on_hover_text("Rename in the project tree (F2)"));
    theme::form_row(ui, "Type", |ui| ui.label(match blk.ty.as_str() { "OB" => "Organization block", "FB" => "Function block", "FC" => "Function", _ => "Data block" }));
    theme::form_row(ui, "Number", |ui| { let mut n = blk.number as i64; if ui.add(egui::DragValue::new(&mut n).range(1..=65535)).changed() { blk.number = n as f64; changed = true; } });
    theme::form_row(ui, "Language", |ui| ui.label(&blk.lang));
    if blk.ty == "OB" {
        theme::form_row(ui, "Event class", |ui| ui.label(match blk.ob_kind.as_str() { "Startup" => "Startup", "CyclicInterrupt" => "Cyclic interrupt", _ => "Program cycle" }));
        if blk.ob_kind == "CyclicInterrupt" { theme::form_row(ui, "Cycle time (ms)", |ui| changed |= ui.add(egui::DragValue::new(&mut blk.cycle_time).range(1.0..=60000.0)).changed()); }
    }
    if blk.is_db() {
        theme::form_row(ui, "DB type", |ui| ui.label(match &blk.instance_of { None => "Global DB".to_string(), Some(x) => format!("Instance DB of {x}") }));
    }
    theme::form_row(ui, "Title", |ui| changed |= ui.add(egui::TextEdit::singleline(&mut blk.title).desired_width(360.0)).changed());
    theme::form_row(ui, "Comment", |ui| changed |= ui.add(egui::TextEdit::multiline(&mut blk.comment).desired_width(360.0).desired_rows(2)).changed());
    if changed { core.mark("Block properties"); }
}

fn elem_props(core: &mut Core, ui: &mut Ui, d: &str, b: &str, eid: &str) {
    let Some(plc) = core.proj.as_ref().and_then(|p| p.dev(d)).and_then(|x| x.plc()).cloned() else { return };
    let Some(blk) = core.proj.as_mut().and_then(|p| p.dev_mut(d)).and_then(|x| x.plc_mut()).and_then(|x| x.block_mut(b)) else { return };
    let Some(e) = blk.networks.iter_mut().find_map(|n| crate::lad::elem_mut(&mut n.rung, eid)) else { return };
    let sp = crate::lad::spec(&e.k);
    let mut changed = false;
    ui.add_space(4.0);
    ui.label(RichText::new(format!("{} ({})", sp.name, if sp.desc.is_empty() { sp.short } else { sp.desc })).strong().color(theme::teal()));
    if sp.dt.is_some() || sp.cls == crate::lad::Cls::Cmp || e.k == "CONV" {
        let cur = e.dt.clone().unwrap_or_else(|| "Auto".into());
        theme::form_row(ui, "Data type", |ui| {
            egui::ComboBox::from_id_salt("edt").selected_text(cur.clone()).show_ui(ui, |ui| {
                for t in ["Auto", "Int", "DInt", "Real", "SInt", "UInt", "USInt", "UDInt", "Byte", "Word", "DWord", "Time"] {
                    if ui.selectable_label(cur == t, t).clicked() { e.dt = if t == "Auto" { None } else { Some(t.into()) }; changed = true; }
                }
            });
        });
    }
    if e.k == "CONV" {
        let cur = e.dt2.clone().unwrap_or_default();
        theme::form_row(ui, "Convert to", |ui| {
            egui::ComboBox::from_id_salt("edt2").selected_text(cur.clone()).show_ui(ui, |ui| {
                for t in ["Int", "DInt", "Real", "UInt", "USInt", "UDInt", "Byte", "Word", "DWord"] { if ui.selectable_label(cur == t, t).clicked() { e.dt2 = Some(t.into()); changed = true; } }
            });
        });
    }
    ui.add_space(4.0);
    ui.label(RichText::new("Operands").strong());
    let (ins, outs) = crate::lad::pins(e, Some(&plc));
    let mut keys: Vec<(String, String)> = vec![];
    match sp.cls {
        crate::lad::Cls::Contact | crate::lad::Cls::Coil => { if !sp.noop { keys.push(("op".into(), "Operand".into())); } if sp.edge { keys.push(("mem".into(), "Edge memory bit".into())); } }
        crate::lad::Cls::Cmp => { keys.push(("in1".into(), "IN1".into())); keys.push(("in2".into(), "IN2".into())); }
        crate::lad::Cls::Box => {
            if sp.top { keys.push(("op".into(), "Operand".into())); }
            if sp.inst.is_some() || (e.k == "CALL" && e.ops.contains_key("inst")) { keys.push(("inst".into(), "Instance".into())); }
            for (i, p) in ins.iter().chain(outs.iter()).enumerate() { if p.rung && (i == 0 || i == ins.len()) { continue; } keys.push((p.n.clone(), p.n.clone())); }
        }
    }
    for (k, label) in keys {
        let mut v = e.ops.get(&k).cloned().unwrap_or_default();
        let r = crate::plc::resolve(&plc, None, &v, false);
        theme::form_row(ui, &label, |ui| {
            if ui.add(egui::TextEdit::singleline(&mut v).desired_width(220.0)).changed() { if v.trim().is_empty() { e.ops.remove(&k); } else { e.ops.insert(k.clone(), v.clone()); } changed = true; }
            if !v.is_empty() { if let Some(a) = r.addr { ui.label(RichText::new(a).color(theme::muted())); } else if !r.ty.is_empty() { ui.label(RichText::new(&r.ty).color(theme::muted())); } }
        });
    }
    if changed { core.mark("Instruction properties"); }
    let _ = types::is_int("Int");
}

fn info(core: &mut Core, ui: &mut Ui) {
    ui.add_space(2.0);
    if let Some(i) = theme::tabs(ui, &["General", "Compile"], if core.info_compile { 1 } else { 0 }) { core.info_compile = i == 1; }
    egui::ScrollArea::vertical().id_salt("info").auto_shrink([false, false]).stick_to_bottom(!core.info_compile).show(ui, |ui| {
        if core.info_compile {
            let Some(r) = core.last_compiled.as_ref().and_then(|d| core.compiles.get(d)).cloned() else { theme::hint(ui, "  No compile results yet. Use Compile (Ctrl+B)."); return; };
            egui::Grid::new("compile_grid").striped(true).num_columns(4).spacing([12.0, 3.0]).min_col_width(18.0).show(ui, |ui| {
                ui.label(""); ui.label(RichText::new("Path").strong()); ui.label(RichText::new("Description").strong()); ui.label(RichText::new("Go to").strong()); ui.end_row();
                for m in &r.msgs {
                    let (rr, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    icons::paint(ui.painter(), rr, theme::msg_icon(m.ty));
                    ui.label(&m.path);
                    let resp = ui.add(egui::Label::new(&m.text).sense(Sense::click()));
                    let mut go = resp.double_clicked();
                    if m.go.is_some() { if ui.link("\u{2197}").on_hover_text("Go to").clicked() { go = true; } } else { ui.label(""); }
                    if go { if let Some(g) = &m.go { core.act(Action::Goto(g.clone())); } }
                    ui.end_row();
                }
            });
            ui.add_space(4.0);
            theme::hint(ui, &format!("  Compiled at {}", r.time.format("%H:%M:%S")));
        } else {
            egui::Grid::new("status_grid").striped(true).num_columns(3).spacing([12.0, 2.0]).show(ui, |ui| {
                for s in core.status.iter().rev().take(200).collect::<Vec<_>>().into_iter().rev() {
                    let (rr, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    icons::paint(ui.painter(), rr, theme::msg_icon(s.ty));
                    ui.label(RichText::new(s.time.format("%H:%M:%S").to_string()).color(theme::muted()));
                    ui.label(&s.msg);
                    ui.end_row();
                }
            });
        }
    });
}

fn diagnostics(core: &mut Core, ui: &mut Ui) {
    ui.add_space(4.0);
    if core.sims.is_empty() { theme::hint(ui, "  No device is online. Start the PLC simulation and go online to see diagnostics."); return; }
    egui::ScrollArea::vertical().id_salt("diag").auto_shrink([false, false]).show(ui, |ui| {
        for s in core.sims.values() {
            ui.label(RichText::new(format!("{}  -  {}  {}", s.name, if s.state == crate::plc::Mode::Run { "RUN" } else { "STOP" }, if s.error { "(ERROR)" } else { "" })).strong().color(if s.error { theme::red() } else { theme::teal() }));
            egui::Grid::new(("dg", &s.dev_id)).striped(true).num_columns(3).spacing([12.0, 2.0]).show(ui, |ui| {
                for d in s.diag.iter().take(30) {
                    let (rr, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    icons::paint(ui.painter(), rr, theme::msg_icon(d.ty));
                    ui.label(RichText::new(d.time.format("%H:%M:%S%.3f").to_string()).color(theme::muted()));
                    ui.label(&d.text);
                    ui.end_row();
                }
            });
            ui.add_space(8.0);
        }
    });
    let _ = (MsgType::Info, Color32::WHITE);
}
