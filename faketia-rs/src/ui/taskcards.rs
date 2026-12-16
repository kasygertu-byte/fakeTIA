//! Task cards on the right: Instructions, Testing, Tasks, Libraries, Toolbox.

use std::collections::HashSet;

use egui::{epaint::TextShape, Align2, Color32, FontId, Rect, RichText, Sense, Stroke, Ui, Vec2};

use crate::app::{Action, App, EdKind};
use crate::lad;
use crate::ui::{self, icons, theme, Drag};

pub struct TcState { pub open: HashSet<String>, pub find: String }
impl Default for TcState {
    fn default() -> Self {
        let mut open = HashSet::new();
        for k in ["fav", "basic", "Basic objects", "Elements", "Controls", "Graphics", "find", "cpu"] { open.insert(k.to_string()); }
        TcState { open, find: String::new() }
    }
}

pub fn cards_for(k: EdKind) -> &'static [&'static str] {
    match k {
        EdKind::Lad | EdKind::Scl => &["instructions", "testing", "tasks", "libraries"],
        EdKind::Screen => &["toolbox", "tasks", "libraries"],
        _ => &["tasks", "libraries"],
    }
}
fn title(k: &str) -> &'static str {
    match k { "instructions" => "Instructions", "testing" => "Testing", "libraries" => "Libraries", "toolbox" => "Toolbox", _ => "Tasks" }
}

pub fn vtabs(app: &mut App, ui: &mut Ui) {
    let cards = app.active_ed().map(|e| cards_for(e.kind)).unwrap_or(&["tasks", "libraries"]);
    if !cards.contains(&app.tc.as_str()) { app.tc = cards[0].into(); }
    let mut y = ui.max_rect().top() + 4.0;
    let x = ui.max_rect().left();
    for c in cards {
        let t = title(c);
        let galley = ui.painter().layout_no_wrap(t.to_string(), FontId::proportional(13.0), theme::text());
        let h = galley.size().x + 20.0;
        let r = Rect::from_min_size(egui::pos2(x, y), Vec2::new(26.0, h));
        let resp = ui.interact(r, ui.scope_id().with(("vt", c)), Sense::click());
        let on = app.tc == *c;
        ui.painter().rect_filled(r, 0, if on { theme::content() } else if resp.hovered() { theme::hover() } else { theme::head() });
        ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, theme::line()));
        let pos = egui::pos2(r.left() + 6.0 + galley.size().y * 0.0 + 14.0, r.top() + 10.0);
        ui.painter().add(TextShape::new(pos, galley, theme::text()).with_angle(std::f32::consts::FRAC_PI_2));
        if resp.clicked() { app.tc = c.to_string(); }
        y += h;
    }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let card = app.tc.clone();
    theme::title_bar(ui, title(&card), false);
    egui::ScrollArea::vertical().id_salt(("tc", &card)).auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        match card.as_str() {
            "instructions" => instructions(app, ui),
            "testing" => testing(app, ui),
            "toolbox" => toolbox(app, ui),
            "libraries" => { ui.add_space(8.0); theme::hint(ui, "  Libraries are not available in this practice simulator.\n  Use copy and paste of networks to reuse logic."); }
            _ => tasks(app, ui),
        }
    });
}

fn pane(app: &mut App, ui: &mut Ui, key: &str, label: &str) -> bool {
    let open = app.tc_state.open.contains(key);
    if theme::pane_head(ui, label, open) { if open { app.tc_state.open.remove(key); } else { app.tc_state.open.insert(key.to_string()); } }
    app.tc_state.open.contains(key)
}

fn instr_icon(k: &str) -> &'static str {
    match lad::spec(k).cls { lad::Cls::Contact => if k == "NC" { "lad-nc" } else { "lad-no" }, lad::Cls::Coil => "lad-coil", _ => "lad-box" }
}

