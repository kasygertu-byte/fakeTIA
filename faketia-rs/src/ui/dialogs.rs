//! Modal dialogs: alerts, confirmations, Add new device, Add new block, Call options,
//! Extended download and Define tag.

use std::time::Instant;

use egui::{Align2, Color32, Context, FontId, Id, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};

use crate::app::{Action, App, EdKind, LadSel, Sel};
use crate::model::{self, catalog_hmi, catalog_plc, uid, unique_name, DevType, Elem, Node, Tag, Var};
use crate::plc::{CompileResult, Mode, MsgType};
use crate::types;
use crate::ui::theme;

#[derive(Clone, Debug)]
pub enum ConfirmAct { StartSim(String), CloseProject, Quit, DeleteDevice(String), DeleteBlock(String, String), Mres(String) }

/// What to do with the instance chosen in Call options.
#[derive(Clone, Debug)]
pub enum CallThen {
    /// Insert `elem` into the LAD editor `ed` at series `sid`, index `idx` of network `nid`.
    Insert { ed: Id, nid: String, sid: String, idx: usize, elem: Elem },
    /// Replace element `eid` (empty box) by `elem`.
    Replace { ed: Id, nid: String, eid: String, elem: Elem },
    /// Insert an SCL template (with %I replaced by the instance) into SCL editor `ed`.
    SclText { ed: Id, tpl: String },
}

#[derive(Clone, Debug)]
pub struct CallOpts {
    pub dev: String,
    pub blk: String,
    /// IEC system type (IEC_TIMER, IEC_COUNTER, R_TRIG...) or None for an FB call
    pub sys: Option<String>,
    pub fb: Option<String>,
    pub k: String,
    pub single: String,
    pub number: String,
    pub multi: String,
    pub use_multi: bool,
    pub then: CallThen,
}

#[derive(Clone, Debug)]
pub struct AddDev { pub kind: DevType, pub model: String, pub name: String }
#[derive(Clone, Debug)]
pub struct AddBlk { pub dev: String, pub ty: String, pub name: String, pub lang: String, pub number: String, pub auto: bool, pub ob_kind: String, pub cycle: String, pub db_type: String }
#[derive(Clone, Debug)]
pub struct Dl { pub dev: String, pub step: u8, pub t: Instant, pub found: bool, pub comp: Option<CompileResult>, pub start_all: bool, pub progress: f32 }
#[derive(Clone, Debug)]
pub struct DefTag { pub dev: String, pub name: String, pub ty: String, pub addr: String, pub table: String, pub ed: Id, pub nid: String, pub eid: String, pub key: String }

#[derive(Clone, Debug)]
pub enum Dialog {
    Alert { title: String, text: String, kind: MsgType },
    Confirm { title: String, text: String, ok: String, act: ConfirmAct },
    AddDevice(AddDev),
    AddBlock(AddBlk),
    CallOpts(Box<CallOpts>),
    Download(Box<Dl>),
    DefineTag(Box<DefTag>),
}

impl Dialog {
    pub fn alert(title: &str, text: impl Into<String>) -> Dialog { Dialog::Alert { title: title.into(), text: text.into(), kind: MsgType::Info } }
    pub fn alert_kind(title: &str, text: impl Into<String>, kind: MsgType) -> Dialog { Dialog::Alert { title: title.into(), text: text.into(), kind } }
    pub fn confirm(title: &str, text: &str, ok: &str, act: ConfirmAct) -> Dialog { Dialog::Confirm { title: title.into(), text: text.into(), ok: ok.into(), act } }
    pub fn add_device(kind: DevType) -> Dialog {
        let model = if kind == DevType::Plc { "CPU 1214C DC/DC/DC" } else { "KTP700 Basic" };
        Dialog::AddDevice(AddDev { kind, model: model.into(), name: String::new() })
    }
    pub fn add_block(dev: &str) -> Dialog {
        Dialog::AddBlock(AddBlk { dev: dev.into(), ty: "FB".into(), name: String::new(), lang: "LAD".into(), number: String::new(), auto: true, ob_kind: "ProgramCycle".into(), cycle: "100".into(), db_type: "global".into() })
    }
    pub fn download(dev: &str) -> Dialog { Dialog::Download(Box::new(Dl { dev: dev.into(), step: 0, t: Instant::now(), found: false, comp: None, start_all: true, progress: 0.0 })) }
}

