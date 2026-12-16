//! Look & feel (TIA-like light theme) and small shared widgets.

use egui::{Align2, Color32, CornerRadius, FontId, Margin, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

pub const TEAL: Color32 = Color32::from_rgb(0x0d, 0x4a, 0x55);
pub const TEAL2: Color32 = Color32::from_rgb(0x1c, 0x9a, 0xa6);
pub const BG: Color32 = Color32::from_rgb(0xec, 0xf0, 0xf3);
pub const PANEL: Color32 = Color32::from_rgb(0xf7, 0xf9, 0xfa);
pub const HEAD: Color32 = Color32::from_rgb(0xdd, 0xe4, 0xea);
pub const HEAD2: Color32 = Color32::from_rgb(0xe8, 0xed, 0xf2);
pub const LINE: Color32 = Color32::from_rgb(0xc3, 0xcc, 0xd5);
pub const SEL: Color32 = Color32::from_rgb(0xcd, 0xe3, 0xf5);
pub const HOVER: Color32 = Color32::from_rgb(0xe3, 0xef, 0xf9);
pub const TEXT: Color32 = Color32::from_rgb(0x1d, 0x2a, 0x33);
pub const MUTED: Color32 = Color32::from_rgb(0x6b, 0x78, 0x84);
pub const ORANGE: Color32 = Color32::from_rgb(0xf5, 0xa6, 0x23);
pub const GREEN: Color32 = Color32::from_rgb(0x19, 0xa0, 0x19);
pub const RED: Color32 = Color32::from_rgb(0xc8, 0x20, 0x20);
pub const BLUE: Color32 = Color32::from_rgb(0x2c, 0x64, 0xa8);
pub const WARN: Color32 = Color32::from_rgb(0xd9, 0x8c, 0x00);

/// Use common Linux system fonts when available: Liberation Sans (UI text) and DejaVu Sans
/// (symbols such as \u{25B8} \u{2715}). Falls back to egui's built-in fonts.
fn load_fonts(ctx: &egui::Context) {
    use egui::{FontData, FontDefinitions, FontFamily};
    use std::sync::Arc;
    let mut fonts = FontDefinitions::default();
    let read = |paths: &[&str]| paths.iter().find_map(|p| std::fs::read(p).ok());
    let main = read(&["C:\\Windows\\Fonts\\arial.ttf", "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf", "/usr/share/fonts/liberation/LiberationSans-Regular.ttf", "/usr/share/fonts/liberation-sans/LiberationSans-Regular.ttf", "/usr/share/fonts/TTF/LiberationSans-Regular.ttf", "/usr/share/fonts/truetype/liberation2/LiberationSans-Regular.ttf"]);
    let sym = read(&["C:\\Windows\\Fonts\\seguisym.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/dejavu/DejaVuSans.ttf", "/usr/share/fonts/TTF/DejaVuSans.ttf", "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf"]);
    let mono = read(&["C:\\Windows\\Fonts\\consola.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf", "/usr/share/fonts/dejavu/DejaVuSansMono.ttf", "/usr/share/fonts/TTF/DejaVuSansMono.ttf"]);
    if let Some(b) = main {
        fonts.font_data.insert("main".into(), Arc::new(FontData::from_owned(b)));
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "main".into());
    }
    if let Some(b) = mono {
        fonts.font_data.insert("mono".into(), Arc::new(FontData::from_owned(b)));
        fonts.families.entry(FontFamily::Monospace).or_default().insert(0, "mono".into());
    }
    if let Some(b) = sym {
        fonts.font_data.insert("sym".into(), Arc::new(FontData::from_owned(b)));
        fonts.families.entry(FontFamily::Proportional).or_default().push("sym".into());
        fonts.families.entry(FontFamily::Monospace).or_default().push("sym".into());
    }
    ctx.set_fonts(fonts);
}

