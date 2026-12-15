//! HMI screen editor and the inspector pages for screens and screen objects.

use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::app::{Action, Clip, Core, Ed, ScreenDrag, Sel};
use crate::hmi;
use crate::model::{self, ARow, Appearance, FnCall, Item, Screen, Visibility};
use crate::plc::MsgType;
use crate::ui::hmi_draw::{self, Look};
use crate::ui::taskcards::TcState;
use crate::ui::{self, theme, Drag};

fn screen<'a>(core: &'a Core, ed: &Ed) -> Option<&'a Screen> { core.proj.as_ref()?.dev(&ed.dev)?.hmi()?.screens.iter().find(|s| s.id == ed.obj) }
fn screen_mut<'a>(core: &'a mut Core, ed: &Ed) -> Option<&'a mut Screen> { core.proj.as_mut()?.dev_mut(&ed.dev)?.hmi_mut()?.screens.iter_mut().find(|s| s.id == ed.obj) }
fn snap(ed: &Ed, v: f64) -> f64 { if ed.grid { (v / 5.0).round() * 5.0 } else { v.round() } }

/// Add an object of type `ty` (graphic `shape`) at HMI position `at` (or top-left).
pub fn add_item(ed: &mut Ed, core: &mut Core, ty: &str, shape: Option<&str>, at: Option<Pos2>) {
    let Some(dev) = core.proj.as_ref().and_then(|p| p.dev(&ed.dev)).cloned() else { return };
    let td = hmi::type_def(ty);
    if td.comfort && hmi::is_basic(&dev) { core.alert(format!("{} is not available on {} (Basic Panels). Use a Comfort panel.", td.name, dev.model)); return; }
    let (x, y) = at.map(|p| (snap(ed, p.x as f64), snap(ed, p.y as f64))).unwrap_or((20.0, 20.0));
    let mut it = hmi::new_item(&dev, ty, x, y);
    if let Some(s) = shape { it.set_s("shape", s); }
    let id = it.id.clone();
    let Some(scr) = screen_mut(core, ed) else { return };
    scr.items.push(it);
    ed.hsel = vec![id.clone()];
    core.sel = Sel::Item(ed.dev.clone(), ed.obj.clone(), id);
    core.mark(&format!("Add {ty}"));
}

pub fn cmd(ed: &mut Ed, core: &mut Core, c: &str) {
    match c {
        "delete" => {
            let sel = ed.hsel.clone();
            if let Some(s) = screen_mut(core, ed) { s.items.retain(|i| !sel.contains(&i.id)); }
            ed.hsel.clear();
            core.sel = Sel::Screen(ed.dev.clone(), ed.obj.clone());
            core.mark("Delete");
        }
        "copy" | "cut" => {
            if let Some(s) = screen(core, ed) { core.clip = Some(Clip::HmiItems(s.items.iter().filter(|i| ed.hsel.contains(&i.id)).cloned().collect())); }
            if c == "cut" { cmd(ed, core, "delete"); }
        }
        "paste" => {
            let Some(Clip::HmiItems(items)) = core.clip.clone() else { return };
            let names: Vec<String> = core.proj.as_ref().and_then(|p| p.dev(&ed.dev)).and_then(|d| d.hmi()).map(|h| h.screens.iter().flat_map(|s| s.items.iter().map(|i| i.name.clone())).collect()).unwrap_or_default();
            let mut names = names;
            let mut new = vec![];
            for mut it in items { it.id = model::uid(); it.x += 20.0; it.y += 20.0; it.name = model::unique_name(&names, &it.name); names.push(it.name.clone()); new.push(it); }
            ed.hsel = new.iter().map(|i| i.id.clone()).collect();
            core.clip = Some(Clip::HmiItems(new.clone()));
            if let Some(s) = screen_mut(core, ed) { s.items.extend(new); }
            core.mark("Paste");
        }
        "front" | "back" => {
            let sel = ed.hsel.clone();
            if let Some(s) = screen_mut(core, ed) {
                let (picked, rest): (Vec<Item>, Vec<Item>) = s.items.drain(..).partition(|i| sel.contains(&i.id));
                s.items = if c == "front" { rest.into_iter().chain(picked).collect() } else { picked.into_iter().chain(rest).collect() };
            }
            core.mark("Order");
        }
        _ => {}
    }
}