fn instructions(app: &mut App, ui: &mut Ui) {
    let Some(ed) = app.active_ed() else { return };
    let scl = ed.kind == EdKind::Scl;
    if !matches!(ed.kind, EdKind::Lad | EdKind::Scl) { theme::hint(ui, "Open a program block (e.g. Main [OB1]) to use instructions."); return; }
    if !scl && pane(app, ui, "fav", "Favorites") {
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            for (k, ic, tip) in [("NO", "lad-no", "Normally open contact (Shift+F2)"), ("NC", "lad-nc", "Normally closed contact (Shift+F3)"), ("COIL", "lad-coil", "Assignment (Shift+F7)"), ("EMPTY", "lad-box", "Empty box (Shift+F5)")] {
                let r = theme::icon_btn(ui, ic, tip, false).interact(Sense::click_and_drag());
                if r.clicked() { app.core.act(Action::InsertInstr(k.into())); }
                if r.drag_started() { r.dnd_set_drag_payload(Drag::Instr(k.into())); }
                if r.dragged() { ui::drag_tip(ui.ctx(), lad::spec(k).name); }
            }
            if theme::icon_btn(ui, "lad-open", "Open branch (Shift+F8)", false).clicked() { app.core.act(Action::EdCmd("openBranch".into())); }
            if theme::icon_btn(ui, "lad-close", "Close branch (Shift+F9)", false).clicked() { app.core.act(Action::EdCmd("closeBranch".into())); }
        });
        ui.add_space(4.0);
    }
    if pane(app, ui, "basic", "Basic instructions") {
        for (cat, items) in lad::CATEGORIES {
            if scl && *cat == "General" { continue; }
            let key = format!("cat:{cat}");
            let open = app.tc_state.open.contains(&key);
            let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::click());
            if resp.hovered() { ui.painter().rect_filled(r, 0, theme::hover()); }
            ui.painter().text(r.left_center() + Vec2::new(10.0, 0.0), Align2::LEFT_CENTER, if open { "\u{25E2}" } else { "\u{25B7}" }, FontId::proportional(9.0), theme::muted());
            icons::paint(ui.painter(), Rect::from_min_size(r.min + Vec2::new(22.0, 2.0), Vec2::splat(16.0)), "folder");
            ui.painter().text(r.left_center() + Vec2::new(44.0, 0.0), Align2::LEFT_CENTER, *cat, FontId::proportional(13.0), theme::text());
            if resp.clicked() { if open { app.tc_state.open.remove(&key); } else { app.tc_state.open.insert(key.clone()); } }
            if !open { continue; }
            for k in items.iter() {
                let sp = lad::spec(k);
                let (main, desc) = match sp.cls { lad::Cls::Box | lad::Cls::Cmp => (if sp.cls == lad::Cls::Cmp { sp.name } else { k }, sp.desc), _ => (sp.short, sp.name) };
                let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::click_and_drag());
                if resp.hovered() { ui.painter().rect_filled(r, 0, theme::hover()); }
                icons::paint(ui.painter(), Rect::from_min_size(r.min + Vec2::new(30.0, 2.0), Vec2::splat(16.0)), instr_icon(k));
                ui.painter().text(r.left_center() + Vec2::new(52.0, 0.0), Align2::LEFT_CENTER, main, FontId::proportional(13.0), theme::text());
                ui.painter().text(r.left_center() + Vec2::new(130.0, 0.0), Align2::LEFT_CENTER, desc, FontId::proportional(12.0), theme::muted());
                let resp = resp.on_hover_text(if sp.desc.is_empty() { sp.name } else { sp.desc });
                if resp.double_clicked() { app.core.act(Action::InsertInstr(k.to_string())); }
                if resp.drag_started() { resp.dnd_set_drag_payload(Drag::Instr(k.to_string())); }
                if resp.dragged() { ui::drag_tip(ui.ctx(), main); }
            }
        }
    }
    let _ = pane(app, ui, "ext", "Extended instructions");
    if app.tc_state.open.contains("ext") { theme::hint(ui, "  Not available in this simulator."); }
    ui.add_space(6.0);
    theme::hint(ui, if scl { "  Double-click an instruction to insert a template at the cursor." } else { "  Drag an instruction onto the rung or double-click it to insert it after the selection." });
}