/// Dialog frame: title bar + body + button row. Returns which button was pressed (index) if any.
fn frame(ctx: &Context, id: &str, title: &str, width: f32, buttons: &[(&str, bool)], body: impl FnOnce(&mut egui::Ui)) -> Option<usize> {
    let mut pressed = None;
    let resp = egui::Modal::new(Id::unique(("dlg", id))).frame(egui::Frame::new().fill(theme::dlg_bg()).stroke(Stroke::new(1.0, Color32::from_rgb(0x5d, 0x6f, 0x80))).corner_radius(2)).show(ctx, |ui| {
        ui.set_width(width);
        let (r, _) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::hover());
        ui.painter().rect_filled(r, 0, Color32::from_rgb(0x2a, 0x42, 0x53));
        ui.painter().text(r.left_center() + Vec2::new(10.0, 0.0), Align2::LEFT_CENTER, title, FontId::proportional(14.0), Color32::WHITE);
        egui::Frame::new().inner_margin(12).show(ui, |ui| { ui.set_width(width - 24.0); body(ui); });
        ui.separator();
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(8.0);
                for (i, (label, primary)) in buttons.iter().enumerate().rev() {
                    let b = egui::Button::new(if *primary { RichText::new(*label).color(Color32::WHITE) } else { RichText::new(*label) })
                        .fill(if *primary { theme::teal2() } else { theme::button() }).min_size(Vec2::new(80.0, 26.0));
                    if ui.add(b).clicked() { pressed = Some(i); }
                }
            });
        });
        ui.add_space(6.0);
    });
    if resp.should_close() && pressed.is_none() { pressed = Some(usize::MAX); }
    pressed
}

/// Fixed-height vertical separator (a plain separator would grow to the modal's unbounded height).
fn vsep(ui: &mut egui::Ui, h: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(12.0, h), Sense::hover());
    ui.painter().vline(r.center().x, r.y_range(), Stroke::new(1.0, theme::line()));
}

pub fn show(app: &mut App, ctx: &Context) {
    let Some(top) = app.core.dialogs.last().cloned() else { return };
    let idx = app.core.dialogs.len() - 1;
    let mut close = false;
    match top {
        Dialog::Alert { title, text, kind } => {
            let r = frame(ctx, &format!("a{idx}"), &title, 440.0, &[("OK", true)], |ui| {
                ui.horizontal(|ui| {
                    let (rr, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                    super::icons::paint(ui.painter(), rr, theme::msg_icon(kind));
                    ui.add_space(8.0);
                    ui.add(egui::Label::new(text.as_str()).wrap());
                });
            });
            if r.is_some() || ctx.input(|i| i.key_pressed(egui::Key::Enter)) { close = true; }
        }
        Dialog::Confirm { title, text, ok, act } => {
            let r = frame(ctx, &format!("c{idx}"), &title, 460.0, &[(ok.as_str(), true), ("Cancel", false)], |ui| {
                ui.horizontal(|ui| {
                    let (rr, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                    super::icons::paint(ui.painter(), rr, "info");
                    ui.add_space(8.0);
                    ui.add(egui::Label::new(text.as_str()).wrap());
                });
            });
            if let Some(b) = r {
                close = true;
                if b == 0 { app.core.dialogs.pop(); confirm_act(app, act); return; }
            }
        }
        Dialog::AddDevice(mut d) => {
            let r = frame(ctx, "adddev", "Add new device", 900.0, &[("OK", true), ("Cancel", false)], |ui| add_device_ui(ui, &mut d));
            app.core.dialogs[idx] = Dialog::AddDevice(d.clone());
            match r {
                Some(0) => { app.core.dialogs.pop(); create_device(app, &d); return; }
                Some(_) => close = true,
                None => {}
            }
        }
        Dialog::AddBlock(mut b) => {
            let plc = app.core.proj.as_ref().and_then(|p| p.dev(&b.dev)).and_then(|d| d.plc()).cloned();
            let Some(plc) = plc else { app.core.dialogs.pop(); return };
            let r = frame(ctx, "addblk", "Add new block", 720.0, &[("OK", true), ("Cancel", false)], |ui| add_block_ui(ui, &mut b, &plc));
            app.core.dialogs[idx] = Dialog::AddBlock(b.clone());
            match r {
                Some(0) => { if create_block(app, &b) { close = true; } }
                Some(_) => close = true,
                None => {}
            }
        }
        Dialog::CallOpts(mut c) => {
            let blk_is_fb = app.core.proj.as_ref().and_then(|p| p.dev(&c.dev)).and_then(|d| d.plc()).and_then(|p| p.block(&c.blk)).map(|b| b.ty == "FB").unwrap_or(false);
            let r = frame(ctx, "callopts", "Call options", 640.0, &[("OK", true), ("Cancel", false)], |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(160.0);
                        if ui.selectable_label(!c.use_multi, RichText::new("  Single instance").size(14.0)).clicked() { c.use_multi = false; }
                        ui.add_space(14.0);
                        if ui.add_enabled(blk_is_fb, egui::Button::selectable(c.use_multi, RichText::new("  Multi instance").size(14.0))).clicked() { c.use_multi = true; }
                    });
                    vsep(ui, 150.0);
                    ui.vertical(|ui| {
                        theme::form_row(ui, "Name (single instance):", |ui| ui.add_enabled(!c.use_multi, egui::TextEdit::singleline(&mut c.single).desired_width(220.0)));
                        theme::form_row(ui, "Number:", |ui| ui.add_enabled(!c.use_multi, egui::TextEdit::singleline(&mut c.number).desired_width(80.0)));
                        theme::form_row(ui, "Name (multi instance):", |ui| ui.add_enabled(c.use_multi, egui::TextEdit::singleline(&mut c.multi).desired_width(220.0)));
                        ui.add_space(6.0);
                        theme::hint(ui, "Single instance: the called function block saves its data in its own instance data block.\nMulti instance: the data is saved in the instance of the calling function block (Static section). Only available inside an FB.");
                    });
                });
            });
            app.core.dialogs[idx] = Dialog::CallOpts(c.clone());
            match r {
                Some(0) => { if call_opts_ok(app, &c) { close = true; } }
                Some(_) => close = true,
                None => {}
            }
        }
        Dialog::Download(mut d) => {
            let done = download_ui(app, ctx, &mut d);
            if let Some(Dialog::Download(x)) = app.core.dialogs.get_mut(idx) { *x = d; }
            if done { close = true; }
        }
        Dialog::DefineTag(mut d) => {
            let tables: Vec<(String, String)> = app.core.proj.as_ref().and_then(|p| p.dev(&d.dev)).and_then(|x| x.plc()).map(|p| p.tag_tables.iter().map(|t| (t.id.clone(), t.name.clone())).collect()).unwrap_or_default();
            let r = frame(ctx, "deftag", "Define tag", 520.0, &[("Define", true), ("Cancel", false)], |ui| {
                theme::form_row(ui, "Name:", |ui| ui.text_edit_singleline(&mut d.name));
                theme::form_row(ui, "Section:", |ui| ui.label("Global Memory"));
                theme::form_row(ui, "Address:", |ui| ui.text_edit_singleline(&mut d.addr));
                theme::form_row(ui, "Data type:", |ui| { egui::ComboBox::from_id_salt("dt_deftag").selected_text(d.ty.clone()).show_ui(ui, |ui| { for t in ["Bool", "Byte", "Word", "DWord", "SInt", "Int", "DInt", "USInt", "UInt", "UDInt", "Real", "Time", "Char"] { ui.selectable_value(&mut d.ty, t.to_string(), t); } }); });
                theme::form_row(ui, "PLC tag table:", |ui| { egui::ComboBox::from_id_salt("tt_deftag").selected_text(tables.iter().find(|t| t.0 == d.table).map(|t| t.1.clone()).unwrap_or_default()).show_ui(ui, |ui| { for (id, n) in &tables { ui.selectable_value(&mut d.table, id.clone(), n); } }); });
            });
            app.core.dialogs[idx] = Dialog::DefineTag(d.clone());
            match r {
                Some(0) => { if define_tag(app, &d) { close = true; } }
                Some(_) => close = true,
                None => {}
            }
        }
    }
    if close && app.core.dialogs.len() > idx { app.core.dialogs.remove(idx); }
}

