//! Project tree and details view.

use std::collections::HashSet;

use egui::{Align2, Color32, FontId, Rect, RichText, Sense, Stroke, Ui, Vec2};

use crate::app::{Action, App, EdKind, Sel};
use crate::model::{uid, unique_name, DevType, HmiTagTable, Project, TagTable, WatchTable};
use crate::ui::dialogs::{ConfirmAct, Dialog};
use crate::ui::{self, theme, Drag};

#[derive(Default)]
pub struct TreeState {
    pub expanded: HashSet<String>,
    pub sel: Option<String>,
    pub rename: Option<(String, String)>,
    /// Details view source: (device id, "tags" table id | "db" block id)
    pub details: Option<(String, String, String)>,
}
impl TreeState {
    pub fn new() -> TreeState { let mut t = TreeState::default(); t.expanded.insert("proj".into()); t }
}

#[derive(Clone, Debug)]
enum Cmd {
    Open,
    Rename,
    Delete,
    Compile(String),
    SimStart(String),
    GoOnline(String),
    GoOffline(String),
    Download(String),
    AddBlock(String),
    AddScreen(String),
    AddTagTable(String),
    AddWatch(String),
    AddHmiTable(String),
}

struct Node {
    key: String,
    label: String,
    icon: &'static str,
    status: Option<&'static str>,
    kids: Vec<Node>,
    open: Option<Action>,
    sel: Option<Sel>,
    dev: Option<String>,
    ctx: Vec<(&'static str, Cmd)>,
    drag: Option<Drag>,
    details: Option<(String, String, String)>,
}
impl Node {
    fn new(key: impl Into<String>, label: impl Into<String>, icon: &'static str) -> Node {
        Node { key: key.into(), label: label.into(), icon, status: None, kids: vec![], open: None, sel: None, dev: None, ctx: vec![], drag: None, details: None }
    }
    fn open(mut self, a: Action) -> Self { self.open = Some(a); self }
    fn dev(mut self, d: &str) -> Self { self.dev = Some(d.into()); self }
    fn kids(mut self, k: Vec<Node>) -> Self { self.kids = k; self }
}

fn ed(kind: EdKind, dev: &str, obj: &str) -> Action { Action::OpenEditor { kind, dev: dev.into(), obj: obj.into(), net: None, line: None } }

fn build(app: &App) -> Vec<Node> {
    let core = &app.core;
    let Some(p) = &core.proj else { return vec![] };
    let mut devs = vec![Node::new("adddev", "Add new device", "add").open(Action::AddDevice(DevType::Plc)), Node::new("net", "Devices & networks", "network").open(Action::OpenEditor { kind: EdKind::NetView, dev: p.devices.first().map(|d| d.id.clone()).unwrap_or_default(), obj: "net".into(), net: None, line: None })];
    for d in &p.devices {
        let id = d.id.as_str();
        let mut n = Node::new(format!("dev:{id}"), d.label(), if d.dtype() == DevType::Plc { "plc" } else { "hmi" }).dev(id);
        n.sel = Some(Sel::Device(id.into()));
        n.ctx = vec![("Open device configuration", Cmd::Open), ("Rename", Cmd::Rename), ("Compile", Cmd::Compile(id.into())), ("Start simulation", Cmd::SimStart(id.into()))];
        n.open = Some(ed(EdKind::DevCfg, id, id));
        if let Some(plc) = d.plc() {
            n.ctx.extend([("Download to device", Cmd::Download(id.into())), ("Go online", Cmd::GoOnline(id.into())), ("Go offline", Cmd::GoOffline(id.into())), ("Delete", Cmd::Delete)]);
            if core.is_online(id) { n.status = Some(if core.sims.get(id).map(|s| s.error).unwrap_or(false) { "err" } else { "ok" }); }
            let mut blocks = vec![Node::new(format!("addblk:{id}"), "Add new block", "add").open(Action::AddBlock(id.into())).dev(id)];
            let mut sys = vec![];
            let mut sorted: Vec<&crate::model::Block> = plc.blocks.iter().collect();
            sorted.sort_by(|a, b| { let o = |t: &str| match t { "OB" => 0, "FB" => 1, "FC" => 2, _ => 3 }; (o(&a.ty), a.number as i64).cmp(&(o(&b.ty), b.number as i64)) });
            for b in sorted {
                let mut bn = Node::new(format!("blk:{}", b.id), b.label(), match b.ty.as_str() { "OB" => "ob", "FB" => "fb", "FC" => "fc", _ => "db" }).dev(id).open(Action::OpenBlock { dev: id.into(), blk: b.id.clone(), net: None, line: None });
                bn.sel = Some(Sel::Block(id.into(), b.id.clone()));
                bn.status = core.block_state(id, b).map(|s| if s { "same" } else { "diff" });
                bn.ctx = vec![("Open", Cmd::Open), ("Rename", Cmd::Rename), ("Compile", Cmd::Compile(id.into())), ("Delete", Cmd::Delete)];
                bn.drag = Some(Drag::Block(id.into(), b.id.clone()));
                if b.is_db() { bn.details = Some((id.into(), "db".into(), b.id.clone())); }
                if b.system { sys.push(bn); } else { blocks.push(bn); }
            }
            blocks.push(Node::new(format!("sysblk:{id}"), "System blocks", "folder").kids(sys));
            let mut tags = vec![
                Node::new(format!("alltags:{id}"), "Show all tags", "tags").open(ed(EdKind::Tags, id, "*")),
                Node::new(format!("addtt:{id}"), "Add new tag table", "add").dev(id),
            ];
            tags[1].ctx = vec![("Add", Cmd::AddTagTable(id.into()))];
            for t in &plc.tag_tables {
                let mut tn = Node::new(format!("ttab:{}", t.id), format!("{} [{}]", t.name, t.tags.len()), "tags").dev(id).open(ed(EdKind::Tags, id, &t.id));
                tn.ctx = vec![("Open", Cmd::Open), ("Rename", Cmd::Rename), ("Delete", Cmd::Delete)];
                tn.details = Some((id.into(), "tags".into(), t.id.clone()));
                tags.push(tn);
            }
            let mut wts = vec![Node::new(format!("addwt:{id}"), "Add new watch table", "add").dev(id)];
            for w in &plc.watch_tables {
                let mut wn = Node::new(format!("wtab:{}", w.id), w.name.clone(), "watch").dev(id).open(ed(EdKind::Watch, id, &w.id));
                wn.ctx = vec![("Open", Cmd::Open), ("Rename", Cmd::Rename), ("Delete", Cmd::Delete)];
                wts.push(wn);
            }
            n.kids = vec![
                Node::new(format!("cfg:{id}"), "Device configuration", "devcfg").dev(id).open(ed(EdKind::DevCfg, id, id)),
                Node::new(format!("diag:{id}"), "Online & diagnostics", "diag").dev(id).open(ed(EdKind::Diag, id, id)),
                Node::new(format!("blocks:{id}"), "Program blocks", "folder").dev(id).kids(blocks),
                Node::new(format!("techobj:{id}"), "Technology objects", "folder").dev(id),
                Node::new(format!("tags:{id}"), "PLC tags", "folder").dev(id).kids(tags),
                Node::new(format!("wt:{id}"), "Watch and force tables", "folder").dev(id).kids(wts),
            ];
            n.kids[2].ctx = vec![("Add new block", Cmd::AddBlock(id.into()))];
        } else if let Some(h) = d.hmi() {
            n.ctx.push(("Delete", Cmd::Delete));
            if core.rts.contains_key(id) { n.status = Some("ok"); }
            let mut scr = vec![Node::new(format!("addscr:{id}"), "Add new screen", "add").dev(id)];
            for s in &h.screens {
                let mut sn = Node::new(format!("scr:{}", s.id), s.name.clone(), "screen").dev(id).open(ed(EdKind::Screen, id, &s.id));
                sn.sel = Some(Sel::Screen(id.into(), s.id.clone()));
                sn.ctx = vec![("Open", Cmd::Open), ("Rename", Cmd::Rename), ("Delete", Cmd::Delete)];
                scr.push(sn);
            }
            let mut ht = vec![Node::new(format!("allht:{id}"), "Show all tags", "hmitags").dev(id).open(ed(EdKind::HmiTags, id, "*")), Node::new(format!("addht:{id}"), "Add new tag table", "add").dev(id)];
            for t in &h.tag_tables {
                let mut tn = Node::new(format!("htab:{}", t.id), format!("{} [{}]", t.name, t.tags.len()), "hmitags").dev(id).open(ed(EdKind::HmiTags, id, &t.id));
                tn.ctx = vec![("Open", Cmd::Open), ("Rename", Cmd::Rename), ("Delete", Cmd::Delete)];
                ht.push(tn);
            }
            n.kids = vec![
                Node::new(format!("cfg:{id}"), "Device configuration", "devcfg").dev(id).open(ed(EdKind::DevCfg, id, id)),
                Node::new(format!("rts:{id}"), "Runtime settings", "gear").dev(id).open(ed(EdKind::RtSet, id, id)),
                Node::new(format!("screens:{id}"), "Screens", "folder").dev(id).kids(scr),
                Node::new(format!("hmitags:{id}"), "HMI tags", "folder").dev(id).kids(ht),
                Node::new(format!("conns:{id}"), "Connections", "conn").dev(id).open(ed(EdKind::HmiConn, id, id)),
                Node::new(format!("alarms:{id}"), "HMI alarms", "alarm").dev(id).open(ed(EdKind::Alarms, id, id)),
            ];
            n.kids[2].ctx = vec![("Add new screen", Cmd::AddScreen(id.into()))];
        }
        devs.push(n);
    }
    devs.push(Node::new("common", "Common data", "folder"));
    devs.push(Node::new("docs", "Documentation settings", "folder"));
    devs.push(Node::new("lang", "Languages & resources", "network"));
    let mut proj = Node::new("proj", p.name.clone(), "project").kids(devs);
    proj.sel = Some(Sel::Project);
    proj.ctx = vec![("Rename", Cmd::Rename)];
    let mut acc = Node::new("access", "Online access", "online");
    acc.kids = core.sims.values().map(|s| { let mut n = Node::new(format!("acc:{}", s.dev_id), format!("PLCSIM [{}] - {}", s.ip, s.name), "simstart"); n.open = Some(Action::OpenSimWin(s.dev_id.clone())); n }).collect();
    vec![proj, acc, Node::new("card", "Card Reader/USB memory", "print")]
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let online = !app.core.online.is_empty();
    theme::title_bar(ui, "Project tree", online);
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
    ui.painter().text(r.left_center() + Vec2::new(8.0, 0.0), Align2::LEFT_CENTER, "Devices", FontId::proportional(13.0), theme::MUTED);
    ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, Color32::from_rgb(0xe3, 0xe8, 0xec)));
    if app.tree.expanded.is_empty() { app.tree.expanded.insert("proj".into()); }
    let nodes = build(app);
    let details_h = 170.0;
    let avail = ui.available_height() - details_h - 30.0;
    egui::ScrollArea::both().id_salt("treescroll").max_height(avail.max(80.0)).auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for n in &nodes { row(app, ui, n, 0); }
        ui.add_space(8.0);
    });
    // details view
    ui.add_space(2.0);
    theme::title_bar(ui, "Details view", false);
    egui::ScrollArea::vertical().id_salt("details").auto_shrink([false, false]).show(ui, |ui| details(app, ui));
    // F2 rename
    if ui.input(|i| i.key_pressed(egui::Key::F2)) && app.tree.rename.is_none() {
        if let Some(k) = app.tree.sel.clone() { if let Some(n) = find(&nodes, &k) { if n.ctx.iter().any(|c| matches!(c.1, Cmd::Rename)) { app.tree.rename = Some((k, strip_label(&n.label))); } } }
    }
}