fn testing(app: &mut App, ui: &mut Ui) {
    let Some(d) = app.cur_plc() else { return };
    if pane(app, ui, "cpu", "CPU operator panel") {
        let name = app.core.proj.as_ref().and_then(|p| p.dev(&d)).map(|x| x.name.clone()).unwrap_or_default();
        ui.add_space(4.0);
        match app.core.sims.get_mut(&d) {
            Some(s) => {
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        led(ui, "RUN / STOP", if s.state == crate::plc::Mode::Run { theme::green() } else { theme::orange() });
                        led(ui, "ERROR", if s.error { theme::red() } else { Color32::from_rgb(0x55, 0x5e, 0x66) });
                        led(ui, "MAINT", Color32::from_rgb(0x55, 0x5e, 0x66));
                    });
                    ui.add_space(20.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&name).strong());
                        if ui.add_enabled(s.state != crate::plc::Mode::Run, egui::Button::new("RUN").min_size(Vec2::new(70.0, 22.0))).clicked() { s.set_mode(true, false); }
                        if ui.add_enabled(s.state == crate::plc::Mode::Run, egui::Button::new("STOP").min_size(Vec2::new(70.0, 22.0))).clicked() { s.set_mode(false, false); }
                        if ui.add(egui::Button::new("MRES").min_size(Vec2::new(70.0, 22.0))).clicked() { app.core.dialogs.push(ui::dialogs::Dialog::confirm("MRES", "Perform a memory reset (MRES)? The program will be deleted from the simulated CPU.", "MRES", ui::dialogs::ConfirmAct::Mres(d.clone()))); }
                    });
                });
            }
            None => { theme::hint(ui, &format!("  {name} is not simulated. Start the simulation to use the operator panel.")); }
        }
    }
    if pane(app, ui, "callenv", "Call environment") { theme::hint(ui, "  Monitoring uses the first call of the block in each cycle."); }
}
fn led(ui: &mut Ui, label: &str, c: Color32) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::new(18.0, 10.0), Sense::hover());
        ui.painter().rect_filled(r, 2, c);
        ui.label(label);
    });
}

fn tasks(app: &mut App, ui: &mut Ui) {
    if pane(app, ui, "find", "Find and replace") {
        ui.add_space(4.0);
        ui.horizontal(|ui| { ui.add_space(6.0); ui.add(egui::TextEdit::singleline(&mut app.tc_state.find).hint_text("Find tag / block / text...").desired_width(ui.available_width() - 10.0)); });
        let q = app.tc_state.find.trim().to_lowercase();
        if q.len() >= 2 {
            let Some(p) = &app.core.proj else { return };
            let mut hits: Vec<(String, String, Action)> = vec![];
            for d in &p.devices {
                if let Some(plc) = d.plc() {
                    for t in &plc.tag_tables { for g in &t.tags { if g.name.to_lowercase().contains(&q) || g.addr.to_lowercase().contains(&q) { hits.push(("tags".into(), format!("{} ({} {})", g.name, g.ty, g.addr), Action::OpenEditor { kind: EdKind::Tags, dev: d.id.clone(), obj: t.id.clone(), net: None, line: None })); } } }
                    for b in &plc.blocks {
                        if b.name.to_lowercase().contains(&q) { hits.push((b.ty.to_lowercase(), b.label(), Action::OpenBlock { dev: d.id.clone(), blk: b.id.clone(), net: None, line: None })); }
                        for (ni, n) in b.networks.iter().enumerate() {
                            if lad::elems(&n.rung).iter().any(|e| e.ops.values().any(|v| v.to_lowercase().contains(&q))) || n.title.to_lowercase().contains(&q) {
                                hits.push(("lad-net".into(), format!("{} > Network {}", b.label(), ni + 1), Action::OpenBlock { dev: d.id.clone(), blk: b.id.clone(), net: Some(n.id.clone()), line: None }));
                            }
                        }
                        for (li, l) in b.scl.lines().enumerate() { if l.to_lowercase().contains(&q) { hits.push(("page".into(), format!("{} > line {}", b.label(), li + 1), Action::OpenBlock { dev: d.id.clone(), blk: b.id.clone(), net: None, line: Some(li + 1) })); } }
                    }
                }
                if let Some(h) = d.hmi() {
                    for s in &h.screens { for it in &s.items { if it.name.to_lowercase().contains(&q) || it.ps("tag").to_lowercase().contains(&q) { hits.push(("screen".into(), format!("{} > {}", s.name, it.name), Action::OpenEditor { kind: EdKind::Screen, dev: d.id.clone(), obj: s.id.clone(), net: None, line: None })); } } }
                }
            }
            ui.add_space(4.0);
            theme::hint(ui, &format!("  {} result(s)", hits.len()));
            for (ic, label, a) in hits.into_iter().take(200) {
                let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::click());
                if resp.hovered() { ui.painter().rect_filled(r, 0, theme::hover()); }
                icons::paint(ui.painter(), Rect::from_min_size(r.min + Vec2::new(8.0, 2.0), Vec2::splat(16.0)), &ic);
                ui.painter().text(r.left_center() + Vec2::new(30.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(12.5), theme::text());
                if resp.clicked() { app.core.act(a); }
            }
        }
    }
    if pane(app, ui, "lang", "Languages & resources") { theme::hint(ui, "  Editing language: English"); }
}