fn confirm_act(app: &mut App, act: ConfirmAct) {
    match act {
        ConfirmAct::StartSim(d) => {
            let Some(dev) = app.core.proj.as_ref().and_then(|p| p.dev(&d)).cloned() else { return };
            app.core.sims.insert(d.clone(), crate::plc::Sim::new(&dev));
            app.core.simwins.insert(d.clone());
            app.core.status(format!("PLC simulation for {} started.", dev.name), MsgType::Ok);
            app.core.dialogs.push(Dialog::download(&d));
        }
        ConfirmAct::CloseProject => { app.core.hist.dirty = false; app.core.act(Action::CloseProject); }
        ConfirmAct::Quit => { app.core.act(Action::Quit); }
        ConfirmAct::DeleteDevice(id) => app.core.act(Action::DeleteDevice(id)),
        ConfirmAct::DeleteBlock(d, b) => app.core.act(Action::DeleteBlock(d, b)),
        ConfirmAct::Mres(d) => { if let Some(s) = app.core.sims.get_mut(&d) { s.mres(); } }
    }
}

/* ---------------- Add new device ---------------- */

fn add_device_ui(ui: &mut egui::Ui, d: &mut AddDev) {
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(150.0);
            for (k, label, icon) in [(DevType::Plc, "Controllers", "plc"), (DevType::Hmi, "HMI", "hmi")] {
                let (r, resp) = ui.allocate_exact_size(Vec2::new(150.0, 70.0), Sense::click());
                let on = d.kind == k;
                ui.painter().rect(r, 2, if on { theme::sel() } else if resp.hovered() { theme::hover() } else { theme::content() }, Stroke::new(1.0, if on { theme::teal() } else { theme::line() }), StrokeKind::Inside);
                super::icons::paint(ui.painter(), Rect::from_center_size(r.center() - Vec2::new(0.0, 10.0), Vec2::splat(28.0)), icon);
                ui.painter().text(r.center() + Vec2::new(0.0, 20.0), Align2::CENTER_CENTER, label, FontId::proportional(13.0), theme::teal());
                if resp.clicked() && !on { d.kind = k; d.model = if k == DevType::Plc { "CPU 1214C DC/DC/DC".into() } else { "KTP700 Basic".into() }; }
                ui.add_space(6.0);
            }
        });
        vsep(ui, 400.0);
        ui.vertical(|ui| {
            ui.set_width(330.0);
            egui::ScrollArea::vertical().id_salt("cat").max_height(380.0).show(ui, |ui| {
                let groups = if d.kind == DevType::Plc { catalog_plc() } else { catalog_hmi() };
                let mut last = "";
                for g in &groups {
                    if g.group != last { ui.label(RichText::new(format!("\u{25E2} {}", g.group)).strong().color(theme::teal())); last = g.group; }
                    ui.indent(("g", g.group, g.sub), |ui| {
                        ui.label(RichText::new(format!("\u{25E2} {}", g.sub)).color(theme::text()));
                        ui.indent(("gi", g.sub), |ui| {
                            for it in &g.items {
                                let sel = d.model == it.model;
                                let resp = ui.horizontal(|ui| {
                                    let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                    super::icons::paint(ui.painter(), r, if d.kind == DevType::Plc { "plc" } else { "hmi" });
                                    ui.selectable_label(sel, it.model)
                                }).inner;
                                if resp.clicked() { d.model = it.model.to_string(); }
                            }
                        });
                    });
                }
            });
        });
        vsep(ui, 400.0);
        ui.vertical(|ui| {
            let Some(it) = model::catalog_find(d.kind, &d.model) else { return };
            ui.label(RichText::new("Device:").color(theme::muted()));
            let (r, _) = ui.allocate_exact_size(Vec2::new(300.0, 130.0), Sense::hover());
            ui.painter().rect_filled(r, 2, theme::content());
            if d.kind == DevType::Plc { super::ed_dev::paint_plc(ui.painter(), Rect::from_center_size(r.center(), Vec2::new(170.0, 120.0)), it.model, None); }
            else { super::ed_dev::paint_hmi(ui.painter(), Rect::from_center_size(r.center(), Vec2::new(200.0, 120.0)), it.model, it.keys); }
            ui.add_space(6.0);
            theme::form_row(ui, "Article no.:", |ui| ui.label(it.order));
            theme::form_row(ui, "Version:", |ui| ui.label(it.fw));
            ui.label(RichText::new("Description:").color(theme::muted()));
            ui.add(egui::Label::new(it.desc).wrap());
            ui.add_space(8.0);
            theme::form_row(ui, "Device name:", |ui| ui.add(egui::TextEdit::singleline(&mut d.name).hint_text(if d.kind == DevType::Plc { "PLC_1" } else { "HMI_1" })));
        });
    });
}