fn find<'a>(ns: &'a [Node], key: &str) -> Option<&'a Node> {
    for n in ns { if n.key == key { return Some(n); } if let Some(x) = find(&n.kids, key) { return Some(x); } }
    None
}
fn strip_label(l: &str) -> String { l.split(" [").next().unwrap_or(l).to_string() }

fn row(app: &mut App, ui: &mut Ui, n: &Node, depth: usize) {
    let has_kids = !n.kids.is_empty();
    let open = app.tree.expanded.contains(&n.key);
    let w = ui.available_width().max(260.0);
    let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 20.0), Sense::click_and_drag());
    let x0 = r.left() + 6.0 + depth as f32 * 16.0;
    let sel = app.tree.sel.as_deref() == Some(n.key.as_str());
    let p = ui.painter();
    if sel { p.rect_filled(r, 0, theme::SEL); } else if resp.hovered() { p.rect_filled(r, 0, theme::HOVER); }
    let tw = Rect::from_center_size(egui::pos2(x0 + 5.0, r.center().y), Vec2::splat(12.0));
    if has_kids { p.text(tw.center(), Align2::CENTER_CENTER, if open { "\u{25E2}" } else { "\u{25B7}" }, FontId::proportional(9.0), theme::MUTED); }
    ui::icons::paint(p, Rect::from_min_size(egui::pos2(x0 + 13.0, r.top() + 2.0), Vec2::splat(16.0)), n.icon);
    let renaming = app.tree.rename.as_ref().filter(|(k, _)| *k == n.key).map(|(_, t)| t.clone());
    if let Some(mut text) = renaming {
        let er = Rect::from_min_size(egui::pos2(x0 + 33.0, r.top() + 1.0), Vec2::new(200.0, 18.0));
        let resp = crate::ui::place(ui, er, egui::TextEdit::singleline(&mut text).id_salt(("ren", &n.key)));
        resp.request_focus();
        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
        let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if esc { app.tree.rename = None; }
        else if enter || resp.lost_focus() { app.tree.rename = None; apply_rename(app, &n.key, text.trim()); }
        else { app.tree.rename = Some((n.key.clone(), text)); }
    } else {
        p.text(egui::pos2(x0 + 34.0, r.center().y), Align2::LEFT_CENTER, &n.label, FontId::proportional(13.0), theme::TEXT);
    }
    if let Some(st) = n.status { ui::icons::paint(ui.painter(), Rect::from_min_size(egui::pos2(r.right() - 22.0, r.top() + 3.0), Vec2::splat(14.0)), st); }
    // interactions
    let toggle_hit = has_kids && resp.clicked() && ui.input(|i| i.pointer.interact_pos()).map(|p| tw.expand(4.0).contains(p)).unwrap_or(false);
    if toggle_hit { if open { app.tree.expanded.remove(&n.key); } else { app.tree.expanded.insert(n.key.clone()); } }
    else if resp.clicked() {
        app.tree.sel = Some(n.key.clone());
        if let Some(d) = &n.dev { app.core.tree_dev = Some(d.clone()); }
        if let Some(s) = &n.sel { app.core.sel = s.clone(); app.core.insp_tab = crate::app::InspTab::Properties; }
        if n.details.is_some() { app.tree.details = n.details.clone(); }
        if n.key.starts_with("addtt:") || n.key.starts_with("addwt:") || n.key.starts_with("addscr:") || n.key.starts_with("addht:") { do_add(app, &n.key); }
    }
    if resp.double_clicked() {
        if let Some(a) = &n.open { app.core.act(a.clone()); }
        else if has_kids { if open { app.tree.expanded.remove(&n.key); } else { app.tree.expanded.insert(n.key.clone()); } }
    }
    if let Some(d) = &n.drag { if resp.drag_started() { resp.dnd_set_drag_payload(d.clone()); } }
    if resp.dragged() { if let Some(d) = &n.drag { ui::drag_tip(ui.ctx(), &match d { Drag::Block(..) => format!("Call {}", strip_label(&n.label)), _ => n.label.clone() }); } }
    if !n.ctx.is_empty() {
        resp.context_menu(|ui| {
            app.tree.sel = Some(n.key.clone());
            for (label, cmd) in &n.ctx {
                if ui.button(*label).clicked() { ui.close(); run_cmd(app, n, cmd.clone()); }
            }
        });
    }
    if has_kids && open { for k in &n.kids { row(app, ui, k, depth + 1); } }
}