pub fn show(ed: &mut Ed, core: &mut Core, ui: &mut Ui, _tc: &mut TcState) {
    let Some(dev) = core.proj.as_ref().and_then(|p| p.dev(&ed.dev)).cloned() else { return };
    let h = dev.hmi().unwrap().clone();
    // toolbar
    egui::Frame::new().fill(Color32::from_rgb(0xf4, 0xf6, 0xf8)).inner_margin(egui::Margin::symmetric(6, 2)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            if theme::icon_btn(ui, "grid", "Show/snap to grid", ed.grid).clicked() { ed.grid = !ed.grid; }
            if theme::icon_btn(ui, "front", "Bring to front", false).clicked() { cmd(ed, core, "front"); }
            if theme::icon_btn(ui, "back", "Send to back", false).clicked() { cmd(ed, core, "back"); }
            if theme::icon_btn(ui, "del", "Delete", false).clicked() { cmd(ed, core, "delete"); }
            theme::sep(ui);
            ui.label("Zoom");
            egui::ComboBox::from_id_salt(("zoom", ed.id)).width(70.0).selected_text(format!("{}%", (ed.zoom * 100.0) as i32)).show_ui(ui, |ui| {
                for z in [0.5f32, 0.75, 1.0, 1.25, 1.5] { if ui.selectable_label((ed.zoom - z).abs() < 0.01, format!("{}%", (z * 100.0) as i32)).clicked() { ed.zoom = z; } }
            });
            theme::sep(ui);
            if theme::icon_btn(ui, "simstart", "Start runtime simulation", false).clicked() { core.act(Action::SimStart(Some(ed.dev.clone()))); }
            theme::hint(ui, "Drag objects from the Toolbox task card onto the screen.");
        });
    });
    let Some(scr) = screen(core, ed).cloned() else { return };
    let z = ed.zoom;
    let mut drop: Option<(Drag, Pos2)> = None;
    let mut ctx_open = false;
    egui::ScrollArea::both().id_salt(("scr", ed.id)).auto_shrink([false, false]).show(ui, |ui| {
        let size = Vec2::new(h.w as f32 * z + 120.0, h.h as f32 * z + 150.0);
        let (area, _) = ui.allocate_exact_size(size.max(ui.available_size()), Sense::hover());
        ui.painter().rect_filled(area, 0, Color32::from_rgb(0xc9, 0xd2, 0xdb));
        let (_, disp) = hmi_draw::bezel(ui.painter(), area.min + Vec2::new(30.0, 30.0), h.w as f32, h.h as f32, z, h.keys as u32, &dev.model);
        let p = ui.painter().with_clip_rect(disp);
        p.rect_filled(disp, 0, theme::hex(&scr.bg));
        if ed.grid {
            let step = 10.0 * z;
            let mut x = disp.left();
            while x < disp.right() { let mut y = disp.top(); while y < disp.bottom() { p.circle_filled(Pos2::new(x, y), 0.6, Color32::from_black_alpha(45)); y += step; } x += step; }
        }
        let to_screen = |it: &Item| Rect::from_min_size(disp.min + Vec2::new(it.x as f32, it.y as f32) * z, Vec2::new(it.w as f32, it.h.max(1.0) as f32) * z);
        for it in &scr.items { hmi_draw::paint(&p, to_screen(it), z, it, &Look::default()); }
        // selection
        let single = ed.hsel.len() == 1;
        let mut handles: Vec<(u8, Rect)> = vec![];
        for it in scr.items.iter().filter(|i| ed.hsel.contains(&i.id)) {
            let r = to_screen(it).expand(1.0);
            ui.painter().rect_stroke(r, 0, Stroke::new(1.0, Color32::from_rgb(0x2c, 0x74, 0xc9)), StrokeKind::Outside);
            if single {
                for (k, (hx, hy)) in [(0.0, 0.0), (0.5, 0.0), (1.0, 0.0), (0.0, 0.5), (1.0, 0.5), (0.0, 1.0), (0.5, 1.0), (1.0, 1.0)].iter().enumerate() {
                    let c = Pos2::new(r.left() + r.width() * hx, r.top() + r.height() * hy);
                    let hr = Rect::from_center_size(c, Vec2::splat(8.0));
                    ui.painter().rect(hr, 0, Color32::WHITE, Stroke::new(1.0, Color32::from_rgb(0x2c, 0x74, 0xc9)), StrokeKind::Inside);
                    handles.push((k as u8, hr));
                }
            }
        }
        let resp = ui.interact(disp, ui.scope_id().with(("canvas", ed.id)), Sense::click_and_drag());
        let pointer = resp.interact_pointer_pos().or(ui.ctx().pointer_hover_pos());
        let item_at = |pp: Pos2| scr.items.iter().rev().find(|it| to_screen(it).expand(2.0).contains(pp)).map(|i| i.id.clone());
        let shift = ui.input(|i| i.modifiers.shift || i.modifiers.command);
        if resp.drag_started() {
            if let Some(pp) = pointer {
                if let Some((k, _)) = handles.iter().find(|(_, r)| r.contains(pp)) {
                    let it = scr.items.iter().find(|i| i.id == ed.hsel[0]).unwrap();
                    ed.sdrag = Some(ScreenDrag { kind: 2, start: pp, orig: vec![(it.id.clone(), it.x, it.y, it.w, it.h)], handle: *k, moved: false });
                } else if let Some(id) = item_at(pp) {
                    if !ed.hsel.contains(&id) { ed.hsel = vec![id.clone()]; }
                    let orig = scr.items.iter().filter(|i| ed.hsel.contains(&i.id)).map(|i| (i.id.clone(), i.x, i.y, i.w, i.h)).collect();
                    ed.sdrag = Some(ScreenDrag { kind: 1, start: pp, orig, handle: 0, moved: false });
                }
            }
        }
        if resp.dragged() {
            if let (Some(d), Some(pp)) = (ed.sdrag.clone(), pointer) {
                let dv = (pp - d.start) / z;
                let (dx, dy) = (dv.x as f64, dv.y as f64);
                let grid = ed.grid;
                let sn = |v: f64| if grid { (v / 5.0).round() * 5.0 } else { v.round() };
                if let Some(s) = screen_mut(core, ed) {
                    for (id, x, y, w, hh) in &d.orig {
                        let Some(it) = s.items.iter_mut().find(|i| &i.id == id) else { continue };
                        if d.kind == 1 { it.x = sn(x + dx); it.y = sn(y + dy); }
                        else {
                            let hk = d.handle;
                            let (l, t, r, b) = (matches!(hk, 0 | 3 | 5), matches!(hk, 0 | 1 | 2), matches!(hk, 2 | 4 | 7), matches!(hk, 5 | 6 | 7));
                            if r { it.w = sn(w + dx).max(4.0); }
                            if b { it.h = sn(hh + dy).max(if it.ty == "line" { 1.0 } else { 4.0 }); }
                            if l { let nw = sn(w - dx).max(4.0); it.x = x + w - nw; it.w = nw; }
                            if t { let nh = sn(hh - dy).max(4.0); it.y = y + hh - nh; it.h = nh; }
                        }
                    }
                }
                if let Some(sd) = ed.sdrag.as_mut() { sd.moved = true; }
            }
        }
        if resp.drag_stopped() { if ed.sdrag.take().map(|d| d.moved).unwrap_or(false) { core.mark("Move"); } }
        if resp.clicked() {
            match pointer.and_then(item_at) {
                Some(id) => {
                    if shift { if let Some(i) = ed.hsel.iter().position(|x| *x == id) { ed.hsel.remove(i); } else { ed.hsel.push(id.clone()); } } else { ed.hsel = vec![id.clone()]; }
                    core.sel = if ed.hsel.len() == 1 { Sel::Item(ed.dev.clone(), ed.obj.clone(), ed.hsel[0].clone()) } else { Sel::Items(ed.hsel.len()) };
                    core.insp_tab = crate::app::InspTab::Properties;
                }
                None => { ed.hsel.clear(); core.sel = Sel::Screen(ed.dev.clone(), ed.obj.clone()); }
            }
        }
        if resp.secondary_clicked() {
            if let Some(id) = pointer.and_then(item_at) { if !ed.hsel.contains(&id) { ed.hsel = vec![id.clone()]; core.sel = Sel::Item(ed.dev.clone(), ed.obj.clone(), id); } }
        }
        resp.context_menu(|ui| {
            ctx_open = true;
            for (label, c) in [("Copy", "copy"), ("Cut", "cut"), ("Paste", "paste"), ("Delete", "delete"), ("Bring to front", "front"), ("Send to back", "back")] {
                if ui.button(label).clicked() { cmd(ed, core, c); ui.close(); }
            }
        });
        // drop from toolbox
        if let Some(payload) = egui::DragAndDrop::payload::<Drag>(ui.ctx()) {
            if let Some(pp) = ui.ctx().pointer_hover_pos() {
                if disp.contains(pp) {
                    ui.painter().rect_stroke(disp, 0, Stroke::new(2.0, Color32::from_rgb(0xf5, 0xa6, 0x23)), StrokeKind::Outside);
                    if ui.input(|i| i.pointer.any_released()) {
                        if let Drag::Hmi(..) = payload.as_ref() { drop = Some(((*payload).clone(), Pos2::new((pp.x - disp.left()) / z, (pp.y - disp.top()) / z))); egui::DragAndDrop::clear_payload(ui.ctx()); }
                    }
                }
            }
        }
    });
    if let Some((Drag::Hmi(ty, shape), at)) = drop { add_item(ed, core, &ty, shape.as_deref(), Some(at)); }
    // keyboard
    if !ctx_open && core.dialogs.is_empty() && !ui.ctx().memory(|m| m.focused().is_some()) && ui.ui_contains_pointer() {
        use egui::Key;
        let (ctrl, shift) = ui.input(|i| (i.modifiers.command, i.modifiers.shift));
        let k = |key: Key| ui.input(|i| i.key_pressed(key));
        if k(Key::Delete) { cmd(ed, core, "delete"); }
        for ev in ui.input(|i| i.events.clone()) { match ev { egui::Event::Copy => cmd(ed, core, "copy"), egui::Event::Cut => cmd(ed, core, "cut"), egui::Event::Paste(_) => cmd(ed, core, "paste"), _ => {} } }
        if ctrl && k(Key::C) { cmd(ed, core, "copy"); }
        if ctrl && k(Key::V) { cmd(ed, core, "paste"); }
        let step = if shift { 10.0 } else { 1.0 };
        let mut dv = (0.0, 0.0);
        if k(Key::ArrowLeft) { dv.0 = -step; } if k(Key::ArrowRight) { dv.0 = step; } if k(Key::ArrowUp) { dv.1 = -step; } if k(Key::ArrowDown) { dv.1 = step; }
        if dv != (0.0, 0.0) && !ed.hsel.is_empty() {
            let sel = ed.hsel.clone();
            if let Some(s) = screen_mut(core, ed) { for it in s.items.iter_mut().filter(|i| sel.contains(&i.id)) { it.x += dv.0; it.y += dv.1; } }
            core.mark("Nudge");
        }
    }
    let _ = ui::drag_tip;
}