fn create_device(app: &mut App, d: &AddDev) {
    let Some(cat) = model::catalog_find(d.kind, &d.model) else { return };
    let Some(p) = app.core.proj.as_mut() else { return };
    let name = d.name.trim();
    if !name.is_empty() && p.devices.iter().any(|x| x.name.eq_ignore_ascii_case(name)) { app.core.alert("A device with this name already exists."); return; }
    let nm = if name.is_empty() { None } else { Some(name) };
    let id = if d.kind == DevType::Plc { p.add_plc(&cat, nm) } else { p.add_hmi(&cat, nm) };
    if d.kind == DevType::Hmi {
        let first_plc = p.plcs().next().map(|x| x.id.clone());
        if let Some(plc) = first_plc { crate::hmi::ensure_connection(p, &id, &plc); }
    }
    let dev = p.dev(&id).unwrap().clone();
    app.tree.expanded.insert(format!("dev:{id}"));
    app.tree.expanded.insert(format!("{}:{id}", if d.kind == DevType::Plc { "blocks" } else { "screens" }));
    app.core.mark("Add device");
    app.core.status(format!("Device {} [{}] added.", dev.name, dev.model), MsgType::Ok);
    app.core.act(Action::OpenEditor { kind: EdKind::DevCfg, dev: id.clone(), obj: id, net: None, line: None });
}

/* ---------------- Add new block ---------------- */