fn do_add(app: &mut App, key: &str) {
    let (kind, dev) = key.split_once(':').unwrap();
    let dev = dev.to_string();
    match kind {
        "addtt" => run_cmd_inner(app, Cmd::AddTagTable(dev)),
        "addwt" => run_cmd_inner(app, Cmd::AddWatch(dev)),
        "addscr" => run_cmd_inner(app, Cmd::AddScreen(dev)),
        "addht" => run_cmd_inner(app, Cmd::AddHmiTable(dev)),
        _ => {}
    }
}

fn run_cmd(app: &mut App, n: &Node, cmd: Cmd) {
    match cmd {
        Cmd::Open => { if let Some(a) = &n.open { app.core.act(a.clone()); } }
        Cmd::Rename => app.tree.rename = Some((n.key.clone(), strip_label(&n.label))),
        Cmd::Delete => delete(app, &n.key, &n.label),
        c => run_cmd_inner(app, c),
    }
}

fn run_cmd_inner(app: &mut App, cmd: Cmd) {
    let Some(p) = app.core.proj.as_mut() else { return };
    match cmd {
        Cmd::Compile(d) => app.core.act(Action::Compile(Some(d))),
        Cmd::SimStart(d) => app.core.act(Action::SimStart(Some(d))),
        Cmd::GoOnline(d) => app.core.act(Action::GoOnline(Some(d))),
        Cmd::GoOffline(d) => app.core.act(Action::GoOffline(Some(d))),
        Cmd::Download(d) => app.core.act(Action::Download(Some(d))),
        Cmd::AddBlock(d) => app.core.act(Action::AddBlock(d)),
        Cmd::AddTagTable(d) => {
            let Some(plc) = p.dev_mut(&d).and_then(|x| x.plc_mut()) else { return };
            let names: Vec<String> = plc.tag_tables.iter().map(|t| t.name.clone()).collect();
            let t = TagTable { id: uid(), name: unique_name(&names, "Tag table_1"), tags: vec![], consts: vec![] };
            let id = t.id.clone();
            plc.tag_tables.push(t);
            app.tree.expanded.insert(format!("tags:{d}"));
            app.core.mark("Add tag table");
            app.core.act(ed(EdKind::Tags, &d, &id));
        }
        Cmd::AddWatch(d) => {
            let Some(plc) = p.dev_mut(&d).and_then(|x| x.plc_mut()) else { return };
            let names: Vec<String> = plc.watch_tables.iter().map(|t| t.name.clone()).collect();
            let w = WatchTable { id: uid(), name: unique_name(&names, "Watch table_1"), rows: vec![] };
            let id = w.id.clone();
            plc.watch_tables.push(w);
            app.tree.expanded.insert(format!("wt:{d}"));
            app.core.mark("Add watch table");
            app.core.act(ed(EdKind::Watch, &d, &id));
        }
        Cmd::AddScreen(d) => {
            let Some(dev) = p.dev_mut(&d) else { return };
            let id = crate::hmi::add_screen(dev);
            app.tree.expanded.insert(format!("screens:{d}"));
            app.core.mark("Add screen");
            app.core.act(ed(EdKind::Screen, &d, &id));
        }
        Cmd::AddHmiTable(d) => {
            let Some(h) = p.dev_mut(&d).and_then(|x| x.hmi_mut()) else { return };
            let names: Vec<String> = h.tag_tables.iter().map(|t| t.name.clone()).collect();
            let t = HmiTagTable { id: uid(), name: unique_name(&names, "Tag table_1"), tags: vec![] };
            let id = t.id.clone();
            h.tag_tables.push(t);
            app.tree.expanded.insert(format!("hmitags:{d}"));
            app.core.mark("Add HMI tag table");
            app.core.act(ed(EdKind::HmiTags, &d, &id));
        }
        _ => {}
    }
}

