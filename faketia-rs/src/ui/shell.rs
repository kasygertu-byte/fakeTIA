//! Project view: menu bar, toolbar, status bar, panel layout and the editor area.

use egui::{Align2, FontId, Rect, RichText, Sense, Stroke, Ui, Vec2};

use crate::app::{Action, App, Core, Ed, EdKind};
use crate::model::DevType;
use crate::plc::Mode;
use crate::ui::{self, theme};

pub fn show(app: &mut App, ui: &mut Ui) {
    egui::Panel::top("menubar").frame(egui::Frame::new().fill(theme::toolbar()).inner_margin(egui::Margin::symmetric(4, 2))).show(ui, |ui| menubar(app, ui));
    egui::Panel::top("toolbar").frame(egui::Frame::new().fill(theme::toolbar()).inner_margin(egui::Margin::symmetric(6, 3)).stroke(Stroke::new(1.0, theme::line()))).show(ui, |ui| toolbar(app, ui));
    egui::Panel::bottom("statusbar").exact_size(30.0).frame(egui::Frame::new().fill(theme::statusbar()).inner_margin(egui::Margin::symmetric(4, 2))).show(ui, |ui| statusbar(app, ui));
    egui::Panel::left("tree").default_size(280.0).size_range(180.0..=520.0).frame(egui::Frame::new().fill(theme::content()).stroke(Stroke::new(1.0, theme::line()))).show(ui, |ui| ui::tree::show(app, ui));
    egui::Panel::right("tcvtabs").exact_size(26.0).resizable(false).frame(egui::Frame::new().fill(theme::head())).show(ui, |ui| ui::taskcards::vtabs(app, ui));
    egui::Panel::right("taskcards").default_size(300.0).size_range(200.0..=520.0).frame(egui::Frame::new().fill(theme::content()).stroke(Stroke::new(1.0, theme::line()))).show(ui, |ui| ui::taskcards::show(app, ui));
    egui::Panel::bottom("inspector").default_size(240.0).size_range(120.0..=600.0).frame(egui::Frame::new().fill(theme::content()).stroke(Stroke::new(1.0, theme::line()))).show(ui, |ui| ui::inspector::show(app, ui));
    egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::content()).stroke(Stroke::new(1.0, theme::line()))).show(ui, |ui| editor_area(app, ui));
}