/* ---------------- HMI tag field with autocomplete & binding ---------------- */

/// Tag input for HMI objects. Typing a PLC tag creates a connected HMI tag. Returns true if `target` changed.
pub fn hmi_tag_field(ui: &mut Ui, core: &mut Core, dev: &str, target: &mut String, id: impl std::hash::Hash + std::fmt::Debug) -> bool {
    let eid = egui::Id::unique(("htf", id));
    let mut text: String = ui.data(|d| d.get_temp(eid)).unwrap_or_else(|| target.clone());
    let r = ui.add(egui::TextEdit::singleline(&mut text).id(eid.with("te")).hint_text("<none>").desired_width(220.0));
    let mut commit: Option<String> = None;
    if r.has_focus() {
        let list = core.proj.as_ref().and_then(|p| p.dev(dev).map(|d| hmi::tag_pick_list(p, d))).unwrap_or_default();
        let q = text.trim().to_lowercase();
        let items: Vec<&hmi::PickItem> = list.iter().filter(|it| q.is_empty() || it.v.to_lowercase().contains(&q)).take(40).collect();
        if !items.is_empty() {
            egui::Area::new(eid.with("ac")).order(egui::Order::Foreground).fixed_pos(r.rect.left_bottom() + Vec2::new(0.0, 1.0)).show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                        for it in items { ui.horizontal(|ui| { if ui.selectable_label(false, &it.v).clicked() { commit = Some(it.v.clone()); } ui.label(RichText::new(&it.t).size(11.0).color(theme::MUTED)); }); }
                    });
                });
            });
        }
        ui.data_mut(|d| d.insert_temp(eid, text.clone()));
    } else {
        ui.data_mut(|d| d.remove::<String>(eid));
    }
    if r.lost_focus() && commit.is_none() && text != *target { commit = Some(text.clone()); }
    if let Some(c) = commit {
        ui.data_mut(|d| d.remove::<String>(eid));
        let res = hmi::bind_tag(core.proj.as_mut().unwrap(), dev, &c);
        match res {
            Ok(n) => { let n = n.unwrap_or_default(); if n != *target { *target = n.clone(); if !c.trim().eq_ignore_ascii_case(&n) && !n.is_empty() { core.status(format!("HMI tag \"{n}\" connected to PLC tag."), MsgType::Info); } return true; } }
            Err(e) => core.alert(e),
        }
        r.surrender_focus();
    }
    false
}