fn add_block_ui(ui: &mut egui::Ui, b: &mut AddBlk, plc: &model::Plc) {
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(170.0);
            for (t, label, desc) in [("OB", "Organization block", "ob"), ("FB", "Function block", "fb"), ("FC", "Function", "fc"), ("DB", "Data block", "db")] {
                let (r, resp) = ui.allocate_exact_size(Vec2::new(170.0, 62.0), Sense::click());
                let on = b.ty == t;
                ui.painter().rect(r, 2, if on { theme::sel() } else if resp.hovered() { theme::hover() } else { theme::content() }, Stroke::new(1.0, if on { theme::teal() } else { theme::line() }), StrokeKind::Inside);
                super::icons::paint(ui.painter(), Rect::from_center_size(r.center() - Vec2::new(0.0, 10.0), Vec2::splat(26.0)), desc);
                ui.painter().text(r.center() + Vec2::new(0.0, 18.0), Align2::CENTER_CENTER, label, FontId::proportional(13.0), theme::teal());
                if resp.clicked() { b.ty = t.into(); }
                ui.add_space(4.0);
            }
        });
        vsep(ui, 300.0);
        ui.vertical(|ui| {
            let base = match b.ty.as_str() { "OB" => "Main", "DB" => "Data_block_1", _ => "Block_1" };
            let names: Vec<String> = plc.blocks.iter().map(|x| x.name.clone()).collect();
            theme::form_row(ui, "Name:", |ui| ui.add(egui::TextEdit::singleline(&mut b.name).hint_text(unique_name(&names, base)).desired_width(260.0)));
            if b.ty != "DB" {
                theme::form_row(ui, "Language:", |ui| { egui::ComboBox::from_id_salt("lang").selected_text(b.lang.clone()).show_ui(ui, |ui| { ui.selectable_value(&mut b.lang, "LAD".into(), "LAD"); ui.selectable_value(&mut b.lang, "SCL".into(), "SCL"); }); });
            }
            theme::form_row(ui, "Number:", |ui| {
                ui.add_enabled(!b.auto, egui::TextEdit::singleline(&mut b.number).hint_text(format!("{}", plc.next_number(&b.ty))).desired_width(80.0));
                ui.checkbox(&mut b.auto, "Automatic");
            });
            if b.ty == "OB" {
                theme::form_row(ui, "Event class:", |ui| {
                    let label = |k: &str| match k { "Startup" => "Startup", "CyclicInterrupt" => "Cyclic interrupt", _ => "Program cycle" };
                    egui::ComboBox::from_id_salt("obk").selected_text(label(&b.ob_kind)).show_ui(ui, |ui| { for k in ["ProgramCycle", "Startup", "CyclicInterrupt"] { ui.selectable_value(&mut b.ob_kind, k.into(), label(k)); } });
                });
                if b.ob_kind == "CyclicInterrupt" { theme::form_row(ui, "Cycle time (ms):", |ui| ui.add(egui::TextEdit::singleline(&mut b.cycle).desired_width(80.0))); }
            }
            if b.ty == "DB" {
                theme::form_row(ui, "Type:", |ui| {
                    let label = |k: &str| -> String { if k == "global" { "Global DB".into() } else if types::sys_kind(k).is_some() { k.into() } else { plc.block(k).map(|f| format!("{} (instance)", f.name)).unwrap_or_default() } };
                    egui::ComboBox::from_id_salt("dbt").width(260.0).selected_text(label(&b.db_type)).show_ui(ui, |ui| {
                        ui.selectable_value(&mut b.db_type, "global".into(), "Global DB");
                        for f in plc.blocks.iter().filter(|x| x.ty == "FB") { ui.selectable_value(&mut b.db_type, f.id.clone(), format!("{} (instance)", f.name)); }
                        for t in ["IEC_TIMER", "IEC_COUNTER", "R_TRIG", "F_TRIG"] { ui.selectable_value(&mut b.db_type, t.into(), t); }
                    });
                });
            }
            ui.add_space(10.0);
            theme::hint(ui, match b.ty.as_str() {
                "OB" => "Organization blocks form the interface between the operating system and the user program. Program cycle OBs run cyclically.",
                "FB" => "Function blocks are code blocks that store their values permanently in instance data blocks.",
                "FC" => "Functions are code blocks without memory.",
                _ => "Data blocks store data of the user program.",
            });
        });
    });
}

fn create_block(app: &mut App, b: &AddBlk) -> bool {
    let Some(plc) = app.core.proj.as_mut().and_then(|p| p.dev_mut(&b.dev)).and_then(|d| d.plc_mut()) else { return true };
    let names: Vec<String> = plc.blocks.iter().map(|x| x.name.clone()).collect();
    let base = match b.ty.as_str() { "OB" => "Main", "DB" => "Data_block_1", _ => "Block_1" };
    let name = if b.name.trim().is_empty() { unique_name(&names, base) } else { b.name.trim().to_string() };
    let valid = name.chars().next().map(|c| c.is_ascii_alphabetic() || c == '_').unwrap_or(false) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !valid { app.core.alert("Invalid block name. Use letters, digits and _ (no spaces)."); return false; }
    if plc.block_by_name(&name).is_some() { app.core.alert("A block with this name already exists."); return false; }
    let number = if b.auto { None } else { match b.number.trim().parse::<f64>() { Ok(n) if n >= 1.0 => Some(n), _ => { app.core.alert("Invalid block number."); return false; } } };
    if let Some(n) = number { if plc.blocks.iter().any(|x| x.ty == b.ty && x.number == n) { app.core.alert(format!("{}{n} already exists.", b.ty)); return false; } }
    let io = if b.ty == "DB" && b.db_type != "global" { Some(b.db_type.clone()) } else { None };
    let sys = io.as_ref().map(|x| types::sys_kind(x).is_some()).unwrap_or(false);
    let i = plc.new_block(&b.ty, Some(&name), &b.lang, &b.ob_kind, number, io, sys);
    if b.ty == "OB" && b.ob_kind == "CyclicInterrupt" { plc.blocks[i].cycle_time = b.cycle.trim().parse().unwrap_or(100.0); }
    let id = plc.blocks[i].id.clone();
    let label = plc.blocks[i].label();
    app.tree.expanded.insert(format!("blocks:{}", b.dev));
    app.core.mark("Add block");
    app.core.status(format!("Block {label} added."), MsgType::Ok);
    app.core.act(Action::OpenBlock { dev: b.dev.clone(), blk: id, net: None, line: None });
    true
}