fn item(ui: &mut Ui, icon: &str, label: &str, sc: &str) -> bool {
    let text = if sc.is_empty() { label.to_string() } else { format!("{label}") };
    let r = ui.horizontal(|ui| {
        let (rr, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
        if !icon.is_empty() { ui::icons::paint(ui.painter(), rr, icon); }
        let b = ui.add(egui::Button::new(text).frame(false).shortcut_text(sc));
        b
    }).inner;
    if r.clicked() { ui.close(); true } else { false }
}

/// "Dark mode" checkbox (View and Options menus).
fn dark_toggle(ui: &mut Ui) {
    let mut on = theme::dark();
    if ui.checkbox(&mut on, "Dark mode").clicked() { theme::set_dark(ui.ctx(), on); ui.close(); }
}

fn menubar(app: &mut App, ui: &mut Ui) {
    let has = app.core.proj.is_some();
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button("Project", |ui| {
            if item(ui, "new", "New...", "") { app.core.act(Action::CloseProject); app.portal.act = "create".into(); app.core.act(Action::ShowPortal); }
            if item(ui, "open", "Open...", "") { app.portal.act = "open".into(); app.core.act(Action::ShowPortal); }
            if item(ui, "save", "Save", "Ctrl+S") { app.core.act(Action::Save); }
            if item(ui, "", "Save as...", "") { app.core.act(Action::SaveAs); }
            ui.separator();
            if item(ui, "", "Export project to file (.ftia)...", "") { app.core.act(Action::Export); }
            if item(ui, "", "Import project from file...", "") { app.core.act(Action::BrowseOpen); }
            ui.separator();
            if item(ui, "", "Close", "") { app.core.act(Action::CloseProject); }
            if item(ui, "", "Exit", "") { app.core.act(Action::Quit); }
        });
        ui.menu_button("Edit", |ui| {
            if item(ui, "undo", "Undo", "Ctrl+Z") { app.core.act(Action::Undo); }
            if item(ui, "redo", "Redo", "Ctrl+Y") { app.core.act(Action::Redo); }
            ui.separator();
            if item(ui, "cut", "Cut", "Ctrl+X") { app.core.act(Action::EdCmd("cut".into())); }
            if item(ui, "copy", "Copy", "Ctrl+C") { app.core.act(Action::EdCmd("copy".into())); }
            if item(ui, "paste", "Paste", "Ctrl+V") { app.core.act(Action::EdCmd("paste".into())); }
            if item(ui, "del", "Delete", "Del") { app.core.act(Action::EdCmd("delete".into())); }
            ui.separator();
            if item(ui, "compile", "Compile", "Ctrl+B") { app.core.act(Action::Compile(None)); }
        });
        ui.menu_button("View", |ui| {
            if item(ui, "portal", "Portal view", "") { app.core.act(Action::ShowPortal); }
            if item(ui, "project", "Project view", "") { app.core.act(Action::ShowProject); }
            ui.separator();
            dark_toggle(ui);
        });
        ui.menu_button("Insert", |ui| {
            if item(ui, "lad-net", "Network", "Ctrl+R") { app.core.act(Action::EdCmd("insertNetwork".into())); }
            if item(ui, "add", "Add new device...", "") && has { app.core.act(Action::AddDevice(DevType::Plc)); }
            if item(ui, "add", "Add new block...", "") { if let Some(d) = app.cur_plc() { app.core.act(Action::AddBlock(d)); } }
        });
        ui.menu_button("Online", |ui| {
            if item(ui, "online", "Go online", "Ctrl+K") { app.core.act(Action::GoOnline(None)); }
            if item(ui, "offline", "Go offline", "Ctrl+M") { app.core.act(Action::GoOffline(None)); }
            ui.separator();
            if item(ui, "simstart", "Simulation \u{25B8} Start", "") { app.core.act(Action::SimStart(None)); }
            if item(ui, "simstop", "Simulation \u{25B8} Stop", "") { app.core.act(Action::SimStop(None)); }
            ui.separator();
            if item(ui, "download", "Download to device", "Ctrl+L") { app.core.act(Action::Download(None)); }
            if item(ui, "compile", "Compile", "Ctrl+B") { app.core.act(Action::Compile(None)); }
            ui.separator();
            if item(ui, "diag", "Online & diagnostics", "") { if let Some(d) = app.cur_plc() { app.core.act(Action::OpenEditor { kind: EdKind::Diag, dev: d.clone(), obj: d, net: None, line: None }); } }
        });
        ui.menu_button("Options", |ui| {
            dark_toggle(ui);
        });
        ui.menu_button("Tools", |ui| {
            if item(ui, "", "Load example project", "") { app.core.act(Action::OpenExample); }
        });
        ui.menu_button("Window", |ui| {
            if item(ui, "", "Close all editors", "") { app.core.act(Action::CloseAll); }
        });
        ui.menu_button("Help", |ui| {
            if item(ui, "info", "Quick start guide", "") { app.core.act(Action::Help); }
            if item(ui, "", "About FakeTIA", "") { app.core.act(Action::About); }
        });
    });
}

fn toolbar(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        if theme::icon_btn(ui, "new", "New project", false).clicked() { app.portal.act = "create".into(); app.core.act(Action::ShowPortal); }
        if theme::icon_btn(ui, "open", "Open project", false).clicked() { app.portal.act = "open".into(); app.core.act(Action::ShowPortal); }
        if theme::icon_text_btn(ui, "save", "Save project", "Save project (Ctrl+S)").clicked() { app.core.act(Action::Save); }
        theme::sep(ui);
        if theme::icon_btn(ui, "cut", "Cut (Ctrl+X)", false).clicked() { app.core.act(Action::EdCmd("cut".into())); }
        if theme::icon_btn(ui, "copy", "Copy (Ctrl+C)", false).clicked() { app.core.act(Action::EdCmd("copy".into())); }
        if theme::icon_btn(ui, "paste", "Paste (Ctrl+V)", false).clicked() { app.core.act(Action::EdCmd("paste".into())); }
        if theme::icon_btn(ui, "del", "Delete (Del)", false).clicked() { app.core.act(Action::EdCmd("delete".into())); }
        if theme::icon_btn(ui, "undo", "Undo (Ctrl+Z)", false).clicked() { app.core.act(Action::Undo); }
        if theme::icon_btn(ui, "redo", "Redo (Ctrl+Y)", false).clicked() { app.core.act(Action::Redo); }
        theme::sep(ui);
        if theme::icon_btn(ui, "compile", "Compile (Ctrl+B)", false).clicked() { app.core.act(Action::Compile(None)); }
        if theme::icon_btn(ui, "download", "Download to device (Ctrl+L)", false).clicked() { app.core.act(Action::Download(None)); }
        if theme::icon_btn(ui, "simstart", "Start simulation", false).clicked() { app.core.act(Action::SimStart(None)); }
        if theme::icon_btn(ui, "simstop", "Stop simulation", false).clicked() { app.core.act(Action::SimStop(None)); }
        theme::sep(ui);
        if theme::icon_text_btn(ui, "online", "Go online", "Go online (Ctrl+K)").clicked() { app.core.act(Action::GoOnline(None)); }
        if theme::icon_text_btn(ui, "offline", "Go offline", "Go offline (Ctrl+M)").clicked() { app.core.act(Action::GoOffline(None)); }
        let plc = app.cur_plc();
        if theme::icon_btn(ui, "cpurun", "Start CPU", false).clicked() { if let Some(s) = plc.as_ref().and_then(|d| app.core.sims.get_mut(d)) { s.set_mode(true, false); } }
        if theme::icon_btn(ui, "cpustop", "Stop CPU", false).clicked() { if let Some(s) = plc.as_ref().and_then(|d| app.core.sims.get_mut(d)) { s.set_mode(false, false); } }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.vertical(|ui| {
                ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                    ui.label(RichText::new("Training Integrated Automation").size(11.0).color(theme::teal2()));
                    ui.label(RichText::new("P O R T A L").size(17.0).color(theme::teal()));
                });
            });
        });
    });
}

