//! Application state, actions and the main window layout.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::Instant;

use egui::{Color32, Context};

use crate::hmi;
use crate::model::{self, DevType, History, Project};
use crate::plc::{self, CompileResult, Go, GoKind, MsgType, Sim};
use crate::ui;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdKind { Lad, Scl, Db, Tags, Watch, DevCfg, NetView, Diag, Screen, HmiTags, HmiConn, Alarms, RtSet }

/// LAD editor selection.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum LadSel {
    #[default] None,
    Net(String),
    Elem { nid: String, sid: String, i: usize, j: usize, ids: Vec<String> },
    Slot { nid: String, sid: String, idx: usize },
    Par { nid: String, pid: String },
}
impl LadSel {
    pub fn nid(&self) -> Option<&str> {
        match self { LadSel::None => None, LadSel::Net(n) | LadSel::Elem { nid: n, .. } | LadSel::Slot { nid: n, .. } | LadSel::Par { nid: n, .. } => Some(n) }
    }
}

#[derive(Clone, Debug)]
pub struct OpEdit { pub nid: String, pub eid: String, pub key: String, pub text: String, pub pin_ty: String, pub fresh: bool }

#[derive(Clone, Debug, Default)]
pub struct ScreenDrag { pub kind: u8, pub start: egui::Pos2, pub orig: Vec<(String, f64, f64, f64, f64)>, pub handle: u8, pub moved: bool }

pub struct Ed {
    pub kind: EdKind,
    pub dev: String,
    pub obj: String,
    pub id: egui::Id,
    // LAD
    pub sel: LadSel,
    pub mon: bool,
    pub op_edit: Option<OpEdit>,
    pub collapsed: HashSet<String>,
    pub iface_open: bool,
    pub scroll_to: Option<String>,
    pub box_pick: Option<(String, String, egui::Pos2, String)>,
    // SCL
    pub scl_line: Option<usize>,
    // tables
    pub tab: usize,
    pub new_text: String,
    pub new_text2: String,
    // HMI screen
    pub hsel: Vec<String>,
    pub zoom: f32,
    pub grid: bool,
    pub sdrag: Option<ScreenDrag>,
}
impl Ed {
    pub fn new(kind: EdKind, dev: &str, obj: &str) -> Ed {
        Ed {
            kind, dev: dev.into(), obj: obj.into(), id: egui::Id::unique(("ed", model::uid())),
            sel: LadSel::None, mon: false, op_edit: None, collapsed: HashSet::new(), iface_open: false, scroll_to: None, box_pick: None,
            scl_line: None, tab: 0, new_text: String::new(), new_text2: String::new(),
            hsel: vec![], zoom: 1.0, grid: true, sdrag: None,
        }
    }
}

/// What the inspector shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Sel {
    #[default] None,
    Project,
    Device(String),
    Block(String, String),
    Network(String, String, String),
    Elem(String, String, String),
    Screen(String, String),
    Item(String, String, String),
    Items(usize),
}

#[derive(Clone, Debug)]
pub enum Action {
    OpenEditor { kind: EdKind, dev: String, obj: String, net: Option<String>, line: Option<usize> },
    OpenBlock { dev: String, blk: String, net: Option<String>, line: Option<usize> },
    CloseEditor(usize),
    CloseAll,
    Activate(usize),
    Compile(Option<String>),
    SimStart(Option<String>),
    SimStop(Option<String>),
    GoOnline(Option<String>),
    GoOffline(Option<String>),
    Download(Option<String>),
    OpenSimWin(String),
    NewProject { name: String, path: String, author: String, comment: String },
    OpenFile(PathBuf),
    BrowseOpen,
    OpenExample,
    CloseProject,
    Save,
    SaveAs,
    Export,
    Undo,
    Redo,
    ShowPortal,
    ShowProject,
    Goto(Go),
    AddDevice(DevType),
    AddBlock(String),
    DeleteDevice(String),
    DeleteBlock(String, String),
    /// Command for the active editor (delete, copy, cut, paste, insertNetwork, ...)
    EdCmd(String),
    /// Insert an instruction (LAD) / template (SCL) into the active editor
    InsertInstr(String),
    /// Add an HMI object to the active screen editor (type, graphic shape)
    AddHmiItem(String, Option<String>),
    Help,
    About,
    Quit,
}

