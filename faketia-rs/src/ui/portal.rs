//! Portal view (start page with task-oriented categories).

use egui::{Align2, Color32, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::app::{Action, App, EdKind};
use crate::model::{self, DevType};
use crate::ui::{icons, theme};

pub struct PortalState {
    pub cat: String,
    pub act: String,
    pub name: String,
    pub path: String,
    pub author: String,
    pub comment: String,
    pub recent_sel: Option<String>,
}
impl Default for PortalState {
    fn default() -> Self {
        PortalState { cat: "start".into(), act: "open".into(), name: String::new(), path: "~/Documents/Automation".into(), author: "user".into(), comment: String::new(), recent_sel: None }
    }
}

pub const FIRST_STEPS: &[&str] = &[
    "1. Create a new project (Start > Create new project).",
    "2. Project view: double-click \"Add new device\" and choose a CPU (e.g. CPU 1214C DC/DC/DC).",
    "3. Open PLC tags > Default tag table and define your tags (name, data type, address such as %I0.0, %Q0.0, %M10.0).",
    "4. Open Program blocks > Main [OB1]. Insert contacts and coils from the favorites bar or drag instructions from the Instructions task card. Click <??.?> to enter an operand.",
    "5. Compile (Ctrl+B) and check Inspector > Info > Compile.",
    "6. Click \"Start simulation\". PLCSIM opens and the download dialog appears: Load > Load > Finish (Start all).",
    "7. Go online (Ctrl+K) and switch monitoring on (glasses icon). Use the PLCSIM switches to change inputs.",
    "8. Add an HMI (e.g. KTP700 Basic), draw objects on the Root screen from the Toolbox and set their tags, animations and events. Then select the HMI and click \"Start simulation\" to run it.",
];

const CATS: &[(&str, &str, &str)] = &[
    ("start", "Start", "start"),
    ("dev", "Devices &\nnetworks", "pv-dev"),
    ("plc", "PLC\nprogramming", "pv-plc"),
    ("motion", "Motion &\ntechnology", "pv-motion"),
    ("hmi", "Visualization", "pv-hmi"),
    ("diag", "Online &\nDiagnostics", "pv-diag"),
];

pub fn show(app: &mut App, ui: &mut Ui) {
    let full = ui.max_rect();
    let p = ui.painter();
    // background gradient
    let mesh = {
        let mut m = egui::Mesh::default();
        let (c1, c2) = (Color32::from_rgb(0x1f, 0x33, 0x40), Color32::from_rgb(0x2f, 0x4f, 0x60));
        m.colored_vertex(full.left_top(), c1); m.colored_vertex(full.right_top(), c2);
        m.colored_vertex(full.right_bottom(), c1); m.colored_vertex(full.left_bottom(), c2);
        m.add_triangle(0, 1, 2); m.add_triangle(0, 2, 3);
        m
    };
    p.add(egui::Shape::mesh(mesh));
    p.text(full.right_top() + Vec2::new(-30.0, 22.0), Align2::RIGHT_CENTER, "Training Integrated Automation", FontId::proportional(14.0), Color32::from_rgb(0xbf, 0xd6, 0xde));
    p.text(full.right_top() + Vec2::new(-30.0, 46.0), Align2::RIGHT_CENTER, "P O R T A L", FontId::proportional(24.0), Color32::WHITE);
    let has = app.core.proj.is_some();
    // categories
    let mut y = full.top() + 80.0;
    for (k, label, icon) in CATS {
        let r = Rect::from_min_size(egui::pos2(full.left() + 18.0, y), Vec2::new(210.0, 60.0));
        let resp = ui.interact(r, ui.scope_id().with(("cat", k)), Sense::click());
        let on = app.portal.cat == *k;
        let enabled = has || *k == "start";
        let p = ui.painter();
        if on { p.rect_filled(r, 2, Color32::from_rgb(0x1c, 0x9a, 0xa6)); } else if resp.hovered() && enabled { p.rect_filled(r, 2, Color32::from_rgba_unmultiplied(255, 255, 255, 25)); }
        let ir = Rect::from_center_size(egui::pos2(r.left() + 32.0, r.center().y), Vec2::splat(34.0));
        p.circle_stroke(ir.center(), 18.0, Stroke::new(1.5, Color32::from_rgba_unmultiplied(255, 255, 255, if enabled { 200 } else { 90 })));
        icons::paint(p, Rect::from_center_size(ir.center(), Vec2::splat(20.0)), icon);
        p.text(egui::pos2(r.left() + 62.0, r.center().y), Align2::LEFT_CENTER, label, FontId::proportional(14.0), if enabled { Color32::WHITE } else { Color32::from_rgb(0x84, 0x97, 0xa3) });
        if resp.clicked() && enabled { app.portal.cat = k.to_string(); app.portal.act = default_act(k).into(); }
        y += 66.0;
    }
    // actions
    let acts = actions(app);
    let ax = full.left() + 250.0;
    ui.painter().vline(ax - 10.0, (full.top() + 80.0)..=(full.bottom() - 60.0), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 40)));
    let mut y = full.top() + 80.0;
    for (k, label, enabled) in &acts {
        let r = Rect::from_min_size(egui::pos2(ax, y), Vec2::new(230.0, 30.0));
        let resp = ui.interact(r, ui.scope_id().with(("act", k)), Sense::click());
        let on = app.portal.act == *k;
        let p = ui.painter();
        if on { p.rect_filled(r, 2, Color32::from_rgb(0xf3, 0xf6, 0xf8)); } else if resp.hovered() && *enabled { p.rect_filled(r, 2, Color32::from_rgba_unmultiplied(255, 255, 255, 25)); }
        p.text(r.left_center() + Vec2::new(10.0, 0.0), Align2::LEFT_CENTER, *label, FontId::proportional(14.0), if on { theme::TEAL } else if *enabled { Color32::WHITE } else { Color32::from_rgb(0x84, 0x97, 0xa3) });
        if resp.clicked() && *enabled { run_act(app, k); }
        y += 34.0;
    }
    // content
    let cr = Rect::from_min_max(egui::pos2(ax + 250.0, full.top() + 80.0), egui::pos2(full.right() - 20.0, full.bottom() - 60.0));
    ui.painter().rect(cr, 2, Color32::from_rgb(0xf3, 0xf6, 0xf8), Stroke::NONE, StrokeKind::Inside);
    let mut cui = ui.new_child(egui::UiBuilder::new().max_rect(cr.shrink(18.0)));
    egui::ScrollArea::vertical().id_salt("portal_content").show(&mut cui, |ui| content(app, ui));
    // bottom
    let by = full.bottom() - 30.0;
    if has {
        let r = Rect::from_min_size(egui::pos2(full.left() + 20.0, by - 12.0), Vec2::new(140.0, 24.0));
        let resp = ui.interact(r, ui.scope_id().with("toproj"), Sense::click());
        ui.painter().text(r.left_center(), Align2::LEFT_CENTER, "\u{25B8} Project view", FontId::proportional(15.0), if resp.hovered() { Color32::WHITE } else { Color32::from_rgb(0x9f, 0xe3, 0xea) });
        if resp.clicked() { app.core.act(Action::ShowProject); }
        let p = app.core.proj();
        ui.painter().text(egui::pos2(full.right() - 20.0, by), Align2::RIGHT_CENTER, format!("Opened project: {}/{}", p.path, p.name), FontId::proportional(13.0), Color32::from_rgb(0xbb, 0xcc, 0xdd));
    }
}