/* ---------------- Call options ---------------- */

pub fn call_opts(dev: &model::Plc, dev_id: &str, blk: &str, k: &str, fb: Option<&model::Block>, then: CallThen) -> Dialog {
    let sys = if fb.is_some() { None } else { crate::lad::spec(k).inst.map(|s| s.to_string()) };
    let base = match (fb, sys.as_deref().and_then(types::sys_kind)) {
        (Some(f), _) => format!("{}_DB", f.name),
        (None, Some(types::SysKind::Counter)) => "IEC_Counter_0_DB".into(),
        (None, Some(types::SysKind::Trig)) => if k == "R_TRIG" { "R_TRIG_DB".into() } else { "F_TRIG_DB".into() },
        _ => "IEC_Timer_0_DB".into(),
    };
    let names: Vec<String> = dev.blocks.iter().map(|b| b.name.clone()).collect();
    let multi = format!("{}_Instance", fb.map(|f| f.name.clone()).unwrap_or_else(|| base.trim_end_matches("_DB").to_string()));
    Dialog::CallOpts(Box::new(CallOpts {
        dev: dev_id.into(), blk: blk.into(), sys, fb: fb.map(|f| f.id.clone()), k: k.into(),
        single: unique_name(&names, &base), number: format!("{}", dev.next_number("DB")), multi, use_multi: false, then,
    }))
}

fn call_opts_ok(app: &mut App, c: &CallOpts) -> bool {
    let Some(plc) = app.core.proj.as_mut().and_then(|p| p.dev_mut(&c.dev)).and_then(|d| d.plc_mut()) else { return true };
    let fb_name = c.fb.as_ref().and_then(|f| plc.block(f)).map(|b| b.name.clone());
    let op = if c.use_multi {
        let nm = c.multi.trim().to_string();
        let ok = nm.chars().next().map(|x| x.is_ascii_alphabetic() || x == '_').unwrap_or(false) && nm.chars().all(|x| x.is_ascii_alphanumeric() || x == '_');
        if !ok { app.core.alert("Invalid name."); return false; }
        let Some(blk) = plc.block_mut(&c.blk) else { return true };
        if model::SECTIONS.iter().any(|s| blk.iface.sec(s).iter().any(|v| v.name.eq_ignore_ascii_case(&nm))) { app.core.alert("This name already exists in the interface."); return false; }
        let ty = fb_name.clone().unwrap_or_else(|| match c.k.as_str() { "TON" => "TON_TIME", "TOF" => "TOF_TIME", "TP" => "TP_TIME", "TONR" => "TONR_TIME", "CTU" => "CTU_INT", "CTD" => "CTD_INT", "CTUD" => "CTUD_INT", "R_TRIG" => "R_TRIG", "F_TRIG" => "F_TRIG", _ => "IEC_TIMER" }.to_string());
        blk.iface.stat.push(Var::new(&nm, &ty));
        format!("#{nm}")
    } else {
        let nm = c.single.trim().to_string();
        if nm.is_empty() { return false; }
        let want_io = c.fb.clone().or_else(|| c.sys.clone());
        if let Some(ex) = plc.block_by_name(&nm) {
            if ex.is_db() && ex.instance_of == want_io { format!("\"{nm}\"") } else { app.core.alert("A block with this name already exists."); return false; }
        } else {
            let Ok(n) = c.number.trim().parse::<f64>() else { app.core.alert("Invalid number."); return false };
            if plc.blocks.iter().any(|b| b.is_db() && b.number == n) { app.core.alert(format!("DB{n} already exists.")); return false; }
            plc.new_block("DB", Some(&nm), "", "", Some(n), want_io, c.fb.is_none());
            format!("\"{nm}\"")
        }
    };
    let ed_id = match &c.then { CallThen::Insert { ed, .. } | CallThen::Replace { ed, .. } | CallThen::SclText { ed, .. } => *ed };
    let then = c.then.clone();
    let Some(ed_idx) = app.eds.iter().position(|e| e.id == ed_id) else { return true };
    if let CallThen::SclText { tpl, .. } = &then {
        let txt = tpl.replace("%I", &op);
        let App { core, eds, .. } = app;
        super::ed_scl::insert_text(&mut eds[ed_idx], core, &txt);
        return true;
    }
    let ed = &mut app.eds[ed_idx];
    let Some(b) = app.core.proj.as_mut().and_then(|p| p.dev_mut(&c.dev)).and_then(|d| d.plc_mut()).and_then(|p| p.block_mut(&c.blk)) else { return true };
    match then {
        CallThen::Insert { nid, sid, idx, mut elem, .. } => {
            elem.ops.insert("inst".into(), op);
            let eid = elem.id.clone();
            if let Some(net) = b.networks.iter_mut().find(|n| n.id == nid) {
                if let Some(s) = crate::lad::series_mut(&mut net.rung, &sid) { let i = idx.min(s.items.len()); s.items.insert(i, Node::Elem(elem)); ed.sel = LadSel::Elem { nid: nid.clone(), sid, i, j: i, ids: vec![eid.clone()] }; }
            }
            super::ed_lad::start_first_operand(ed, b, &nid, &eid);
            app.core.sel = Sel::Elem(c.dev.clone(), c.blk.clone(), eid);
        }
        CallThen::Replace { nid, eid, mut elem, .. } => {
            elem.ops.insert("inst".into(), op);
            elem.id = eid.clone();
            if let Some(net) = b.networks.iter_mut().find(|n| n.id == nid) { if let Some(Node::Elem(e)) = crate::lad::node_mut(&mut net.rung, &eid) { *e = elem; } }
            super::ed_lad::start_first_operand(ed, b, &nid, &eid);
        }
        CallThen::SclText { .. } => {}
    }
    app.core.mark("Insert instruction");
    true
}