#[derive(Clone, Debug)]
pub struct Status { pub msg: String, pub ty: MsgType, pub time: chrono::DateTime<chrono::Local> }

#[derive(Clone, Debug)]
pub enum Clip { LadElems(Vec<model::Node>), LadNet(model::Network), HmiItems(Vec<model::Item>) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View { Portal, Project }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspTab { Properties, Info, Diagnostics }

/// Everything except the open editors (so editors can borrow it mutably).
pub struct Core {
    pub proj: Option<Project>,
    pub file: Option<PathBuf>,
    pub hist: History,
    pub pending: Option<String>,
    pub status: Vec<Status>,
    pub sims: HashMap<String, Sim>,
    pub online: HashSet<String>,
    pub compiles: HashMap<String, CompileResult>,
    pub last_compiled: Option<String>,
    pub rts: HashMap<String, hmi::Runtime>,
    pub simwins: HashSet<String>,
    pub sel: Sel,
    pub actions: Vec<Action>,
    pub dialogs: Vec<ui::dialogs::Dialog>,
    pub clip: Option<Clip>,
    pub insp_tab: InspTab,
    pub info_compile: bool,
    pub insp_sub: usize,
    pub insp_group: usize,
    pub tree_dev: Option<String>,
    pub rt_tick: Instant,
}

impl Core {
    pub fn status(&mut self, msg: impl Into<String>, ty: MsgType) {
        self.status.push(Status { msg: msg.into(), ty, time: chrono::Local::now() });
        if self.status.len() > 300 { self.status.remove(0); }
    }
    /// Request an undo step at the end of the frame.
    pub fn mark(&mut self, label: &str) { self.pending = Some(label.to_string()); }
    pub fn act(&mut self, a: Action) { self.actions.push(a); }
    pub fn alert(&mut self, text: impl Into<String>) { self.dialogs.push(ui::dialogs::Dialog::alert("FakeTIA", text)); }
    pub fn proj(&self) -> &Project { self.proj.as_ref().expect("no project") }
    pub fn proj_mut(&mut self) -> &mut Project { self.proj.as_mut().expect("no project") }
    pub fn is_online(&self, dev: &str) -> bool { self.online.contains(dev) && self.sims.contains_key(dev) }
    pub fn online_sim(&self, dev: &str) -> Option<&Sim> { if self.online.contains(dev) { self.sims.get(dev) } else { None } }
    /// Online/offline comparison of a block: Some(true)=identical, Some(false)=different, None=offline.
    pub fn block_state(&self, dev: &str, blk: &model::Block) -> Option<bool> {
        let sim = self.online_sim(dev)?;
        sim.prog.as_ref()?;
        Some(sim.sigs.get(&blk.id).map(|s| *s == plc::sig(blk)).unwrap_or(false))
    }
}

pub struct App {
    pub core: Core,
    pub eds: Vec<Ed>,
    pub active: Option<usize>,
    pub view: View,
    pub portal: ui::portal::PortalState,
    pub tree: ui::tree::TreeState,
    pub tc: String,
    pub tc_state: ui::taskcards::TcState,
    pub quit_ok: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, example: bool) -> App {
        ui::theme::setup(&cc.egui_ctx);
        let mut app = App {
            core: Core {
                proj: None, file: None, hist: History::default(), pending: None, status: vec![], sims: HashMap::new(), online: HashSet::new(),
                compiles: HashMap::new(), last_compiled: None, rts: HashMap::new(), simwins: HashSet::new(), sel: Sel::None, actions: vec![],
                dialogs: vec![], clip: None, insp_tab: InspTab::Properties, info_compile: false, insp_sub: 0, insp_group: 0, tree_dev: None, rt_tick: Instant::now(),
            },
            eds: vec![], active: None, view: View::Portal, portal: ui::portal::PortalState::default(), tree: ui::tree::TreeState::new(),
            tc: "tasks".into(), tc_state: ui::taskcards::TcState::default(), quit_ok: false,
        };
        if example { app.core.act(Action::OpenExample); }
        app
    }

    pub fn active_ed(&self) -> Option<&Ed> { self.active.and_then(|i| self.eds.get(i)) }