/* ---------------- inspector pages ---------------- */

pub fn screen_props(core: &mut Core, ui: &mut Ui, dev: &str, sid: &str) {
    let Some(h) = core.proj.as_ref().and_then(|p| p.dev(dev)).and_then(|d| d.hmi()) else { return };
    let start = h.start_screen.as_deref() == Some(sid);
    let Some(mut s) = h.screens.iter().find(|x| x.id == sid).cloned() else { return };
    let orig = serde_json::to_string(&s).unwrap_or_default();
    let mut make_start = false;
    ui.add_space(4.0);
    ui.label(RichText::new("General").strong().color(theme::TEAL));
    theme::form_row(ui, "Name", |ui| ui.text_edit_singleline(&mut s.name));
    theme::form_row(ui, "Number", |ui| { let mut n = s.number as i64; if ui.add(egui::DragValue::new(&mut n).range(1..=999)).changed() { s.number = n as f64; } });
    theme::form_row(ui, "Background color", |ui| theme::color_edit(ui, &mut s.bg));
    theme::form_row(ui, "Start screen", |ui| { let mut b = start; if ui.checkbox(&mut b, "").changed() && b { make_start = true; } });
    if serde_json::to_string(&s).unwrap_or_default() != orig || make_start {
        if let Some(hm) = core.proj.as_mut().and_then(|p| p.dev_mut(dev)).and_then(|d| d.hmi_mut()) {
            if make_start { hm.start_screen = Some(sid.into()); }
            if let Some(x) = hm.screens.iter_mut().find(|x| x.id == sid) { *x = s; }
        }
        core.mark("Screen");
    }
}