fn default_act(cat: &str) -> &'static str {
    match cat { "start" => "open", "dev" => "show", "plc" => "show", "hmi" => "show", "diag" => "acc", _ => "info" }
}

fn actions(app: &App) -> Vec<(&'static str, &'static str, bool)> {
    let has = app.core.proj.is_some();
    match app.portal.cat.as_str() {
        "start" => vec![("open", "Open existing project", true), ("create", "Create new project", true), ("example", "Open example project", true), ("close", "Close project", has), ("", "", false), ("steps", "First steps", true), ("help", "Help", true)],
        "dev" => vec![("show", "Show all devices", true), ("add", "Add new device", true), ("net", "Configure networks", true)],
        "plc" => vec![("show", "Show all objects", true), ("addblk", "Add new block", true)],
        "hmi" => vec![("show", "Show all screens", true), ("addhmi", "Add new HMI device", true)],
        "diag" => vec![("acc", "Accessible devices", true), ("sim", "Start simulation", true)],
        _ => vec![("info", "Motion & technology", true)],
    }
}

fn run_act(app: &mut App, k: &str) {
    match (app.portal.cat.as_str(), k) {
        ("start", "example") => app.core.act(Action::OpenExample),
        ("start", "close") => app.core.act(Action::CloseProject),
        ("dev", "add") => { app.core.act(Action::ShowProject); app.core.act(Action::AddDevice(DevType::Plc)); }
        ("dev", "net") => { if let Some(d) = app.cur_dev() { app.core.act(Action::OpenEditor { kind: EdKind::NetView, dev: d, obj: "net".into(), net: None, line: None }); } }
        ("plc", "addblk") => { if let Some(d) = app.cur_plc() { app.core.act(Action::AddBlock(d)); } else { app.core.alert("Add a PLC first (Devices & networks > Add new device)."); } }
        ("hmi", "addhmi") => { app.core.act(Action::ShowProject); app.core.act(Action::AddDevice(DevType::Hmi)); }
        ("diag", "sim") => { if let Some(d) = app.cur_plc() { app.core.act(Action::ShowProject); app.core.act(Action::SimStart(Some(d))); } }
        _ => app.portal.act = k.to_string(),
    }
}

