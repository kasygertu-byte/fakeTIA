//! User interface (egui).

pub mod dialogs;
pub mod ed_dev;
pub mod ed_lad;
pub mod ed_scl;
pub mod ed_screen;
pub mod ed_tables;
pub mod hmi_draw;
pub mod hmi_rt;
pub mod icons;
pub mod inspector;
pub mod lad_view;
pub mod plcsim;
pub mod portal;
pub mod shell;
pub mod taskcards;
pub mod theme;
pub mod tree;

/// Drag & drop payloads between panels.
#[derive(Clone, Debug)]
pub enum Drag {
    /// LAD instruction from the Instructions task card
    Instr(String),
    /// Operand text (tag from the details view)
    Operand(String),
    /// Block from the project tree (device id, block id)
    Block(String, String),
    /// HMI object from the toolbox (type, graphic shape)
    Hmi(String, Option<String>),
}

/// Small label following the pointer while dragging.
pub fn drag_tip(ctx: &egui::Context, text: &str) {
    if let Some(p) = ctx.pointer_latest_pos() {
        egui::Area::new(egui::Id::unique("drag_tip")).order(egui::Order::Tooltip).fixed_pos(p + egui::vec2(14.0, 10.0)).interactable(false).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| { ui.label(text); });
        });
    }
}

/// Place a widget at `rect` without moving the parent's layout cursor (unlike `Ui::put`).
pub fn place(ui: &mut egui::Ui, rect: egui::Rect, w: impl egui::Widget) -> egui::Response {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.add_sized(rect.size(), w)
}