/* ---------------- Define tag ---------------- */

fn define_tag(app: &mut App, d: &DefTag) -> bool {
    let Some(plc) = app.core.proj.as_mut().and_then(|p| p.dev_mut(&d.dev)).and_then(|x| x.plc_mut()) else { return true };
    let name = d.name.trim().to_string();
    if name.is_empty() || name.contains('"') { app.core.alert("Invalid tag name."); return false; }
    if plc.find_tag(&name).is_some() { app.core.alert("A tag with this name already exists."); return false; }
    let Some(a) = types::Addr::parse(&d.addr) else { app.core.alert("Invalid address (e.g. %M10.0, %MW20, %I0.0)."); return false };
    if types::size_for(&d.ty) != Some(a.size) { app.core.alert(format!("Address {} does not fit data type {}.", a, d.ty)); return false; }
    let ti = plc.tag_tables.iter().position(|t| t.id == d.table).unwrap_or(0);
    plc.tag_tables[ti].tags.push(Tag::new(&name, &d.ty, &a.to_string(), ""));
    if let Some(b) = app.eds.iter().find(|e| e.id == d.ed).map(|e| e.obj.clone()) {
        if let Some(blk) = plc.block_mut(&b) {
            if let Some(net) = blk.networks.iter_mut().find(|n| n.id == d.nid) {
                if let Some(e) = crate::lad::elem_mut(&mut net.rung, &d.eid) { e.ops.insert(d.key.clone(), format!("\"{name}\"")); }
            }
        }
    }
    app.core.mark("Define tag");
    app.core.status(format!("Tag \"{name}\" defined at {a}."), MsgType::Ok);
    true
}

/* ---------------- Extended download ---------------- */