fn h2(ui: &mut Ui, t: &str) { ui.label(RichText::new(t).size(20.0).color(theme::TEAL)); ui.add_space(10.0); }

fn content(app: &mut App, ui: &mut Ui) {
    let cat = app.portal.cat.clone();
    let act = app.portal.act.clone();
    match (cat.as_str(), act.as_str()) {
        ("start", "open") => {
            h2(ui, "Open existing project");
            theme::hint(ui, "Recently used:");
            let list = model::recent_list();
            if app.portal.recent_sel.is_none() { app.portal.recent_sel = list.first().map(|r| r.file.clone()); }
            egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, theme::LINE)).inner_margin(6).show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::Grid::new("recent").num_columns(3).striped(true).spacing([30.0, 4.0]).show(ui, |ui| {
                    ui.label(RichText::new("Project").strong()); ui.label(RichText::new("Path").strong()); ui.label(RichText::new("Last change").strong()); ui.end_row();
                    for r in &list {
                        let sel = app.portal.recent_sel.as_deref() == Some(r.file.as_str());
                        let resp = ui.selectable_label(sel, format!("\u{1F5CE} {}", r.name));
                        if resp.clicked() { app.portal.recent_sel = Some(r.file.clone()); }
                        if resp.double_clicked() { app.core.act(Action::OpenFile(r.file.clone().into())); }
                        ui.label(&r.file);
                        ui.label(r.modified.replace('T', " ").trim_end_matches('Z').to_string());
                        ui.end_row();
                    }
                });
                if list.is_empty() { theme::hint(ui, "No saved projects yet. Create a new project or open the example project."); }
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button("Browse... (.ftia file)").clicked() { app.core.act(Action::BrowseOpen); }
                if ui.button("Remove from list").clicked() { if let Some(f) = app.portal.recent_sel.take() { model::recent_remove(&f); } }
                if ui.add_enabled(app.portal.recent_sel.is_some(), egui::Button::new(RichText::new("Open").color(Color32::WHITE)).fill(theme::TEAL2).min_size(Vec2::new(80.0, 24.0))).clicked() {
                    if let Some(f) = app.portal.recent_sel.clone() { app.core.act(Action::OpenFile(f.into())); }
                }
            });
        }
        ("start", "create") => {
            h2(ui, "Create new project");
            let st = &mut app.portal;
            if st.name.is_empty() { st.name = "Project1".into(); }
            theme::form_row(ui, "Project name:", |ui| ui.add(egui::TextEdit::singleline(&mut st.name).desired_width(320.0)));
            theme::form_row(ui, "Path:", |ui| ui.add(egui::TextEdit::singleline(&mut st.path).desired_width(320.0)));
            theme::form_row(ui, "Version:", |ui| ui.label("V1 (FakeTIA)"));
            theme::form_row(ui, "Author:", |ui| ui.add(egui::TextEdit::singleline(&mut st.author).desired_width(320.0)));
            theme::form_row(ui, "Comment:", |ui| ui.add(egui::TextEdit::multiline(&mut st.comment).desired_width(320.0).desired_rows(3)));
            ui.add_space(10.0);
            if ui.add(egui::Button::new(RichText::new("Create").color(Color32::WHITE)).fill(theme::TEAL2).min_size(Vec2::new(90.0, 26.0))).clicked() {
                let a = Action::NewProject { name: st.name.trim().to_string(), path: st.path.trim().to_string(), author: st.author.clone(), comment: st.comment.clone() };
                st.name.clear();
                app.core.act(a);
            }
            ui.add_space(6.0);
            theme::hint(ui, "The project is saved as <path>/<name>.ftia when you click Save project (Ctrl+S).");
        }
        ("start", "steps") | ("start", "help") => {
            h2(ui, if act == "steps" { "First steps" } else { "Help" });
            for s in FIRST_STEPS { ui.label(*s); ui.add_space(4.0); }
            if act == "help" {
                ui.add_space(10.0);
                theme::hint(ui, "Keyboard: Ctrl+S save, Ctrl+B compile, Ctrl+L download, Ctrl+K/Ctrl+M go online/offline, Ctrl+Z/Ctrl+Y undo/redo. LAD: Shift+F2 NO contact, Shift+F3 NC contact, Shift+F7 coil, Shift+F5 empty box, Shift+F8 open branch, Shift+F9 close branch, Ctrl+R new network.");
                ui.add_space(6.0);
                theme::hint(ui, "FakeTIA is an independent training tool and is not affiliated with any PLC vendor.");
            }
        }
        ("start", _) => { h2(ui, "Start"); ui.label("Choose an action on the left."); }
        (_, _) if app.core.proj.is_none() => { ui.label("Open or create a project first."); }
        ("dev", "show") | ("dev", "net") => {
            h2(ui, "Show all devices");
            let devs: Vec<(String, String, DevType)> = app.core.proj().devices.iter().map(|d| (d.id.clone(), d.label(), d.dtype())).collect();
            ui.horizontal_wrapped(|ui| {
                for (id, label, ty) in devs {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(190.0, 140.0), Sense::click());
                    ui.painter().rect(r, 2, if resp.hovered() { theme::HOVER } else { Color32::WHITE }, Stroke::new(1.0, theme::LINE), StrokeKind::Inside);
                    icons::paint(ui.painter(), Rect::from_center_size(r.center() - Vec2::new(0.0, 15.0), Vec2::splat(56.0)), if ty == DevType::Plc { "plc" } else { "hmi" });
                    ui.painter().text(r.center_bottom() - Vec2::new(0.0, 20.0), Align2::CENTER_CENTER, label, FontId::proportional(12.0), theme::TEXT);
                    if resp.clicked() { app.core.act(Action::OpenEditor { kind: EdKind::DevCfg, dev: id.clone(), obj: id, net: None, line: None }); }
                }
            });
            ui.add_space(10.0);
            if ui.button("Add new device...").clicked() { app.core.act(Action::ShowProject); app.core.act(Action::AddDevice(DevType::Plc)); }
        }
        ("plc", _) => {
            h2(ui, "Show all objects");
            let list: Vec<(String, String, Vec<(String, String, String)>)> = app.core.proj().plcs().map(|d| (d.id.clone(), d.label(), d.plc().unwrap().blocks.iter().map(|b| (b.id.clone(), b.label(), b.lang.clone())).collect())).collect();
            for (dev, label, blocks) in list {
                ui.label(RichText::new(label).strong().color(theme::TEAL));
                for (id, bl, lang) in blocks {
                    if ui.link(format!("{bl}   ({lang})")).clicked() { app.core.act(Action::OpenBlock { dev: dev.clone(), blk: id, net: None, line: None }); }
                }
                ui.add_space(8.0);
            }
        }
        ("hmi", _) => {
            h2(ui, "Show all screens");
            let list: Vec<(String, String, Vec<(String, String)>)> = app.core.proj().hmis().map(|d| (d.id.clone(), d.label(), d.hmi().unwrap().screens.iter().map(|s| (s.id.clone(), s.name.clone())).collect())).collect();
            if list.is_empty() { theme::hint(ui, "No HMI device yet. Use \"Add new HMI device\"."); }
            for (dev, label, scr) in list {
                ui.label(RichText::new(label).strong().color(theme::TEAL));
                for (id, n) in scr { if ui.link(n).clicked() { app.core.act(Action::OpenEditor { kind: EdKind::Screen, dev: dev.clone(), obj: id, net: None, line: None }); } }
                ui.add_space(8.0);
            }
        }
        ("diag", _) => {
            h2(ui, "Accessible devices");
            if app.core.sims.is_empty() { ui.label("No accessible devices. Start the PLC simulation (PLCSIM) to make a device accessible."); }
            for s in app.core.sims.values() { ui.label(format!("{}   {}   IP {}   {}", s.name, s.model, s.ip, if s.state == crate::plc::Mode::Run { "RUN" } else { "STOP" })); }
        }
        _ => { h2(ui, "Motion & technology"); ui.label("Motion control and technology objects are not part of this practice simulator."); }
    }
}