pub fn item_props(core: &mut Core, ui: &mut Ui, dev: &str, sid: &str, iid: &str) {
    let Some(h) = core.proj.as_ref().and_then(|p| p.dev(dev)).and_then(|d| d.hmi()).cloned() else { return };
    let Some(orig) = h.screens.iter().find(|x| x.id == sid).and_then(|s| s.items.iter().find(|i| i.id == iid)).cloned() else { return };
    let mut it = orig.clone();
    ui.add_space(2.0);
    if let Some(i) = theme::tabs(ui, &["Properties", "Animations", "Events"], core.insp_sub.min(2)) { core.insp_sub = i; core.insp_group = 0; }
    let sub = core.insp_sub.min(2);
    let groups: Vec<&str> = match sub { 0 => vec!["General", "Appearance", "Layout"], 1 => vec!["Appearance", "Visibility"], _ => vec!["Click", "Press", "Release"] };
    let g = core.insp_group.min(groups.len() - 1);
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(170.0);
            for (i, n) in groups.iter().enumerate() { if ui.add_sized([166.0, 22.0], egui::Button::selectable(i == g, *n)).clicked() { core.insp_group = i; } }
        });
        ui.separator();
        ui.vertical(|ui| {
            ui.label(RichText::new(groups[g]).strong().color(theme::TEAL));
            ui.separator();
            match (sub, g) {
                (0, 0) => general(core, ui, dev, &mut it, &h),
                (0, 1) => appearance(ui, &mut it),
                (0, _) => {
                    for (label, v) in [("Position X", &mut it.x), ("Position Y", &mut it.y), ("Width", &mut it.w), ("Height", &mut it.h)] { theme::form_row(ui, label, |ui| ui.add(egui::DragValue::new(v).range(0.0..=4000.0))); }
                }
                (1, 0) => anim_appearance(core, ui, dev, &mut it),
                (1, _) => anim_visibility(core, ui, dev, &mut it),
                (_, k) => events(core, ui, dev, &mut it, &h, ["click", "press", "release"][k]),
            }
        });
    });
    if serde_json::to_string(&it).unwrap_or_default() != serde_json::to_string(&orig).unwrap_or_default() {
        if let Some(x) = core.proj.as_mut().and_then(|p| p.dev_mut(dev)).and_then(|d| d.hmi_mut()).and_then(|hm| hm.screens.iter_mut().find(|x| x.id == sid)).and_then(|s| s.items.iter_mut().find(|i| i.id == iid)) { *x = it; }
        core.mark("Property");
    }
}