fn delete(app: &mut App, key: &str, label: &str) {
    let Some((kind, id)) = key.split_once(':') else { return };
    let Some(p) = app.core.proj.as_mut() else { return };
    match kind {
        "dev" => app.core.dialogs.push(Dialog::confirm("Delete", &format!("Delete device {label} and all its data?"), "Delete", ConfirmAct::DeleteDevice(id.into()))),
        "blk" => { if let Some(d) = owner_dev(p, |d| d.plc().map(|x| x.block(id).is_some()).unwrap_or(false)) { app.core.dialogs.push(Dialog::confirm("Delete", &format!("Delete block {label}?"), "Delete", ConfirmAct::DeleteBlock(d, id.into()))); } }
        "ttab" => {
            for d in p.devices.iter_mut() { if let Some(plc) = d.plc_mut() { if plc.tag_tables.len() > 1 || !plc.tag_tables.iter().any(|t| t.id == id) { plc.tag_tables.retain(|t| t.id != id); } } }
            app.core.mark("Delete tag table");
        }
        "wtab" => { for d in p.devices.iter_mut() { if let Some(plc) = d.plc_mut() { plc.watch_tables.retain(|t| t.id != id); } } app.core.mark("Delete watch table"); }
        "scr" => {
            for d in p.devices.iter_mut() { if let Some(h) = d.hmi_mut() { if h.screens.iter().any(|s| s.id == id) { if h.screens.len() == 1 { app.core.status("The last screen cannot be deleted.", crate::plc::MsgType::Warn); return; } h.screens.retain(|s| s.id != id); if h.start_screen.as_deref() == Some(id) { h.start_screen = h.screens.first().map(|s| s.id.clone()); } } } }
            app.core.mark("Delete screen");
        }
        "htab" => { for d in p.devices.iter_mut() { if let Some(h) = d.hmi_mut() { if h.tag_tables.len() > 1 { h.tag_tables.retain(|t| t.id != id); } } } app.core.mark("Delete HMI tag table"); }
        _ => {}
    }
}
fn owner_dev(p: &Project, f: impl Fn(&crate::model::Device) -> bool) -> Option<String> { p.devices.iter().find(|d| f(d)).map(|d| d.id.clone()) }

