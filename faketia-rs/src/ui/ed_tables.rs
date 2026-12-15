//! Table editors: PLC tags, data blocks, watch tables, HMI tags, connections, HMI alarms.

use egui::{Color32, RichText, Ui, Vec2};

use crate::app::{Core, Ed};
use crate::hmi;
use crate::model::{self, uid, unique_name, Alarm, Conn, Const, HmiTag, Tag, Var, WatchRow};
use crate::plc;
use crate::types::{self, Addr, Value};
use crate::ui::theme;

const TAG_TYPES: &[&str] = &["Bool", "Byte", "Word", "DWord", "SInt", "Int", "DInt", "USInt", "UInt", "UDInt", "Real", "Time", "Char"];

fn toolbar(ui: &mut Ui, f: impl FnOnce(&mut Ui)) {
    egui::Frame::new().fill(Color32::from_rgb(0xf4, 0xf6, 0xf8)).inner_margin(egui::Margin::symmetric(6, 2)).show(ui, |ui| { ui.set_width(ui.available_width()); ui.horizontal(f); });
}
fn head(ui: &mut Ui, cols: &[&str]) { for c in cols { ui.label(RichText::new(*c).strong()); } ui.end_row(); }
fn del_btn(ui: &mut Ui, n: usize) -> bool {
    ui.add(egui::Button::new(RichText::new(format!("{n}")).color(theme::MUTED)).frame(false)).on_hover_text("Click to delete this row").clicked()
}
fn type_combo(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, v: &mut String, list: &[&str]) -> bool {
    let mut ch = false;
    egui::ComboBox::from_id_salt(id).width(90.0).selected_text(v.clone()).show_ui(ui, |ui| { for t in list { if ui.selectable_label(v == t, *t).clicked() { *v = t.to_string(); ch = true; } } });
    ch
}
fn valid_ident(n: &str) -> bool { n.chars().next().map(|c| c.is_ascii_alphabetic() || c == '_').unwrap_or(false) && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') }

/* ---------------- PLC tags ---------------- */

pub fn tags(ed: &mut Ed, core: &mut Core, ui: &mut Ui) {
    let online = core.online_sim(&ed.dev).map(|s| s.state == plc::Mode::Run || s.prog.is_some()).unwrap_or(false);
    ui.add_space(2.0);
    if let Some(i) = theme::tabs(ui, &["Tags", "User constants"], ed.tab) { ed.tab = i; }
    toolbar(ui, |ui| {
        if theme::icon_btn(ui, "glasses", "Monitor all", ed.mon).clicked() { ed.mon = !ed.mon; }
        theme::hint(ui, "Tip: type a name in <Add new>; type and address continue from the previous tag. Click a row number to delete it.");
    });
    let mon = ed.mon && online;
    let sim_vals: Vec<Option<String>> = {
        let p = core.proj.as_ref().and_then(|p| p.dev(&ed.dev)).and_then(|d| d.plc());
        let sim = core.online_sim(&ed.dev);
        match (p, sim, mon) {
            (Some(p), Some(s), true) => p.tag_tables.iter().filter(|t| ed.obj == "*" || t.id == ed.obj).flat_map(|t| t.tags.iter()).map(|g| plc::resolve(p, None, &format!("\"{}\"", g.name), false).r.map(|r| types::format(&g.ty, &s.read(&r), false))).collect(),
            _ => vec![],
        }
    };
    let Some(plcx) = core.proj.as_mut().and_then(|p| p.dev_mut(&ed.dev)).and_then(|d| d.plc_mut()) else { return };
    let mut changed = false;
    let mut err: Option<String> = None;
    egui::ScrollArea::both().id_salt(("tags", ed.id)).auto_shrink([false, false]).show(ui, |ui| {
        egui::Frame::new().inner_margin(6).show(ui, |ui| {
            if ed.tab == 1 {
                let tables: Vec<usize> = (0..plcx.tag_tables.len()).filter(|i| ed.obj == "*" || plcx.tag_tables[*i].id == ed.obj).collect();
                egui::Grid::new(("consts", ed.id)).striped(true).num_columns(5).spacing([10.0, 3.0]).show(ui, |ui| {
                    head(ui, &["", "Name", "Data type", "Value", "Comment"]);
                    for ti in &tables {
                        let mut del = None;
                        for (i, c) in plcx.tag_tables[*ti].consts.iter_mut().enumerate() {
                            if del_btn(ui, i + 1) { del = Some(i); }
                            changed |= ui.add_sized([170.0, 20.0], egui::TextEdit::singleline(&mut c.name)).changed();
                            changed |= type_combo(ui, ("ct", &c.id), &mut c.ty, TAG_TYPES);
                            changed |= ui.add_sized([100.0, 20.0], egui::TextEdit::singleline(&mut c.value)).changed();
                            changed |= ui.add_sized([260.0, 20.0], egui::TextEdit::singleline(&mut c.comment)).changed();
                            ui.end_row();
                        }
                        if let Some(i) = del { plcx.tag_tables[*ti].consts.remove(i); changed = true; }
                    }
                    ui.label("");
                    let r = ui.add_sized([170.0, 20.0], egui::TextEdit::singleline(&mut ed.new_text).hint_text(RichText::new("<Add new>").italics()));
                    if r.lost_focus() && !ed.new_text.trim().is_empty() {
                        let n = ed.new_text.trim().to_string();
                        if !valid_ident(&n) { err = Some("Invalid name.".into()); } else if let Some(ti) = tables.first() { plcx.tag_tables[*ti].consts.push(Const { id: uid(), name: n, ty: "Int".into(), value: "0".into(), comment: String::new() }); changed = true; }
                        ed.new_text.clear();
                    }
                    ui.end_row();
                });
                return;
            }
            let all = ed.obj == "*";
            let mut cols = vec!["", "Name"];
            if all { cols.push("Tag table"); }
            cols.extend(["Data type", "Address", "Retain", "Accessible", "Writable", "Visible"]);
            if mon { cols.push("Monitor value"); }
            cols.push("Comment");
            let names_all: Vec<String> = plcx.all_tags().map(|t| t.name.to_lowercase()).collect();
            egui::Grid::new(("tagsgrid", ed.id)).striped(true).num_columns(cols.len()).spacing([10.0, 3.0]).show(ui, |ui| {
                head(ui, &cols);
                let mut k = 0usize;
                let ntab = plcx.tag_tables.len();
                for ti in 0..ntab {
                    if !all && plcx.tag_tables[ti].id != ed.obj { continue; }
                    let tname = plcx.tag_tables[ti].name.clone();
                    let mut del = None;
                    for (i, g) in plcx.tag_tables[ti].tags.iter_mut().enumerate() {
                        if del_btn(ui, k + 1) { del = Some(i); }
                        let mut name = g.name.clone();
                        let r = ui.add_sized([170.0, 20.0], egui::TextEdit::singleline(&mut name));
                        if r.changed() {
                            let n = name.trim();
                            if !n.is_empty() && !n.contains('"') && (n.eq_ignore_ascii_case(&g.name) || !names_all.contains(&n.to_lowercase())) { g.name = n.to_string(); changed = true; }
                        }
                        if all { ui.label(RichText::new(&tname).color(theme::MUTED)); }
                        let mut ty = g.ty.clone();
                        if type_combo(ui, ("tt", &g.id), &mut ty, TAG_TYPES) { g.addr = types::addr_retype(&g.addr, &ty); g.ty = ty; changed = true; }
                        let bad = Addr::parse(&g.addr).map(|a| types::size_for(&g.ty) != Some(a.size)).unwrap_or(true);
                        let r = ui.add_sized([80.0, 20.0], egui::TextEdit::singleline(&mut g.addr).text_color(if bad { theme::RED } else { theme::TEXT }));
                        if r.lost_focus() { g.addr = types::addr_norm(&g.addr); changed = true; }
                        changed |= ui.checkbox(&mut g.retain, "").changed();
                        changed |= ui.checkbox(&mut g.hmi_access, "").changed();
                        changed |= ui.checkbox(&mut g.hmi_write, "").changed();
                        changed |= ui.checkbox(&mut g.hmi_visible, "").changed();
                        if mon { ui.label(RichText::new(sim_vals.get(k).cloned().flatten().unwrap_or_default()).color(Color32::from_rgb(0x10, 0x70, 0x10)).monospace()); }
                        changed |= ui.add_sized([260.0, 20.0], egui::TextEdit::singleline(&mut g.comment)).changed();
                        ui.end_row();
                        k += 1;
                    }
                    if let Some(i) = del { plcx.tag_tables[ti].tags.remove(i); changed = true; }
                }
                ui.label("");
                let r = ui.add_sized([170.0, 20.0], egui::TextEdit::singleline(&mut ed.new_text).hint_text(RichText::new("<Add new>").italics()));
                if r.lost_focus() && !ed.new_text.trim().is_empty() {
                    let n = ed.new_text.trim().to_string();
                    if n.contains('"') { err = Some("Invalid tag name.".into()); }
                    else if names_all.contains(&n.to_lowercase()) { err = Some("A tag with this name already exists.".into()); }
                    else {
                        let ti = plcx.tag_tables.iter().position(|t| t.id == ed.obj).unwrap_or(0);
                        let prev = plcx.tag_tables[ti].tags.last().cloned();
                        let ty = prev.as_ref().map(|p| p.ty.clone()).unwrap_or_else(|| "Bool".into());
                        let mut addr = prev.as_ref().map(|p| types::addr_next(&p.addr, &ty)).unwrap_or_else(|| if ty == "Bool" { "%M0.0".into() } else { "%MW0".into() });
                        while plcx.all_tags().any(|t| Addr::parse(&t.addr).zip(Addr::parse(&addr)).map(|(a, b)| types::addr_overlaps(&a, &b)).unwrap_or(false)) { addr = types::addr_next(&addr, &ty); }
                        plcx.tag_tables[ti].tags.push(Tag::new(&n, &ty, &addr, ""));
                        changed = true;
                    }
                    ed.new_text.clear();
                }
                ui.end_row();
            });
        });
    });
    if let Some(e) = err { core.alert(e); }
    if changed { core.mark("Tag table"); }
}

/* ---------------- data block ---------------- */

pub fn db(ed: &mut Ed, core: &mut Core, ui: &mut Ui) {
    let online = core.is_online(&ed.dev);
    toolbar(ui, |ui| {
        if theme::icon_btn(ui, "compile", "Compile (Ctrl+B)", false).clicked() { core.act(crate::app::Action::Compile(Some(ed.dev.clone()))); }
        if theme::icon_btn(ui, "glasses", "Monitor all", ed.mon).clicked() { ed.mon = !ed.mon; }
    });
    let mon = ed.mon && online;
    let Some(plcs) = core.proj.as_ref().and_then(|p| p.dev(&ed.dev)).and_then(|d| d.plc()).cloned() else { return };
    let Some(b) = plcs.block(&ed.obj).cloned() else { return };
    let vals: Vec<String> = match core.online_sim(&ed.dev) {
        Some(s) if mon => plcs.instance_vars(&b).iter().map(|v| s.mem.dbs.get(&b.name).and_then(|d| d.field(&v.name)).map(|x| types::format(&v.ty, x, false)).unwrap_or_default()).collect(),
        _ => vec![],
    };
    let mut changed = false;
    let mut err = None;
    egui::ScrollArea::both().id_salt(("db", ed.id)).auto_shrink([false, false]).show(ui, |ui| {
        egui::Frame::new().inner_margin(6).show(ui, |ui| {
            if let Some(io) = &b.instance_of {
                let src = if types::sys_kind(io).is_some() { io.clone() } else { plcs.block(io).map(|f| f.label()).unwrap_or_default() };
                theme::hint(ui, &format!("Instance data block of {src}. The structure comes from the function block and cannot be edited here."));
                ui.add_space(4.0);
                egui::Grid::new(("dbi", ed.id)).striped(true).num_columns(if mon { 4 } else { 3 }).spacing([16.0, 3.0]).show(ui, |ui| {
                    let mut cols = vec!["Name", "Data type", "Section"]; if mon { cols.push("Monitor value"); } head(ui, &cols);
                    let fb = plcs.block(io);
                    for (i, v) in plcs.instance_vars(&b).iter().enumerate() {
                        ui.label(&v.name); ui.label(&v.ty);
                        let sec = fb.map(|f| ["Input", "Output", "InOut", "Static"].iter().find(|s| f.iface.sec(s).iter().any(|x| x.name == v.name)).map(|s| s.to_string()).unwrap_or_default()).unwrap_or_else(|| "Static".into());
                        ui.label(RichText::new(sec).color(theme::MUTED));
                        if mon { ui.label(RichText::new(vals.get(i).cloned().unwrap_or_default()).color(Color32::from_rgb(0x10, 0x70, 0x10)).monospace()); }
                        ui.end_row();
                    }
                });
                return;
            }
            let Some(blk) = core.proj.as_mut().and_then(|p| p.dev_mut(&ed.dev)).and_then(|d| d.plc_mut()).and_then(|p| p.block_mut(&ed.obj)) else { return };
            let mut cols = vec!["", "Name", "Data type", "Start value"]; if mon { cols.push("Monitor value"); } cols.extend(["Retain", "Comment"]);
            egui::Grid::new(("dbg", ed.id)).striped(true).num_columns(cols.len()).spacing([10.0, 3.0]).show(ui, |ui| {
                head(ui, &cols);
                let mut del = None;
                let all: Vec<String> = types::ELEMENTARY.iter().map(|s| s.to_string()).chain(types::SYSTEM.iter().map(|s| s.to_string())).collect();
                let allr: Vec<&str> = all.iter().map(|s| s.as_str()).collect();
                for (i, v) in blk.vars.iter_mut().enumerate() {
                    if del_btn(ui, i + 1) { del = Some(i); }
                    changed |= ui.add_sized([160.0, 20.0], egui::TextEdit::singleline(&mut v.name)).changed();
                    changed |= type_combo(ui, ("dbt", &v.id), &mut v.ty, &allr);
                    let bad = !v.start.is_empty() && types::is_elementary(&v.ty) && types::parse_value(&v.ty, &v.start).is_err();
                    changed |= ui.add_enabled_ui(types::is_elementary(&v.ty), |ui| ui.add_sized([90.0, 20.0], egui::TextEdit::singleline(&mut v.start).text_color(if bad { theme::RED } else { theme::TEXT }))).inner.changed();
                    if mon { ui.label(RichText::new(vals.get(i).cloned().unwrap_or_default()).color(Color32::from_rgb(0x10, 0x70, 0x10)).monospace()); }
                    changed |= ui.checkbox(&mut v.retain, "").changed();
                    changed |= ui.add_sized([260.0, 20.0], egui::TextEdit::singleline(&mut v.comment)).changed();
                    ui.end_row();
                }
                if let Some(i) = del { blk.vars.remove(i); changed = true; }
                ui.label("");
                let r = ui.add_sized([160.0, 20.0], egui::TextEdit::singleline(&mut ed.new_text).hint_text(RichText::new("<Add new>").italics()));
                if r.lost_focus() && !ed.new_text.trim().is_empty() {
                    let n = ed.new_text.trim().to_string();
                    if !valid_ident(&n) || blk.vars.iter().any(|x| x.name.eq_ignore_ascii_case(&n)) { err = Some("Invalid or duplicate name.".to_string()); }
                    else { let ty = blk.vars.last().map(|p| p.ty.clone()).unwrap_or_else(|| "Bool".into()); blk.vars.push(Var::new(&n, &ty)); changed = true; }
                    ed.new_text.clear();
                }
                ui.end_row();
            });
            ui.add_space(6.0);
            theme::hint(ui, "Global DB: access with \"DB_name\".Variable from any block. Start values are loaded at download / warm restart (except retain).");
        });
    });
    if let Some(e) = err { core.alert(e); }
    if changed { core.mark("Data block"); }
}

/* ---------------- watch table ---------------- */

pub fn watch(ed: &mut Ed, core: &mut Core, ui: &mut Ui) {
    let online = core.is_online(&ed.dev);
    let mut modify_now = false;
    toolbar(ui, |ui| {
        if theme::icon_btn(ui, "glasses", "Monitor all", ed.mon).clicked() { if !online { core.alert("Go online first (Ctrl+K)."); } else { ed.mon = !ed.mon; } }
        if theme::icon_btn(ui, "modify", "Modify all selected values once and now", false).clicked() { if !online { core.alert("Go online first (Ctrl+K)."); } else { modify_now = true; } }
        theme::hint(ui, "Enter tags or addresses, a modify value, tick the box and click \"Modify now\".");
    });
    let mon = ed.mon && online;
    let Some(plcs) = core.proj.as_ref().and_then(|p| p.dev(&ed.dev)).and_then(|d| d.plc()).cloned() else { return };
    let Some(wt) = plcs.watch_tables.iter().find(|w| w.id == ed.obj).cloned() else { return };
    // values
    let resolved: Vec<plc::Res> = wt.rows.iter().map(|r| plc::resolve(&plcs, None, &r.op, false)).collect();
    let vals: Vec<String> = match core.online_sim(&ed.dev) {
        Some(s) if mon => wt.rows.iter().zip(&resolved).map(|(row, r)| match &r.r { Some(rf) => fmt_watch(&s.read(rf), &r.ty, &row.fmt), None => String::new() }).collect(),
        _ => vec![],
    };
    if modify_now {
        let mut errs = vec![];
        if let Some(s) = core.sims.get_mut(&ed.dev) {
            for (row, r) in wt.rows.iter().zip(&resolved) {
                if !row.chk || row.modv.trim().is_empty() { continue; }
                match (&r.r, types::parse_value(&r.ty, &row.modv)) { (Some(rf), Ok(v)) => s.ext_write(rf, &v), (_, Err(e)) => errs.push(format!("{}: {e}", row.op)), _ => {} }
            }
        }
        if !errs.is_empty() { core.alert(errs.join("\n")); } else { core.status("Values modified.", crate::plc::MsgType::Ok); }
    }
    let Some(w) = core.proj.as_mut().and_then(|p| p.dev_mut(&ed.dev)).and_then(|d| d.plc_mut()).and_then(|p| p.watch_tables.iter_mut().find(|w| w.id == ed.obj)) else { return };
    let mut changed = false;
    egui::ScrollArea::both().id_salt(("watch", ed.id)).auto_shrink([false, false]).show(ui, |ui| {
        egui::Frame::new().inner_margin(6).show(ui, |ui| {
            egui::Grid::new(("wg", ed.id)).striped(true).num_columns(8).spacing([10.0, 3.0]).show(ui, |ui| {
                head(ui, &["i", "Name", "Address", "Display format", "Monitor value", "Modify value", "", "Comment"]);
                let mut del = None;
                for (i, row) in w.rows.iter_mut().enumerate() {
                    if del_btn(ui, i + 1) { del = Some(i); }
                    let r = ui.add_sized([180.0, 20.0], egui::TextEdit::singleline(&mut row.op));
                    if r.lost_focus() { changed = true; }
                    let res = resolved.get(i);
                    ui.label(RichText::new(res.and_then(|r| r.addr.clone()).unwrap_or_default()).color(theme::MUTED));
                    let fmts = ["", "DEC", "HEX", "BIN", "Bool"];
                    egui::ComboBox::from_id_salt(("wf", &row.id)).width(70.0).selected_text(if row.fmt.is_empty() { "Auto".to_string() } else { row.fmt.clone() }).show_ui(ui, |ui| { for f in fmts { if ui.selectable_label(row.fmt == f, if f.is_empty() { "Auto" } else { f }).clicked() { row.fmt = f.into(); changed = true; } } });
                    let mv = vals.get(i).cloned().unwrap_or_default();
                    let err = res.and_then(|r| r.err.clone());
                    if let Some(e) = err.filter(|_| !row.op.trim().is_empty()) { ui.label(RichText::new("invalid").color(theme::RED)).on_hover_text(e); } else { ui.label(RichText::new(mv).color(Color32::from_rgb(0x10, 0x70, 0x10)).monospace()); }
                    changed |= ui.add_sized([90.0, 20.0], egui::TextEdit::singleline(&mut row.modv)).changed();
                    changed |= ui.checkbox(&mut row.chk, "").changed();
                    changed |= ui.add_sized([200.0, 20.0], egui::TextEdit::singleline(&mut row.comment)).changed();
                    ui.end_row();
                }
                if let Some(i) = del { w.rows.remove(i); changed = true; }
                ui.label("");
                let r = ui.add_sized([180.0, 20.0], egui::TextEdit::singleline(&mut ed.new_text).hint_text(RichText::new("<Add new>").italics()));
                if r.lost_focus() && !ed.new_text.trim().is_empty() {
                    let mut op = ed.new_text.trim().to_string();
                    if !op.starts_with('"') && !op.starts_with('%') && plcs.find_tag(&op).is_some() { op = format!("\"{op}\""); }
                    w.rows.push(WatchRow { id: uid(), op, ..Default::default() });
                    ed.new_text.clear();
                    changed = true;
                }
                ui.end_row();
            });
        });
    });
    if changed { core.mark("Watch table"); }
}
fn fmt_watch(v: &Value, ty: &str, fmt: &str) -> String {
    match fmt {
        "DEC" => v.as_i64().to_string(),
        "HEX" => format!("16#{:X}", v.as_i64() as u32),
        "BIN" => format!("2#{:b}", v.as_i64() as u32),
        "Bool" => if v.truthy() { "TRUE".into() } else { "FALSE".into() },
        _ => types::format(ty, v, false),
    }
}

/* ---------------- HMI tags ---------------- */

pub fn hmi_tags(ed: &mut Ed, core: &mut Core, ui: &mut Ui) {
    let Some(p) = core.proj.clone() else { return };
    let Some(dev) = p.dev(&ed.dev) else { return };
    let h = dev.hmi().unwrap();
    let conns: Vec<String> = h.connections.iter().map(|c| c.name.clone()).collect();
    let mut changed = false;
    let mut err = None;
    let mut renames: Vec<(String, String)> = vec![];
    let Some(hm) = core.proj.as_mut().and_then(|p| p.dev_mut(&ed.dev)).and_then(|d| d.hmi_mut()) else { return };
    let all = ed.obj == "*";
    egui::ScrollArea::both().id_salt(("ht", ed.id)).auto_shrink([false, false]).show(ui, |ui| {
        egui::Frame::new().inner_margin(6).show(ui, |ui| {
            egui::Grid::new(("htg", ed.id)).striped(true).num_columns(9).spacing([10.0, 3.0]).show(ui, |ui| {
                head(ui, &["", "Name", "Data type", "Connection", "PLC name", "PLC tag", "Address", "Acq. cycle", "Comment"]);
                let names: Vec<String> = hm.all_tags().map(|t| t.name.to_lowercase()).collect();
                let mut k = 0;
                for ti in 0..hm.tag_tables.len() {
                    if !all && hm.tag_tables[ti].id != ed.obj { continue; }
                    let mut del = None;
                    for (i, g) in hm.tag_tables[ti].tags.iter_mut().enumerate() {
                        k += 1;
                        if del_btn(ui, k) { del = Some(i); }
                        let mut name = g.name.clone();
                        if ui.add_sized([150.0, 20.0], egui::TextEdit::singleline(&mut name)).changed() {
                            let n = name.trim().to_string();
                            if !n.is_empty() && (n.eq_ignore_ascii_case(&g.name) || !names.contains(&n.to_lowercase())) { renames.push((g.name.clone(), n.clone())); g.name = n; changed = true; }
                        }
                        if g.conn.is_empty() { changed |= type_combo(ui, ("htt", &g.id), &mut g.ty, types::ELEMENTARY); } else { ui.label(&g.ty); }
                        let mut c = g.conn.clone();
                        egui::ComboBox::from_id_salt(("hc", &g.id)).width(130.0).selected_text(if c.is_empty() { "<Internal tag>".to_string() } else { c.clone() }).show_ui(ui, |ui| {
                            if ui.selectable_label(c.is_empty(), "<Internal tag>").clicked() { c.clear(); }
                            for cn in &conns { if ui.selectable_label(&c == cn, cn).clicked() { c = cn.clone(); } }
                        });
                        if c != g.conn { g.conn = c; if g.conn.is_empty() { g.plc_tag.clear(); } changed = true; }
                        let pl = h.connections.iter().find(|x| x.name == g.conn).and_then(|x| p.dev(&x.plc_id));
                        ui.label(pl.map(|x| x.name.clone()).unwrap_or_default());
                        let res = pl.map(|x| plc::resolve(x.plc().unwrap(), None, &g.plc_tag, false));
                        let bad = res.as_ref().map(|r| r.err.is_some()).unwrap_or(false);
                        let r = ui.add_enabled_ui(!g.conn.is_empty(), |ui| ui.add_sized([170.0, 20.0], egui::TextEdit::singleline(&mut g.plc_tag).text_color(if bad { theme::RED } else { theme::TEXT }))).inner;
                        if r.lost_focus() {
                            if let Some(x) = pl { let rr = plc::resolve(x.plc().unwrap(), None, &g.plc_tag, false); if rr.err.is_none() { g.ty = rr.ty; } }
                            changed = true;
                        }
                        ui.label(RichText::new(res.and_then(|r| if r.err.is_none() { Some(r.addr.unwrap_or_else(|| "<symbolic access>".into())) } else { None }).unwrap_or_default()).color(theme::MUTED));
                        let mut acq = if g.acq.is_empty() { "100 ms".to_string() } else { g.acq.clone() };
                        egui::ComboBox::from_id_salt(("acq", &g.id)).width(70.0).selected_text(acq.clone()).show_ui(ui, |ui| { for a in ["100 ms", "500 ms", "1 s", "2 s"] { if ui.selectable_label(acq == a, a).clicked() { acq = a.into(); } } });
                        if acq != g.acq { g.acq = acq; changed = true; }
                        changed |= ui.add_sized([200.0, 20.0], egui::TextEdit::singleline(&mut g.comment)).changed();
                        ui.end_row();
                    }
                    if let Some(i) = del { hm.tag_tables[ti].tags.remove(i); changed = true; }
                }
                ui.label("");
                let r = ui.add_sized([150.0, 20.0], egui::TextEdit::singleline(&mut ed.new_text).hint_text(RichText::new("<Add new>").italics()));
                if r.lost_focus() && !ed.new_text.trim().is_empty() {
                    let n = ed.new_text.trim().to_string();
                    if names.contains(&n.to_lowercase()) { err = Some("A tag with this name already exists.".to_string()); }
                    else { let ti = hm.tag_tables.iter().position(|t| t.id == ed.obj).unwrap_or(0); hm.tag_tables[ti].tags.push(HmiTag { id: uid(), name: n, ty: "Int".into(), conn: String::new(), plc_tag: String::new(), acq: "100 ms".into(), comment: String::new() }); changed = true; }
                    ed.new_text.clear();
                }
                ui.end_row();
            });
            ui.add_space(6.0);
            theme::hint(ui, "HMI tags connect screen objects to PLC tags. They are also created automatically when you pick a PLC tag in an object's properties. Internal tags exist only in the HMI.");
        });
    });
    if !renames.is_empty() { if let Some(d) = core.proj.as_mut().and_then(|p| p.dev_mut(&ed.dev)) { for (a, b) in renames { hmi::rename_tag_refs(d, &a, &b); } } }
    if let Some(e) = err { core.alert(e); }
    if changed { core.mark("HMI tags"); }
}

/* ---------------- connections ---------------- */

pub fn hmi_conn(ed: &mut Ed, core: &mut Core, ui: &mut Ui) {
    let Some(p) = core.proj.clone() else { return };
    let plcs: Vec<(String, String, String)> = p.plcs().map(|d| (d.id.clone(), d.name.clone(), d.ip.clone())).collect();
    let mut changed = false;
    let mut add = false;
    let mut renames = vec![];
    if let Some(h) = core.proj.as_mut().and_then(|p| p.dev_mut(&ed.dev)).and_then(|d| d.hmi_mut()) {
        egui::Frame::new().inner_margin(6).show(ui, |ui| {
            egui::Grid::new(("conns", ed.id)).striped(true).num_columns(5).spacing([14.0, 3.0]).show(ui, |ui| {
                head(ui, &["", "Name", "Communication driver", "Partner (PLC)", "Address"]);
                let mut del = None;
                for (i, c) in h.connections.iter_mut().enumerate() {
                    if del_btn(ui, i + 1) { del = Some(i); }
                    let old = c.name.clone();
                    if ui.add_sized([150.0, 20.0], egui::TextEdit::singleline(&mut c.name)).lost_focus() && c.name != old { renames.push((old, c.name.clone())); changed = true; }
                    ui.label(&c.driver);
                    let cur = c.plc_id.clone();
                    egui::ComboBox::from_id_salt(("cp", &c.id)).width(120.0).selected_text(plcs.iter().find(|x| x.0 == cur).map(|x| x.1.clone()).unwrap_or("?".into())).show_ui(ui, |ui| {
                        for (id, n, _) in &plcs { if ui.selectable_label(*id == cur, n).clicked() { c.plc_id = id.clone(); changed = true; } }
                    });
                    ui.label(plcs.iter().find(|x| x.0 == c.plc_id).map(|x| x.2.clone()).unwrap_or_default());
                    ui.end_row();
                }
                if let Some(i) = del { h.connections.remove(i); changed = true; }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add_enabled(!plcs.is_empty(), egui::Button::new("Add new connection")).clicked() { add = true; }
                theme::hint(ui, if plcs.is_empty() { "Add a PLC to the project first." } else { "The HMI reads and writes PLC tags through these connections." });
            });
        });
        for (a, b) in &renames { for t in h.tag_tables.iter_mut().flat_map(|t| t.tags.iter_mut()) { if t.conn == *a { t.conn = b.clone(); } } }
    }
    if add {
        let used: Vec<String> = core.proj.as_ref().and_then(|p| p.dev(&ed.dev)).and_then(|d| d.hmi()).map(|h| h.connections.iter().map(|c| c.plc_id.clone()).collect()).unwrap_or_default();
        let target = plcs.iter().find(|x| !used.contains(&x.0)).or(plcs.first()).map(|x| x.0.clone());
        if let (Some(t), Some(p)) = (target, core.proj.as_mut()) {
            if used.contains(&t) {
                let h = p.dev_mut(&ed.dev).unwrap().hmi_mut().unwrap();
                let names: Vec<String> = h.connections.iter().map(|c| c.name.clone()).collect();
                h.connections.push(Conn { id: uid(), name: unique_name(&names, "HMI_Connection_1"), plc_id: t, driver: "SIMATIC S7 1200".into() });
            } else { hmi::ensure_connection(p, &ed.dev, &t); }
            changed = true;
        }
    }
    if changed { core.mark("Connections"); }
}

/* ---------------- HMI alarms ---------------- */

pub fn alarms(ed: &mut Ed, core: &mut Core, ui: &mut Ui) {
    ui.add_space(2.0);
    let _ = theme::tabs(ui, &["Discrete alarms"], 0);
    let Some(p) = core.proj.clone() else { return };
    let Some(dev) = p.dev(&ed.dev).cloned() else { return };
    let addrs: Vec<String> = dev.hmi().unwrap().alarms.iter().map(|a| hmi::trigger_addr(&p, &dev, a)).collect();
    let mut changed = false;
    let mut bind: Option<(usize, String)> = None;
    {
        let Some(h) = core.proj.as_mut().and_then(|p| p.dev_mut(&ed.dev)).and_then(|d| d.hmi_mut()) else { return };
        egui::ScrollArea::both().id_salt(("al", ed.id)).auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(6).show(ui, |ui| {
                egui::Grid::new(("alg", ed.id)).striped(true).num_columns(8).spacing([10.0, 3.0]).show(ui, |ui| {
                    head(ui, &["", "ID", "Name", "Alarm text", "Alarm class", "Trigger tag", "Trigger bit", "Trigger address"]);
                    let mut del = None;
                    for (i, a) in h.alarms.iter_mut().enumerate() {
                        if del_btn(ui, i + 1) { del = Some(i); }
                        let mut id = a.id as i64;
                        if ui.add(egui::DragValue::new(&mut id).range(1..=9999)).changed() { a.id = id as f64; changed = true; }
                        changed |= ui.add_sized([120.0, 20.0], egui::TextEdit::singleline(&mut a.name)).changed();
                        changed |= ui.add_sized([280.0, 20.0], egui::TextEdit::singleline(&mut a.text)).changed();
                        let mut cls = if a.cls.is_empty() { "Errors".to_string() } else { a.cls.clone() };
                        egui::ComboBox::from_id_salt(("acl", i)).width(90.0).selected_text(cls.clone()).show_ui(ui, |ui| { for c in ["Errors", "Warnings"] { if ui.selectable_label(cls == c, c).clicked() { cls = c.into(); } } });
                        if cls != a.cls { a.cls = cls; changed = true; }
                        let mut t = a.tag.clone();
                        let r = ui.add_sized([150.0, 20.0], egui::TextEdit::singleline(&mut t).hint_text("<none>"));
                        if r.changed() { a.tag = t.clone(); }
                        if r.lost_focus() { bind = Some((i, t)); }
                        let mut bit = a.bit as i64;
                        if ui.add(egui::DragValue::new(&mut bit).range(0..=31)).changed() { a.bit = bit as f64; changed = true; }
                        ui.label(RichText::new(addrs.get(i).cloned().unwrap_or_default()).color(theme::MUTED));
                        ui.end_row();
                    }
                    if let Some(i) = del { h.alarms.remove(i); changed = true; }
                    ui.label(""); ui.label("");
                    let r = ui.add_sized([120.0, 20.0], egui::TextEdit::singleline(&mut ed.new_text).hint_text(RichText::new("<Add new>").italics()));
                    if r.lost_focus() && !ed.new_text.trim().is_empty() {
                        let n = ed.new_text.trim().to_string();
                        let id = h.alarms.iter().map(|a| a.id as i64).max().unwrap_or(0) + 1;
                        h.alarms.push(Alarm { id: id as f64, name: n.clone(), text: n, cls: "Errors".into(), tag: String::new(), bit: 0.0 });
                        ed.new_text.clear();
                        changed = true;
                    }
                    ui.end_row();
                });
                ui.add_space(6.0);
                theme::hint(ui, "A discrete alarm comes in when the trigger bit of the trigger tag is 1 (for a Bool tag: when the tag is TRUE). \"Errors\" must be acknowledged; show alarms with an Alarm view on a screen. You can type a PLC tag name as trigger tag; an HMI tag is created for it.");
            });
        });
    }
    if let Some((i, t)) = bind {
        let res = hmi::bind_tag(core.proj.as_mut().unwrap(), &ed.dev, &t);
        match res {
            Ok(n) => { if let Some(a) = core.proj.as_mut().and_then(|p| p.dev_mut(&ed.dev)).and_then(|d| d.hmi_mut()).and_then(|h| h.alarms.get_mut(i)) { a.tag = n.unwrap_or_default(); } changed = true; }
            Err(e) => core.alert(e),
        }
    }
    if changed { core.mark("HMI alarms"); }
    let _ = Vec2::ZERO; let _ = model::uid;
}