pub fn ed_info(core: &Core, ed: &Ed) -> (String, String, Vec<String>) {
    let Some(p) = &core.proj else { return ("page".into(), "?".into(), vec![]) };
    let d = p.dev(&ed.dev);
    let dname = d.map(|d| d.label()).unwrap_or_default();
    let blk = || d.and_then(|d| d.plc()).and_then(|x| x.block(&ed.obj));
    match ed.kind {
        EdKind::Lad | EdKind::Scl | EdKind::Db => {
            let b = blk();
            let t = b.map(|b| b.label()).unwrap_or_default();
            (b.map(|b| b.ty.to_lowercase()).unwrap_or("ob".into()), t.clone(), vec![dname, "Program blocks".into(), t])
        }
        EdKind::Tags => {
            let t = if ed.obj == "*" { "PLC tags".to_string() } else { d.and_then(|d| d.plc()).and_then(|x| x.tag_tables.iter().find(|t| t.id == ed.obj)).map(|t| t.name.clone()).unwrap_or_default() };
            ("tags".into(), t.clone(), vec![dname, "PLC tags".into(), t])
        }
        EdKind::Watch => { let t = d.and_then(|d| d.plc()).and_then(|x| x.watch_tables.iter().find(|t| t.id == ed.obj)).map(|t| t.name.clone()).unwrap_or_default(); ("watch".into(), t.clone(), vec![dname, "Watch and force tables".into(), t]) }
        EdKind::DevCfg => ("devcfg".into(), d.map(|d| d.name.clone()).unwrap_or_default(), vec![dname, "Device configuration".into()]),
        EdKind::NetView => ("network".into(), "Devices & networks".into(), vec!["Devices & networks".into()]),
        EdKind::Diag => ("diag".into(), format!("{} - Online & diagnostics", d.map(|d| d.name.clone()).unwrap_or_default()), vec![dname, "Online & diagnostics".into()]),
        EdKind::Screen => { let t = d.and_then(|d| d.hmi()).and_then(|h| h.screens.iter().find(|s| s.id == ed.obj)).map(|s| s.name.clone()).unwrap_or_default(); ("screen".into(), t.clone(), vec![dname, "Screens".into(), t]) }
        EdKind::HmiTags => { let t = if ed.obj == "*" { "HMI tags".to_string() } else { d.and_then(|d| d.hmi()).and_then(|h| h.tag_tables.iter().find(|t| t.id == ed.obj)).map(|t| t.name.clone()).unwrap_or_default() }; ("hmitags".into(), t.clone(), vec![dname, "HMI tags".into(), t]) }
        EdKind::HmiConn => ("conn".into(), "Connections".into(), vec![dname, "Connections".into()]),
        EdKind::Alarms => ("alarm".into(), "HMI alarms".into(), vec![dname, "HMI alarms".into()]),
        EdKind::RtSet => ("gear".into(), "Runtime settings".into(), vec![dname, "Runtime settings".into()]),
    }
}