fn s_row(ui: &mut Ui, it: &mut Item, label: &str, key: &str, multi: bool) {
    let mut v = it.ps(key);
    theme::form_row(ui, label, |ui| { let r = if multi { ui.add(egui::TextEdit::multiline(&mut v).desired_rows(3).desired_width(260.0)) } else { ui.add(egui::TextEdit::singleline(&mut v).desired_width(220.0)) }; if r.changed() { it.set_s(key, &v); } });
}
fn f_row(ui: &mut Ui, it: &mut Item, label: &str, key: &str) {
    let mut v = it.pf(key);
    theme::form_row(ui, label, |ui| { if ui.add(egui::DragValue::new(&mut v).speed(0.5)).changed() { it.set_f(key, v); } });
}
fn combo_row(ui: &mut Ui, it: &mut Item, label: &str, key: &str, opts: &[(&str, &str)]) {
    let cur = it.ps(key);
    theme::form_row(ui, label, |ui| {
        egui::ComboBox::from_id_salt(("cmb", key, &it.id)).width(160.0).selected_text(opts.iter().find(|o| o.0 == cur).map(|o| o.1).unwrap_or(cur.as_str()).to_string()).show_ui(ui, |ui| {
            for (k, l) in opts { if ui.selectable_label(cur == *k, *l).clicked() { it.set_s(key, k); } }
        });
    });
}

fn general(core: &mut Core, ui: &mut Ui, dev: &str, it: &mut Item, _h: &model::Hmi) {
    theme::form_row(ui, "Name", |ui| ui.text_edit_singleline(&mut it.name));
    theme::form_row(ui, "Type", |ui| ui.label(hmi::type_def(&it.ty).name));
    if hmi::TAG_ITEMS.contains(&it.ty.as_str()) {
        let mut t = it.ps("tag");
        theme::form_row(ui, "Process tag", |ui| { if hmi_tag_field(ui, core, dev, &mut t, ("ptag", &it.id)) { it.set_s("tag", &t); } });
    }
    match it.ty.as_str() {
        "iofield" => {
            combo_row(ui, it, "Mode", "mode", &[("io", "Input/output"), ("out", "Output"), ("in", "Input")]);
            combo_row(ui, it, "Display format", "fmt", &[("dec", "Decimal"), ("hex", "Hexadecimal"), ("bin", "Binary"), ("string", "String")]);
            f_row(ui, it, "Decimal places", "dec");
            s_row(ui, it, "Unit", "unit", false);
        }
        "symio" => { combo_row(ui, it, "Mode", "mode", &[("out", "Output"), ("io", "Input/output")]); s_row(ui, it, "Text list (value=text per line)", "list", true); }
        "switch" => { s_row(ui, it, "Text ON", "on", false); s_row(ui, it, "Text OFF", "off", false); }
        "bar" => { f_row(ui, it, "Minimum", "min"); f_row(ui, it, "Maximum", "max"); combo_row(ui, it, "Direction", "dir", &[("up", "Bottom to top"), ("right", "Left to right")]); }
        "gauge" => { f_row(ui, it, "Minimum", "min"); f_row(ui, it, "Maximum", "max"); s_row(ui, it, "Unit", "unit", false); s_row(ui, it, "Title", "title", false); }
        "slider" => { f_row(ui, it, "Minimum", "min"); f_row(ui, it, "Maximum", "max"); }
        "trendview" => { s_row(ui, it, "Tags (comma separated HMI tags)", "tags", false); f_row(ui, it, "Minimum", "min"); f_row(ui, it, "Maximum", "max"); f_row(ui, it, "Time span (s)", "span"); }
        "text" | "button" => s_row(ui, it, "Text", "text", true),
        "graphic" => { let opts: Vec<(&str, &str)> = hmi::GRAPHICS.iter().map(|g| (*g, *g)).collect(); combo_row(ui, it, "Graphic", "shape", &opts); }
        _ => {}
    }
}