fn download_ui(app: &mut App, ctx: &Context, d: &mut Dl) -> bool {
    let Some(dev) = app.core.proj.as_ref().and_then(|p| p.dev(&d.dev)).cloned() else { return true };
    let mut done = false;
    let elapsed = d.t.elapsed().as_secs_f32();
    if d.step == 0 && elapsed > 0.7 { d.step = 1; d.found = app.core.sims.contains_key(&d.dev); }
    if d.step == 3 {
        d.progress = (elapsed / 0.9).min(1.0);
        if d.progress >= 1.0 {
            if let (Some(sim), Some(comp)) = (app.core.sims.get_mut(&d.dev), d.comp.clone()) {
                if sim.state == Mode::Run { sim.set_mode(false, false); }
                sim.download(&comp, dev.plc().unwrap());
            }
            d.step = 4;
        }
        ctx.request_repaint();
    }
    if d.step == 0 { ctx.request_repaint(); }
    let title = match d.step { 0 | 1 => "Extended download to device", 2 => "Load preview", 3 => "Downloading...", _ => "Load results" };
    let primary = match d.step { 4 => "Finish", _ => "Load" };
    let mut start_sim = false;
    let r = frame(ctx, "download", title, 760.0, &[(primary, true), ("Cancel", false)], |ui| {
        ui.set_min_height(300.0);
        let grid = |ui: &mut egui::Ui, id: &str, head: &[&str], rows: Vec<Vec<String>>| {
            egui::Grid::new(id).striped(true).num_columns(head.len()).spacing([18.0, 6.0]).show(ui, |ui| {
                for h in head { ui.label(RichText::new(*h).strong()); }
                ui.end_row();
                for r in rows { for c in r { ui.label(c); } ui.end_row(); }
            });
        };
        match d.step {
            0 | 1 => {
                ui.label(RichText::new(format!("Configured access nodes of \"{}\"", dev.name)).strong());
                grid(ui, "acc", &["Device", "Device type", "Slot", "Interface type", "Address", "Subnet"], vec![vec![dev.name.clone(), dev.model.clone(), "1 X1".into(), "PN/IE".into(), dev.ip.clone(), "PN/IE_1".into()]]);
                ui.add_space(8.0);
                theme::form_row(ui, "Type of the PG/PC interface:", |ui| ui.label("PN/IE"));
                theme::form_row(ui, "PG/PC interface:", |ui| ui.label("PLCSIM"));
                theme::form_row(ui, "Connection to interface/subnet:", |ui| ui.label("PN/IE_1"));
                ui.add_space(8.0);
                ui.label(RichText::new("Select target device:").strong());
                if d.step == 0 {
                    ui.horizontal(|ui| { ui.spinner(); ui.label("Searching for accessible devices..."); });
                } else if d.found {
                    grid(ui, "found", &["Device", "Device type", "Interface type", "Address", "Target device"], vec![vec!["CPUcommon".into(), dev.model.clone(), "PN/IE".into(), dev.ip.clone(), dev.name.clone()]]);
                    ui.add_space(6.0);
                    ui.colored_label(theme::green(), "Scan completed. 1 compatible device of 1 accessible device found.");
                } else {
                    ui.horizontal(|ui| {
                        ui.colored_label(theme::red(), "No compatible devices found.");
                        if ui.link("Start the PLC simulation (PLCSIM)").clicked() { start_sim = true; }
                    });
                }
            }
            2 => {
                let comp = d.comp.as_ref().unwrap();
                ui.label(RichText::new("Check before loading").strong());
                let mut rows: Vec<(&str, String, String, String)> = vec![];
                if !comp.ok {
                    rows.push(("err", dev.name.clone(), "Download cannot be performed: the software contains errors. See Info > Compile.".into(), String::new()));
                    for m in comp.msgs.iter().filter(|m| m.ty == MsgType::Err).take(12) { rows.push(("err", m.path.rsplit(" > ").next().unwrap_or("").to_string(), m.text.clone(), String::new())); }
                } else {
                    rows.push(("ok", dev.name.clone(), "Ready for loading.".into(), String::new()));
                    if app.core.sims.get(&d.dev).map(|s| s.state == Mode::Run).unwrap_or(false) { rows.push(("warn", "Stop modules".into(), "The modules are stopped for downloading to device.".into(), "Stop all".into())); }
                    rows.push(("ok", "Software".into(), "Download software to device".into(), "Consistent download".into()));
                    if comp.warnings > 0 { rows.push(("warn", "Warnings".into(), format!("{} warning(s) - see Info > Compile.", comp.warnings), String::new())); }
                }
                egui::Grid::new("prev").striped(true).num_columns(4).spacing([14.0, 6.0]).show(ui, |ui| {
                    for h in ["Status", "Target", "Message", "Action"] { ui.label(RichText::new(h).strong()); }
                    ui.end_row();
                    for (ic, t, m, a) in rows {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                        super::icons::paint(ui.painter(), r, ic);
                        ui.label(t); ui.label(m); ui.label(a); ui.end_row();
                    }
                });
            }
            3 => {
                ui.label(if d.progress < 0.4 { "Downloading to device..." } else { "Loading software..." });
                ui.add(egui::ProgressBar::new(d.progress).show_percentage());
            }
            _ => {
                ui.label(RichText::new("Status and actions after downloading to device").strong());
                egui::Grid::new("res").striped(true).num_columns(4).spacing([14.0, 6.0]).show(ui, |ui| {
                    for h in ["Status", "Target", "Message", "Action"] { ui.label(RichText::new(h).strong()); }
                    ui.end_row();
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover()); super::icons::paint(ui.painter(), r, "ok");
                    ui.label(&dev.name); ui.label("Downloading to device completed without error."); ui.label(""); ui.end_row();
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover()); super::icons::paint(ui.painter(), r, "ok");
                    ui.label("Start modules"); ui.label("Start modules after downloading to device.");
                    egui::ComboBox::from_id_salt("startall").selected_text(if d.start_all { "Start all" } else { "No action" }).show_ui(ui, |ui| { ui.selectable_value(&mut d.start_all, true, "Start all"); ui.selectable_value(&mut d.start_all, false, "No action"); });
                    ui.end_row();
                });
            }
        }
    });
    if start_sim { app.core.dialogs.retain(|x| !matches!(x, Dialog::Download(_))); app.core.dialogs.push(Dialog::confirm("Start simulation", "Do you want to start the PLC simulation (PLCSIM)?", "OK", ConfirmAct::StartSim(d.dev.clone()))); return false; }
    match r {
        Some(0) => match d.step {
            1 if d.found => {
                let comp = crate::plc::compile(&dev);
                app.core.compiles.insert(d.dev.clone(), comp.clone());
                app.core.last_compiled = Some(d.dev.clone());
                d.comp = Some(comp);
                d.step = 2;
            }
            2 => { if d.comp.as_ref().map(|c| c.ok).unwrap_or(false) { d.step = 3; d.t = Instant::now(); } }
            4 => {
                let w = d.comp.as_ref().map(|c| c.warnings).unwrap_or(0);
                if d.start_all { if let Some(s) = app.core.sims.get_mut(&d.dev) { s.set_mode(true, false); } }
                app.core.status(format!("Loading completed (errors: 0; warnings: {w})."), MsgType::Ok);
                done = true;
            }
            _ => {}
        },
        Some(_) => { if d.step != 3 { done = true; } }
        None => {}
    }
    done
}

#[allow(dead_code)]
pub fn new_tag_name(plc: &model::Plc) -> String {
    let names: Vec<String> = plc.all_tags().map(|t| t.name.clone()).collect();
    unique_name(&names, "Tag_1")
}
#[allow(dead_code)]
fn _unused() -> String { uid() }