pub fn setup(ctx: &egui::Context) {
    load_fonts(ctx);
    ctx.set_theme(egui::ThemePreference::Light);
    ctx.all_styles_mut(|s| {
        let v = &mut s.visuals;
        v.dark_mode = false;
        v.panel_fill = PANEL;
        v.window_fill = Color32::from_rgb(0xf3, 0xf5, 0xf7);
        v.window_stroke = Stroke::new(1.0, Color32::from_rgb(0x5d, 0x6f, 0x80));
        v.window_corner_radius = CornerRadius::same(2);
        v.menu_corner_radius = CornerRadius::same(2);
        v.extreme_bg_color = Color32::WHITE;
        v.faint_bg_color = Color32::from_rgb(0xf1, 0xf4, 0xf7);
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = SEL;
        v.selection.stroke = Stroke::new(1.0, TEAL);
        v.hyperlink_color = BLUE;
        for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = CornerRadius::same(2);
            w.fg_stroke = Stroke::new(1.0, TEXT);
        }
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
        v.widgets.inactive.weak_bg_fill = Color32::from_rgb(0xe6, 0xeb, 0xef);
        v.widgets.inactive.bg_fill = Color32::from_rgb(0xe6, 0xeb, 0xef);
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0xa8, 0xb4, 0xbf));
        v.widgets.hovered.weak_bg_fill = HOVER;
        v.widgets.hovered.bg_fill = HOVER;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x5a, 0x8f, 0xc0));
        v.widgets.active.weak_bg_fill = SEL;
        v.widgets.active.bg_fill = SEL;
        s.spacing.item_spacing = Vec2::new(6.0, 4.0);
        s.spacing.button_padding = Vec2::new(8.0, 3.0);
        s.spacing.interact_size.y = 22.0;
        s.spacing.window_margin = Margin::same(8);
        s.text_styles.insert(egui::TextStyle::Body, FontId::proportional(13.0));
        s.text_styles.insert(egui::TextStyle::Button, FontId::proportional(13.0));
        s.text_styles.insert(egui::TextStyle::Small, FontId::proportional(11.0));
        s.text_styles.insert(egui::TextStyle::Heading, FontId::proportional(14.5));
        s.text_styles.insert(egui::TextStyle::Monospace, FontId::monospace(13.0));
    });
}

pub fn hex(s: &str) -> Color32 {
    let s = s.trim();
    if s.eq_ignore_ascii_case("transparent") || s.is_empty() { return Color32::TRANSPARENT; }
    Color32::from_hex(s).unwrap_or(Color32::GRAY)
}
pub fn to_hex(c: Color32) -> String { format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b()) }

/// Icon button (toolbar style). Returns the response; draws pressed state when `on`.
pub fn icon_btn(ui: &mut Ui, icon: &str, tip: &str, on: bool) -> Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
    if on { ui.painter().rect(r.shrink(1.0), 2, SEL, Stroke::new(1.0, Color32::from_rgb(0x7a, 0xa7, 0xcf)), StrokeKind::Inside); }
    else if resp.hovered() { ui.painter().rect(r.shrink(1.0), 2, HOVER, Stroke::new(1.0, Color32::from_rgb(0x9b, 0xbd, 0xdc)), StrokeKind::Inside); }
    super::icons::paint(ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(16.0)), icon);
    if !tip.is_empty() { resp.on_hover_text(tip) } else { resp }
}
/// Icon + text toolbar button.
pub fn icon_text_btn(ui: &mut Ui, icon: &str, text: &str, tip: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(13.0), TEXT);
    let (r, resp) = ui.allocate_exact_size(Vec2::new(galley.size().x + 30.0, 24.0), Sense::click());
    if resp.hovered() { ui.painter().rect(r.shrink(1.0), 2, HOVER, Stroke::new(1.0, Color32::from_rgb(0x9b, 0xbd, 0xdc)), StrokeKind::Inside); }
    super::icons::paint(ui.painter(), Rect::from_min_size(r.min + Vec2::new(5.0, 4.0), Vec2::splat(16.0)), icon);
    ui.painter().galley(r.min + Vec2::new(25.0, (24.0 - galley.size().y) / 2.0), galley, TEXT);
    if tip.is_empty() { resp } else { resp.on_hover_text(tip) }
}
pub fn sep(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(7.0, 22.0), Sense::hover());
    ui.painter().vline(r.center().x, r.y_range().shrink(3.0), Stroke::new(1.0, LINE));
}
/// Icon followed by a label in one row.
pub fn icon_label(ui: &mut Ui, icon: &str, text: &str) -> Response {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
        super::icons::paint(ui.painter(), r, icon);
        ui.label(text)
    }).inner
}