fn appearance(ui: &mut Ui, it: &mut Item) {
    let color = |ui: &mut Ui, it: &mut Item, label: &str, key: &str| { let mut v = it.ps(key); theme::form_row(ui, label, |ui| { if theme::color_edit(ui, &mut v) { it.set_s(key, &v); } }); };
    if it.p.contains_key("fill") { color(ui, it, "Background color", "fill"); }
    if it.p.contains_key("color") { let l = match it.ty.as_str() { "graphic" => "Color", "bar" => "Bar color", _ => "Text / line color" }; color(ui, it, l, "color"); }
    if it.p.contains_key("border") { color(ui, it, "Border color", "border"); f_row(ui, it, "Border width", "bw"); }
    if it.p.contains_key("radius") { f_row(ui, it, "Corner radius", "radius"); }
    if it.p.contains_key("size") { f_row(ui, it, "Font size", "size"); }
    if it.p.contains_key("bold") { let mut b = it.pb("bold"); theme::form_row(ui, "Bold", |ui| { if ui.checkbox(&mut b, "").changed() { it.set_b("bold", b); } }); }
    if it.p.contains_key("align") { combo_row(ui, it, "Alignment", "align", &[("left", "Left"), ("center", "Center"), ("right", "Right")]); }
    if it.p.contains_key("width") { f_row(ui, it, "Line width", "width"); }
    if it.p.is_empty() { theme::hint(ui, "No appearance properties."); }
}

fn anim_appearance(core: &mut Core, ui: &mut Ui, dev: &str, it: &mut Item) {
    let iid = it.id.clone();
    let a = it.anim.appearance.get_or_insert_with(Appearance::default);
    theme::form_row(ui, "Tag", |ui| { hmi_tag_field(ui, core, dev, &mut a.tag, ("atag", &iid)); });
    ui.add_space(4.0);
    let mut del = None;
    egui::Grid::new(("arows", &iid)).striped(true).num_columns(5).spacing([10.0, 3.0]).show(ui, |ui| {
        for h in ["Value / range", "Background", "Foreground", "Flashing", ""] { ui.label(RichText::new(h).strong()); }
        ui.end_row();
        for (i, r) in a.rows.iter_mut().enumerate() {
            ui.add(egui::TextEdit::singleline(&mut r.v).desired_width(80.0));
            if r.bg.is_empty() { r.bg = "#00ff00".into(); }
            theme::color_edit(ui, &mut r.bg);
            if r.fg.is_empty() { r.fg = "#000000".into(); }
            theme::color_edit(ui, &mut r.fg);
            ui.checkbox(&mut r.flash, "");
            if ui.add(egui::Button::new(RichText::new("\u{2715}").color(theme::RED)).frame(false)).clicked() { del = Some(i); }
            ui.end_row();
        }
    });
    if let Some(i) = del { a.rows.remove(i); }
    if ui.button("Add value").clicked() { let n = a.rows.len(); a.rows.push(ARow { v: n.to_string(), bg: if n > 0 { "#19c219".into() } else { "#8a949c".into() }, fg: String::new(), flash: false }); }
    theme::hint(ui, "Example \"lamp\": tag = Motor, value 0 \u{2192} grey, value 1 \u{2192} green. Bool tags use 0 and 1. Ranges: e.g. 10-20.");
    if a.tag.is_empty() && a.rows.is_empty() { it.anim.appearance = None; }
}