    fn set_project(&mut self, p: Option<Project>, file: Option<PathBuf>) {
        for (_, s) in self.core.sims.drain() { drop(s); }
        self.core.online.clear();
        self.core.rts.clear();
        self.core.simwins.clear();
        self.core.compiles.clear();
        self.eds.clear();
        self.active = None;
        self.core.sel = Sel::None;
        self.core.hist.reset(p.as_ref());
        self.tree = ui::tree::TreeState::new();
        if let Some(p) = &p {
            for d in &p.devices {
                self.tree.expanded.insert(format!("dev:{}", d.id));
                if d.dtype() == DevType::Plc { self.tree.expanded.insert(format!("blocks:{}", d.id)); }
            }
        }
        self.core.proj = p;
        self.core.file = file;
    }

    pub fn open_editor(&mut self, kind: EdKind, dev: &str, obj: &str) -> usize {
        if let Some(i) = self.eds.iter().position(|e| e.kind == kind && e.dev == dev && e.obj == obj) { self.activate(i); return i; }
        self.eds.push(Ed::new(kind, dev, obj));
        let i = self.eds.len() - 1;
        self.activate(i);
        self.tc = ui::taskcards::cards_for(kind)[0].to_string();
        // inspector shows the object
        self.core.sel = match kind {
            EdKind::Lad | EdKind::Scl | EdKind::Db => Sel::Block(dev.into(), obj.into()),
            EdKind::Screen => Sel::Screen(dev.into(), obj.into()),
            EdKind::DevCfg => Sel::Device(dev.into()),
            _ => self.core.sel.clone(),
        };
        i
    }
    fn activate(&mut self, i: usize) {
        self.active = Some(i);
        let cards = ui::taskcards::cards_for(self.eds[i].kind);
        if !cards.contains(&self.tc.as_str()) { self.tc = cards[0].to_string(); }
    }

    /// Editors whose object no longer exists are closed (after undo, delete...).
    fn prune_editors(&mut self) {
        let Some(p) = &self.core.proj else { self.eds.clear(); self.active = None; return };
        let exists = |e: &Ed| -> bool {
            let Some(d) = p.dev(&e.dev) else { return false };
            match e.kind {
                EdKind::Lad | EdKind::Scl | EdKind::Db => d.plc().and_then(|x| x.block(&e.obj)).is_some(),
                EdKind::Tags => e.obj == "*" || d.plc().map(|x| x.tag_tables.iter().any(|t| t.id == e.obj)).unwrap_or(false),
                EdKind::Watch => d.plc().map(|x| x.watch_tables.iter().any(|t| t.id == e.obj)).unwrap_or(false),
                EdKind::Screen => d.hmi().map(|x| x.screens.iter().any(|s| s.id == e.obj)).unwrap_or(false),
                EdKind::HmiTags => e.obj == "*" || d.hmi().map(|x| x.tag_tables.iter().any(|t| t.id == e.obj)).unwrap_or(false),
                _ => true,
            }
        };
        let act_id = self.active.and_then(|i| self.eds.get(i)).map(|e| e.id);
        self.eds.retain(exists);
        self.active = act_id.and_then(|id| self.eds.iter().position(|e| e.id == id)).or(if self.eds.is_empty() { None } else { Some(self.eds.len() - 1) });
    }

    pub fn cur_dev(&self) -> Option<String> {
        let p = self.core.proj.as_ref()?;
        if let Some(e) = self.active_ed() { if p.dev(&e.dev).is_some() { return Some(e.dev.clone()); } }
        if let Some(d) = &self.core.tree_dev { if p.dev(d).is_some() { return Some(d.clone()); } }
        p.devices.first().map(|d| d.id.clone())
    }
    pub fn cur_plc(&self) -> Option<String> {
        let p = self.core.proj.as_ref()?;
        let d = self.cur_dev().and_then(|id| p.dev(&id).cloned());
        match d {
            Some(d) if d.dtype() == DevType::Plc => Some(d.id),
            Some(d) => d.hmi().and_then(|h| h.connections.first()).map(|c| c.plc_id.clone()).or_else(|| p.plcs().next().map(|x| x.id.clone())),
            None => p.plcs().next().map(|x| x.id.clone()),
        }
    }

    /* ---------------- actions ---------------- */