/// Panel title bar (e.g. "Project tree").
pub fn title_bar(ui: &mut Ui, text: &str, orange: bool) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 0, if orange { ORANGE } else { HEAD });
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, LINE));
    p.text(r.left_center() + Vec2::new(8.0, 0.0), Align2::LEFT_CENTER, text, FontId::proportional(14.0), TEAL);
}

/// Collapsible pane header in task cards / inspector ("◢ Title").
pub fn pane_head(ui: &mut Ui, text: &str, open: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::click());
    let p = ui.painter();
    p.rect_filled(r, 0, if resp.hovered() { HOVER } else { HEAD2 });
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, Color32::from_rgb(0xd3, 0xda, 0xe1)));
    p.text(r.left_center() + Vec2::new(8.0, 0.0), Align2::LEFT_CENTER, if open { "\u{25E2}" } else { "\u{25B7}" }, FontId::proportional(9.0), MUTED);
    p.text(r.left_center() + Vec2::new(22.0, 0.0), Align2::LEFT_CENTER, text, FontId::proportional(13.0), TEAL);
    resp.clicked()
}

/// Simple tab strip; returns the clicked index.
pub fn tabs(ui: &mut Ui, labels: &[&str], cur: usize) -> Option<usize> {
    let mut out = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (i, l) in labels.iter().enumerate() {
            let galley = ui.painter().layout_no_wrap(l.to_string(), FontId::proportional(13.0), TEXT);
            let (r, resp) = ui.allocate_exact_size(Vec2::new(galley.size().x + 24.0, 24.0), Sense::click());
            let p = ui.painter();
            if i == cur {
                p.rect(r, CornerRadius { nw: 2, ne: 2, sw: 0, se: 0 }, Color32::WHITE, Stroke::new(1.0, LINE), StrokeKind::Inside);
                p.hline(r.x_range().shrink(1.0), r.bottom(), Stroke::new(2.0, Color32::WHITE));
            } else if resp.hovered() { p.rect_filled(r, 2, HOVER); }
            p.galley(r.center() - galley.size() / 2.0, galley, if i == cur { TEXT } else { MUTED });
            if resp.clicked() { out = Some(i); }
        }
    });
    out
}

/// A label + widget form row with a fixed label width.
pub fn form_row<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::new(205.0, 22.0), Sense::hover());
        ui.painter().text(r.left_center(), Align2::LEFT_CENTER, label, FontId::proportional(13.0), TEXT);
        add(ui)
    }).inner
}

/// Hint text (muted, small).
pub fn hint(ui: &mut Ui, text: &str) { ui.label(egui::RichText::new(text).color(MUTED).size(12.0)); }

/// Color edit bound to a "#rrggbb" string. Returns true if changed.
pub fn color_edit(ui: &mut Ui, s: &mut String) -> bool {
    let mut c = hex(s);
    let transparent = c == Color32::TRANSPARENT;
    if transparent { c = Color32::WHITE; }
    let mut rgb = [c.r(), c.g(), c.b()];
    let ch = ui.color_edit_button_srgb(&mut rgb).changed();
    if ch { *s = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]); }
    if transparent { ui.label(egui::RichText::new("transparent").color(MUTED).size(11.0)); }
    ch
}

/// Status message icon for a message type.
pub fn msg_icon(ty: crate::plc::MsgType) -> &'static str {
    match ty { crate::plc::MsgType::Info => "info", crate::plc::MsgType::Ok => "ok", crate::plc::MsgType::Warn => "warn", crate::plc::MsgType::Err => "err" }
}