fn anim_visibility(core: &mut Core, ui: &mut Ui, dev: &str, it: &mut Item) {
    let iid = it.id.clone();
    let v = it.anim.visibility.get_or_insert_with(|| Visibility { tag: String::new(), min: 1.0, max: 1.0, hide: false });
    theme::form_row(ui, "Tag", |ui| { hmi_tag_field(ui, core, dev, &mut v.tag, ("vtag", &iid)); });
    theme::form_row(ui, "Range from", |ui| ui.add(egui::DragValue::new(&mut v.min)));
    theme::form_row(ui, "Range to", |ui| ui.add(egui::DragValue::new(&mut v.max)));
    theme::form_row(ui, "Within range", |ui| { ui.radio_value(&mut v.hide, false, "Visible"); ui.radio_value(&mut v.hide, true, "Invisible"); });
    if v.tag.is_empty() { it.anim.visibility = None; }
}

fn events(core: &mut Core, ui: &mut Ui, dev: &str, it: &mut Item, h: &model::Hmi, key: &str) {
    let iid = it.id.clone();
    let list = it.ev.get_mut(key);
    let mut del = None;
    egui::Grid::new(("evg", &iid, key)).striped(true).num_columns(4).spacing([10.0, 3.0]).show(ui, |ui| {
        for hh in ["Function", "Tag (input/output)", "Value / Screen", ""] { ui.label(RichText::new(hh).strong()); }
        ui.end_row();
        for (i, f) in list.iter_mut().enumerate() {
            egui::ComboBox::from_id_salt(("fn", &iid, key, i)).width(190.0).selected_text(f.func.clone()).show_ui(ui, |ui| { for n in hmi::FUNCS { if ui.selectable_label(f.func == *n, *n).clicked() { f.func = n.to_string(); } } });
            if hmi::func_has_tag(&f.func) { hmi_tag_field(ui, core, dev, &mut f.tag, ("evtag", &iid, key, i)); } else { ui.label("-"); }
            if hmi::func_has_value(&f.func) { ui.add(egui::TextEdit::singleline(&mut f.value).desired_width(90.0)); }
            else if hmi::func_has_screen(&f.func) {
                let cur = f.screen.clone();
                egui::ComboBox::from_id_salt(("scrsel", &iid, key, i)).width(120.0).selected_text(h.screens.iter().find(|s| s.id == cur).map(|s| s.name.clone()).unwrap_or("<select>".into())).show_ui(ui, |ui| { for s in &h.screens { if ui.selectable_label(cur == s.id, &s.name).clicked() { f.screen = s.id.clone(); } } });
            } else { ui.label("-"); }
            if ui.add(egui::Button::new(RichText::new("\u{2715}").color(theme::RED)).frame(false)).clicked() { del = Some(i); }
            ui.end_row();
        }
        let mut add = String::new();
        egui::ComboBox::from_id_salt(("addfn", &iid, key)).width(190.0).selected_text("<Add function>").show_ui(ui, |ui| { for n in hmi::FUNCS { if ui.selectable_label(false, *n).clicked() { add = n.to_string(); } } });
        if !add.is_empty() { list.push(FnCall { func: add, ..Default::default() }); }
        ui.end_row();
    });
    if let Some(i) = del { list.remove(i); }
    ui.add_space(6.0);
    theme::hint(ui, match key {
        "press" => "Tip: for a momentary push button use \"SetBitWhileKeyPressed\" on Press - the bit is reset automatically on release.",
        "click" => "Click = press and release on the object. Use ActivateScreen for navigation buttons.",
        _ => "Release is executed when the button is released.",
    });
    let _ = (Align2::LEFT_CENTER, FontId::default(), Rect::NOTHING);
}