    fn process(&mut self, ctx: &Context) {
        let actions: Vec<Action> = std::mem::take(&mut self.core.actions);
        for a in actions { self.do_action(ctx, a); }
    }

    fn do_action(&mut self, ctx: &Context, a: Action) {
        use Action::*;
        match a {
            OpenEditor { kind, dev, obj, net, line } => {
                self.view = View::Project;
                let i = self.open_editor(kind, &dev, &obj);
                if net.is_some() { self.eds[i].scroll_to = net.clone(); if let Some(n) = net { self.eds[i].sel = LadSel::Net(n); } }
                if line.is_some() { self.eds[i].scl_line = line; }
            }
            OpenBlock { dev, blk, net, line } => {
                let kind = self.core.proj.as_ref().and_then(|p| p.dev(&dev)).and_then(|d| d.plc()).and_then(|p| p.block(&blk)).map(|b| if b.is_db() { EdKind::Db } else if b.lang == "SCL" { EdKind::Scl } else { EdKind::Lad });
                if let Some(kind) = kind { self.do_action(ctx, OpenEditor { kind, dev, obj: blk, net, line }); }
            }
            CloseEditor(i) => {
                if i < self.eds.len() {
                    self.eds.remove(i);
                    self.active = if self.eds.is_empty() { None } else { Some(match self.active { Some(a) if a > i => a - 1, Some(a) if a == i => i.min(self.eds.len() - 1), Some(a) => a, None => 0 }) };
                }
            }
            CloseAll => { self.eds.clear(); self.active = None; }
            Activate(i) => { if i < self.eds.len() { self.activate(i); self.view = View::Project; } }
            Compile(d) => { if let Some(d) = d.or_else(|| self.cur_dev()) { self.compile(&d, false); } else { self.core.alert("Select a device to compile."); } }
            SimStart(d) => {
                let Some(d) = d.or_else(|| self.cur_dev()) else { self.core.alert("Select a device (e.g. PLC_1) in the project tree."); return };
                let ty = self.core.proj.as_ref().and_then(|p| p.dev(&d)).map(|x| x.dtype());
                match ty {
                    Some(DevType::Hmi) => self.start_runtime(&d),
                    Some(DevType::Plc) => {
                        if self.core.sims.contains_key(&d) { self.core.simwins.insert(d.clone()); self.core.dialogs.push(ui::dialogs::Dialog::download(&d)); }
                        else { self.core.dialogs.push(ui::dialogs::Dialog::confirm("Start simulation", "Starting the simulation will disable all other online interfaces.\n\nDo you want to start the PLC simulation (PLCSIM)?", "OK", ui::dialogs::ConfirmAct::StartSim(d))); }
                    }
                    None => {}
                }
            }
            SimStop(d) => {
                let ids: Vec<String> = match d { Some(d) => vec![d], None => self.core.sims.keys().cloned().collect() };
                for id in ids { self.core.sims.remove(&id); self.core.online.remove(&id); self.core.simwins.remove(&id); }
                self.core.status("PLC simulation stopped.", MsgType::Info);
            }
            GoOnline(d) => {
                let Some(d) = d.or_else(|| self.cur_plc()) else { self.core.alert("Select a PLC in the project tree first."); return };
                let name = self.core.proj.as_ref().and_then(|p| p.dev(&d)).map(|x| (x.name.clone(), x.ip.clone()));
                if !self.core.sims.contains_key(&d) {
                    let n = name.map(|x| x.0).unwrap_or_default();
                    self.core.dialogs.push(ui::dialogs::Dialog::alert_kind("Go online", format!("No accessible device found for {n}.\n\nStart the PLC simulation first (Online > Simulation > Start, or the \"Start simulation\" toolbar button)."), MsgType::Warn));
                    return;
                }
                self.core.online.insert(d.clone());
                if let Some((n, ip)) = name { self.core.status(format!("Connected to {n}, address IP={ip}."), MsgType::Ok); }
            }
            GoOffline(d) => {
                match d { Some(d) => { self.core.online.remove(&d); } None => self.core.online.clear() }
                self.core.status("Connection terminated.", MsgType::Info);
            }
            Download(d) => {
                let Some(d) = d.or_else(|| self.cur_plc()) else { self.core.alert("Select a PLC in the project tree to download."); return };
                self.core.dialogs.push(ui::dialogs::Dialog::download(&d));
            }
            OpenSimWin(d) => { self.core.simwins.insert(d); }
            NewProject { name, path, author, comment } => {
                let p = Project::new(&name, &path, &author, &comment);
                self.set_project(Some(p), None);
                self.core.hist.dirty = true;
                self.view = View::Project;
                self.core.status("Project created.", MsgType::Ok);
            }
            OpenFile(f) => match model::load_project(&f) {
                Ok(p) => {
                    let name = p.name.clone();
                    self.set_project(Some(p), Some(f.clone()));
                    model::recent_add(&name, &f);
                    self.view = View::Project;
                    self.core.status(format!("Project {name} opened."), MsgType::Ok);
                }
                Err(e) => self.core.alert(format!("Could not open file: {e}")),
            },
            BrowseOpen => {
                if let Some(f) = rfd::FileDialog::new().add_filter("FakeTIA project", &["ftia", "json"]).pick_file() { self.core.act(OpenFile(f)); }
            }
            OpenExample => {
                let p = hmi::example_project();
                self.set_project(Some(p), None);
                self.core.hist.dirty = true;
                self.view = View::Project;
                let plc = self.core.proj().plcs().next().map(|d| (d.id.clone(), d.plc().unwrap().blocks[0].id.clone()));
                if let Some((d, b)) = plc { self.do_action(ctx, OpenBlock { dev: d, blk: b, net: None, line: None }); }
                self.core.status("Project Example_Motor opened.", MsgType::Ok);
            }
            CloseProject => {
                if self.core.hist.dirty && self.core.proj.is_some() {
                    self.core.dialogs.push(ui::dialogs::Dialog::confirm("Close project", "The project has unsaved changes. Close anyway?", "Close", ui::dialogs::ConfirmAct::CloseProject));
                } else { self.set_project(None, None); self.view = View::Portal; }
            }
            Save => self.save(false),
            SaveAs => self.save(true),
            Export => {
                if let Some(p) = &self.core.proj {
                    if let Some(f) = rfd::FileDialog::new().set_file_name(format!("{}.ftia", model::safe_file_name(&p.name))).add_filter("FakeTIA project", &["ftia"]).save_file() {
                        match model::save_project(p, &f) { Ok(_) => self.core.status(format!("Project exported to {}.", f.display()), MsgType::Ok), Err(e) => self.core.alert(format!("Export failed: {e}")) }
                    }
                }
            }
            Undo => { if let Some(p) = self.core.hist.undo() { self.core.proj = Some(p); self.prune_editors(); self.core.status("Undo.", MsgType::Info); } }
            Redo => { if let Some(p) = self.core.hist.redo() { self.core.proj = Some(p); self.prune_editors(); self.core.status("Redo.", MsgType::Info); } }
            ShowPortal => self.view = View::Portal,
            ShowProject => { if self.core.proj.is_some() { self.view = View::Project; } }
            Goto(g) => {
                let Some(d) = self.core.last_compiled.clone() else { return };
                match g.kind {
                    GoKind::Block => self.do_action(ctx, OpenBlock { dev: d, blk: g.id, net: g.net, line: g.line }),
                    GoKind::Tags => self.do_action(ctx, OpenEditor { kind: EdKind::Tags, dev: d, obj: g.id, net: None, line: None }),
                    GoKind::Screen => self.do_action(ctx, OpenEditor { kind: EdKind::Screen, dev: d, obj: g.id, net: None, line: None }),
                    GoKind::HmiTags => self.do_action(ctx, OpenEditor { kind: EdKind::HmiTags, dev: d, obj: "*".into(), net: None, line: None }),
                }
            }
            AddDevice(k) => { if self.core.proj.is_some() { self.core.dialogs.push(ui::dialogs::Dialog::add_device(k)); } }
            AddBlock(d) => self.core.dialogs.push(ui::dialogs::Dialog::add_block(&d)),
            DeleteDevice(id) => {
                if let Some(p) = &mut self.core.proj {
                    p.devices.retain(|d| d.id != id);
                    for d in p.devices.iter_mut() { if let Some(h) = d.hmi_mut() { h.connections.retain(|c| c.plc_id != id); } }
                }
                self.core.sims.remove(&id); self.core.online.remove(&id); self.core.rts.remove(&id);
                self.core.sel = Sel::None;
                self.core.mark("Delete device");
            }
            DeleteBlock(d, b) => {
                if let Some(p) = self.core.proj.as_mut().and_then(|p| p.dev_mut(&d)).and_then(|x| x.plc_mut()) {
                    if p.block(&b).map(|x| x.ty == "OB" && x.number == 1.0).unwrap_or(false) && p.blocks.iter().filter(|x| x.ty == "OB").count() == 1 {
                        self.core.alert("Main [OB1] is the only program cycle OB and cannot be deleted in this simulator.");
                        return;
                    }
                    p.blocks.retain(|x| x.id != b);
                }
                self.core.sel = Sel::None;
                self.core.mark("Delete block");
            }
            EdCmd(c) => {
                if let Some(i) = self.active {
                    let App { core, eds, .. } = self;
                    match eds[i].kind {
                        EdKind::Lad => ui::ed_lad::cmd(&mut eds[i], core, &c),
                        EdKind::Screen => ui::ed_screen::cmd(&mut eds[i], core, &c),
                        _ => {}
                    }
                }
            }
            InsertInstr(k) => {
                if let Some(i) = self.active {
                    let App { core, eds, .. } = self;
                    match eds[i].kind {
                        EdKind::Lad => ui::ed_lad::insert(&mut eds[i], core, &k, None, None),
                        EdKind::Scl => ui::ed_scl::insert_instr(&mut eds[i], core, &k),
                        _ => {}
                    }
                }
            }
            AddHmiItem(ty, shape) => {
                if let Some(i) = self.active {
                    let App { core, eds, .. } = self;
                    if eds[i].kind == EdKind::Screen { ui::ed_screen::add_item(&mut eds[i], core, &ty, shape.as_deref(), None); }
                }
            }
            Help => self.core.dialogs.push(ui::dialogs::Dialog::alert("Quick start guide", ui::portal::FIRST_STEPS.join("\n\n"))),
            About => self.core.dialogs.push(ui::dialogs::Dialog::alert("About FakeTIA", "FakeTIA - Training Integrated Automation Portal\nNative Rust edition\n\nA practice simulator inspired by PLC engineering software. It is not affiliated with or endorsed by any PLC vendor and does not run real PLC hardware.")),
            Quit => { self.quit_ok = true; ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
        }
    }

    pub fn compile(&mut self, dev: &str, quiet: bool) -> Option<CompileResult> {
        let p = self.core.proj.as_ref()?;
        let d = p.dev(dev)?;
        let r = match d.dtype() { DevType::Plc => plc::compile(d), DevType::Hmi => hmi::compile(p, d) };
        let what = if d.dtype() == DevType::Hmi { "HMI compiling" } else { "Compiling" };
        if !quiet {
            let ty = if !r.ok { MsgType::Err } else if r.warnings > 0 { MsgType::Warn } else { MsgType::Ok };
            self.core.status(format!("{what} finished (errors: {}; warnings: {})", r.errors, r.warnings), ty);
        }
        self.core.compiles.insert(dev.to_string(), r.clone());
        self.core.last_compiled = Some(dev.to_string());
        self.core.insp_tab = InspTab::Info;
        self.core.info_compile = true;
        Some(r)
    }

    fn start_runtime(&mut self, hmi_id: &str) {
        let Some(r) = self.compile(hmi_id, false) else { return };
        if !r.ok {
            self.core.dialogs.push(ui::dialogs::Dialog::alert_kind("Start runtime", "The HMI could not be started because the compilation contains errors. See Inspector > Info > Compile.", MsgType::Err));
            return;
        }
        let p = self.core.proj();
        let d = p.dev(hmi_id).unwrap();
        let mut rt = hmi::Runtime::new(d);
        let missing: Vec<String> = d.hmi().unwrap().connections.iter().filter_map(|c| p.dev(&c.plc_id)).filter(|x| !self.core.sims.contains_key(&x.id)).map(|x| x.name.clone()).collect();
        if !missing.is_empty() { rt.flash(format!("PLC {} is not simulated - values show #####. Start the PLC simulation.", missing.join(", "))); }
        let name = d.name.clone();
        self.core.rts.insert(hmi_id.to_string(), rt);
        self.core.status(format!("HMI runtime simulation of {name} started."), MsgType::Ok);
    }

    pub fn save(&mut self, as_new: bool) {
        let Some(p) = &self.core.proj else { return };
        let file = if as_new || self.core.file.is_none() {
            if as_new {
                match rfd::FileDialog::new().set_file_name(format!("{}.ftia", model::safe_file_name(&p.name))).add_filter("FakeTIA project", &["ftia"]).save_file() { Some(f) => f, None => return }
            } else { model::project_file(p) }
        } else { self.core.file.clone().unwrap() };
        match model::save_project(p, &file) {
            Ok(_) => {
                let name = p.name.clone();
                model::recent_add(&name, &file);
                self.core.file = Some(file.clone());
                self.core.hist.dirty = false;
                self.core.status(format!("Project {name} saved to {}.", file.display()), MsgType::Ok);
            }
            Err(e) => self.core.alert(format!("Saving failed: {e}")),
        }
    }

    /* ---------------- frame ---------------- */

    fn keys(&mut self, ctx: &Context) {
        if self.core.proj.is_none() || !self.core.dialogs.is_empty() { return; }
        let typing = ctx.memory(|m| m.focused().is_some());
        let (ctrl, shift) = ctx.input(|i| (i.modifiers.command, i.modifiers.shift));
        let pressed = |k: egui::Key| ctx.input(|i| i.key_pressed(k));
        use egui::Key;
        if ctrl && pressed(Key::S) { self.core.act(Action::Save); }
        if ctrl && pressed(Key::B) { self.core.act(Action::Compile(None)); }
        if ctrl && pressed(Key::L) { self.core.act(Action::Download(None)); }
        if ctrl && pressed(Key::K) { self.core.act(Action::GoOnline(None)); }
        if ctrl && pressed(Key::M) { self.core.act(Action::GoOffline(None)); }
        if !typing {
            if ctrl && !shift && pressed(Key::Z) { self.core.act(Action::Undo); }
            if ctrl && (pressed(Key::Y) || (shift && pressed(Key::Z))) { self.core.act(Action::Redo); }
        }
    }

    fn run_sims(&mut self, ctx: &Context) {
        let mut any = false;
        for s in self.core.sims.values_mut() { s.pump(); any = true; }
        if !self.core.rts.is_empty() && self.core.rt_tick.elapsed().as_millis() >= 100 {
            self.core.rt_tick = Instant::now();
            if let Some(p) = &self.core.proj {
                for rt in self.core.rts.values_mut() { rt.update(p, &self.core.sims); }
            }
        }
        self.core.rts.retain(|_, r| !r.stop);
        if any || !self.core.rts.is_empty() { ctx.request_repaint_after(std::time::Duration::from_millis(16)); }
    }

    fn finish_frame(&mut self, ctx: &Context) {
        if let Some(label) = self.core.pending.clone() {
            let typing = ctx.memory(|m| m.focused().is_some());
            if !typing || label.starts_with('!') {
                self.core.pending = None;
                if let Some(p) = self.core.proj.as_mut() { self.core.hist.commit(p); }
            }
        }
        // title
        let title = match &self.core.proj {
            Some(p) => format!("FakeTIA - {}{}", p.name, if self.core.hist.dirty { " *" } else { "" }),
            None => "FakeTIA - Training Integrated Automation Portal".to_string(),
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
        // close request with unsaved changes
        if ctx.input(|i| i.viewport().close_requested()) && !self.quit_ok && self.core.hist.dirty && self.core.proj.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.core.dialogs.push(ui::dialogs::Dialog::confirm("Exit", "The project has unsaved changes. Exit anyway?", "Exit", ui::dialogs::ConfirmAct::Quit));
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.run_sims(&ctx);
        self.keys(&ctx);
        if self.view == View::Portal || self.core.proj.is_none() {
            if self.core.proj.is_none() { self.view = View::Portal; }
            ui::portal::show(self, ui);
        } else {
            ui::shell::show(self, ui);
        }
        ui::plcsim::windows(self, &ctx);
        ui::hmi_rt::windows(self, &ctx);
        ui::dialogs::show(self, &ctx);
        self.process(&ctx);
        self.prune_editors();
        self.finish_frame(&ctx);
    }
}

pub const ORANGE: Color32 = Color32::from_rgb(0xf3, 0x9a, 0x1e);