fn apply_rename(app: &mut App, key: &str, v: &str) {
    if v.is_empty() { return; }
    let Some(p) = app.core.proj.as_mut() else { return };
    let ident_ok = v.chars().next().map(|c| c.is_ascii_alphabetic() || c == '_').unwrap_or(false) && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let (kind, id) = key.split_once(':').unwrap_or((key, ""));
    match kind {
        "proj" => p.name = v.into(),
        "dev" => {
            if p.devices.iter().any(|d| d.id != id && d.name.eq_ignore_ascii_case(v)) { app.core.alert("A device with this name already exists."); return; }
            if let Some(d) = p.dev_mut(id) { d.name = v.into(); }
        }
        "blk" => {
            if !ident_ok { app.core.alert("Invalid block name."); return; }
            for d in p.devices.iter_mut() {
                if let Some(plc) = d.plc_mut() {
                    if plc.block(id).is_none() { continue; }
                    if plc.blocks.iter().any(|b| b.id != id && b.name.eq_ignore_ascii_case(v)) { app.core.alert("A block with this name already exists."); return; }
                    let old = plc.block(id).unwrap().name.clone();
                    // update operands that reference the block name
                    let (o1, n1) = (format!("\"{old}\""), format!("\"{v}\""));
                    for b in plc.blocks.iter_mut() {
                        for net in b.networks.iter_mut() { for e in crate::lad::elems_mut(&mut net.rung) { for val in e.ops.values_mut() { if val.starts_with(&o1) { *val = val.replacen(&o1, &n1, 1); } } } }
                        b.scl = b.scl.replace(&o1, &n1);
                    }
                    plc.block_mut(id).unwrap().name = v.into();
                }
            }
        }
        "ttab" => { for d in p.devices.iter_mut() { if let Some(plc) = d.plc_mut() { if let Some(t) = plc.tag_tables.iter_mut().find(|t| t.id == id) { t.name = v.into(); } } } }
        "wtab" => { for d in p.devices.iter_mut() { if let Some(plc) = d.plc_mut() { if let Some(t) = plc.watch_tables.iter_mut().find(|t| t.id == id) { t.name = v.into(); } } } }
        "scr" => { for d in p.devices.iter_mut() { if let Some(h) = d.hmi_mut() { if let Some(s) = h.screens.iter_mut().find(|s| s.id == id) { s.name = v.into(); } } } }
        "htab" => { for d in p.devices.iter_mut() { if let Some(h) = d.hmi_mut() { if let Some(t) = h.tag_tables.iter_mut().find(|t| t.id == id) { t.name = v.into(); } } } }
        _ => return,
    }
    app.core.mark("Rename");
}