fn statusbar(app: &mut App, ui: &mut Ui) {
    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if ui.add(egui::Button::new("\u{25C2}  Portal view").min_size(Vec2::new(110.0, 24.0))).clicked() { app.core.act(Action::ShowPortal); }
        if ui.add(egui::Button::new("Overview").min_size(Vec2::new(80.0, 24.0))).clicked() { if let Some(d) = app.cur_dev() { let _ = d; app.core.act(Action::OpenEditor { kind: EdKind::NetView, dev: app.cur_dev().unwrap(), obj: "net".into(), net: None, line: None }); } }
        let tabs: Vec<(String, String)> = app.eds.iter().map(|e| { let (i, t, _) = ed_info(&app.core, e); (i, t) }).collect();
        let avail = ui.available_width() - 360.0;
        let w = if tabs.is_empty() { 0.0 } else { (avail / tabs.len() as f32).clamp(60.0, 170.0) };
        for (i, (icon, title)) in tabs.iter().enumerate() {
            let on = app.active == Some(i);
            let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::click());
            ui.painter().rect(r, 2, if on { theme::content() } else if resp.hovered() { theme::hover() } else { theme::head2() }, Stroke::new(1.0, if on { theme::teal2() } else { theme::line() }), egui::StrokeKind::Inside);
            ui::icons::paint(ui.painter(), Rect::from_min_size(r.min + Vec2::new(5.0, 4.0), Vec2::splat(16.0)), icon);
            let clip = ui.painter().with_clip_rect(r.shrink(2.0));
            clip.text(r.left_center() + Vec2::new(25.0, 0.0), Align2::LEFT_CENTER, title, FontId::proportional(12.5), if on { theme::text() } else { theme::muted() });
            if resp.clicked() { app.core.act(Action::Activate(i)); }
            if resp.middle_clicked() { app.core.act(Action::CloseEditor(i)); }
            resp.context_menu(|ui| { if ui.button("Close").clicked() { app.core.act(Action::CloseEditor(i)); ui.close(); } if ui.button("Close all").clicked() { app.core.act(Action::CloseAll); ui.close(); } });
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(s) = app.core.status.last() {
                ui.label(RichText::new(&s.msg).size(12.5));
                let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                ui::icons::paint(ui.painter(), r, theme::msg_icon(s.ty));
            }
        });
    });
}

fn editor_area(app: &mut App, ui: &mut Ui) {
    let Some(i) = app.active.filter(|i| *i < app.eds.len()) else {
        ui.centered_and_justified(|ui| {
            ui.label(RichText::new("Double-click an object in the project tree to open it.").color(theme::muted()));
        });
        return;
    };
    let (_, _, crumbs) = ed_info(&app.core, &app.eds[i]);
    let online = app.core.is_online(&app.eds[i].dev) && matches!(app.eds[i].kind, EdKind::Lad | EdKind::Scl | EdKind::Db | EdKind::Tags | EdKind::Watch | EdKind::Diag);
    // header with breadcrumbs
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 0, if online { theme::orange() } else { theme::head() });
    let pname = app.core.proj.as_ref().map(|p| p.name.clone()).unwrap_or_default();
    let mut x = r.left() + 8.0;
    let mut parts = vec![pname];
    parts.extend(crumbs);
    for (k, c) in parts.iter().enumerate() {
        let rr = p.text(egui::pos2(x, r.center().y), Align2::LEFT_CENTER, c, FontId::proportional(13.0), theme::text());
        x = rr.right() + 6.0;
        if k + 1 < parts.len() { let rr = p.text(egui::pos2(x, r.center().y), Align2::LEFT_CENTER, "\u{25B8}", FontId::proportional(10.0), theme::muted()); x = rr.right() + 6.0; }
    }
    let close = Rect::from_center_size(egui::pos2(r.right() - 14.0, r.center().y), Vec2::splat(18.0));
    let cr = ui.interact(close, ui.scope_id().with("closeed"), Sense::click());
    ui.painter().text(close.center(), Align2::CENTER_CENTER, "\u{2715}", FontId::proportional(13.0), if cr.hovered() { theme::red() } else { theme::text() });
    if cr.clicked() { app.core.act(Action::CloseEditor(i)); }
    let App { core, eds, tc_state, .. } = app;
    let ed = &mut eds[i];
    match ed.kind {
        EdKind::Lad => ui::ed_lad::show(ed, core, ui),
        EdKind::Scl => ui::ed_scl::show(ed, core, ui),
        EdKind::Db => ui::ed_tables::db(ed, core, ui),
        EdKind::Tags => ui::ed_tables::tags(ed, core, ui),
        EdKind::Watch => ui::ed_tables::watch(ed, core, ui),
        EdKind::HmiTags => ui::ed_tables::hmi_tags(ed, core, ui),
        EdKind::HmiConn => ui::ed_tables::hmi_conn(ed, core, ui),
        EdKind::Alarms => ui::ed_tables::alarms(ed, core, ui),
        EdKind::DevCfg => ui::ed_dev::devcfg(ed, core, ui),
        EdKind::NetView => ui::ed_dev::netview(ed, core, ui),
        EdKind::Diag => ui::ed_dev::diag(ed, core, ui),
        EdKind::RtSet => ui::ed_dev::rtset(ed, core, ui),
        EdKind::Screen => ui::ed_screen::show(ed, core, ui, tc_state),
    }
    let _ = Mode::Run;
}