fn toolbox(app: &mut App, ui: &mut Ui) {
    let Some(ed) = app.active_ed() else { return };
    if ed.kind != EdKind::Screen { theme::hint(ui, "Open an HMI screen to use the toolbox."); return; }
    let basic = app.core.proj.as_ref().and_then(|p| p.dev(&ed.dev)).map(crate::hmi::is_basic).unwrap_or(false);
    let types = crate::hmi::types();
    for cat in ["Basic objects", "Elements", "Controls"] {
        if !pane(app, ui, cat, cat) { continue; }
        for t in types.iter().filter(|t| t.cat == cat && !(t.comfort && basic)) {
            let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::click_and_drag());
            if resp.hovered() { ui.painter().rect_filled(r, 0, theme::hover()); }
            icons::paint(ui.painter(), Rect::from_min_size(r.min + Vec2::new(12.0, 3.0), Vec2::splat(16.0)), hmi_icon(t.key));
            ui.painter().text(r.left_center() + Vec2::new(36.0, 0.0), Align2::LEFT_CENTER, t.name, FontId::proportional(13.0), theme::text());
            let resp = resp.on_hover_text("Drag onto the screen or double-click");
            if resp.double_clicked() { app.core.act(Action::AddHmiItem(t.key.into(), None)); }
            if resp.drag_started() { resp.dnd_set_drag_payload(Drag::Hmi(t.key.into(), None)); }
            if resp.dragged() { ui::drag_tip(ui.ctx(), t.name); }
        }
    }
    if pane(app, ui, "Graphics", "Graphics") {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.add_space(6.0);
            for g in crate::hmi::GRAPHICS {
                let (r, resp) = ui.allocate_exact_size(Vec2::splat(58.0), Sense::click_and_drag());
                ui.painter().rect(r, 0, if resp.hovered() { theme::hover() } else { theme::content() }, Stroke::new(1.0, theme::line()), egui::StrokeKind::Inside);
                ui::hmi_draw::graphic(ui.painter(), r.shrink(6.0), g, Color32::from_rgb(0x9a, 0xa4, 0xad));
                let resp = resp.on_hover_text(*g);
                if resp.double_clicked() { app.core.act(Action::AddHmiItem("graphic".into(), Some(g.to_string()))); }
                if resp.drag_started() { resp.dnd_set_drag_payload(Drag::Hmi("graphic".into(), Some(g.to_string()))); }
                if resp.dragged() { ui::drag_tip(ui.ctx(), g); }
            }
        });
    }
    if basic { ui.add_space(6.0); theme::hint(ui, "  Basic Panels: Gauge and Slider are not available (Comfort panels only)."); }
}

pub fn hmi_icon(k: &str) -> &'static str {
    match k {
        "line" => "tb-line", "ellipse" => "tb-ellipse", "circle" => "tb-circle", "rect" => "tb-rect", "text" => "tb-text", "graphic" => "tb-graphic",
        "iofield" => "tb-io", "button" => "tb-button", "symio" => "tb-symio", "switch" => "tb-switch", "bar" => "tb-bar", "gauge" => "tb-gauge",
        "slider" => "tb-slider", "datetime" => "tb-date", "alarmview" => "tb-alarm", _ => "tb-trend",
    }
}