fn details(app: &mut App, ui: &mut Ui) {
    let Some((dev, kind, id)) = app.tree.details.clone() else {
        theme::hint(ui, "Select a tag table or data block in the project tree to list its tags here. Tags can be dragged onto operands.");
        return;
    };
    let Some(plc) = app.core.proj.as_ref().and_then(|p| p.dev(&dev)).and_then(|d| d.plc()) else { return };
    let rows: Vec<(String, String, String)> = if kind == "tags" {
        plc.tag_tables.iter().find(|t| t.id == id).map(|t| t.tags.iter().map(|g| (format!("\"{}\"", g.name), g.ty.clone(), g.addr.clone())).collect()).unwrap_or_default()
    } else {
        plc.block(&id).map(|b| { let vs = plc.instance_vars(b); vs.iter().map(|v| (format!("\"{}\".{}", b.name, v.name), v.ty.clone(), String::new())).collect() }).unwrap_or_default()
    };
    egui::Grid::new("details_grid").num_columns(3).striped(true).spacing([10.0, 2.0]).show(ui, |ui| {
        ui.label(RichText::new("Name").strong()); ui.label(RichText::new("Data type").strong()); ui.label(RichText::new("Address").strong()); ui.end_row();
        for (n, t, a) in rows {
            let r = ui.add(egui::Label::new(n.trim_matches('"').to_string()).sense(Sense::drag()));
            if r.drag_started() { r.dnd_set_drag_payload(Drag::Operand(n.clone())); }
            if r.dragged() { ui::drag_tip(ui.ctx(), &n); }
            ui.label(t); ui.label(a); ui.end_row();
        }
    });
}
