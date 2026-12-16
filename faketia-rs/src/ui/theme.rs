//! Look & feel (TIA-like light theme) and small shared widgets.

use egui::{Align2, Color32, CornerRadius, FontId, Margin, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

use std::sync::atomic::{AtomicBool, Ordering};

static DARK: AtomicBool = AtomicBool::new(false);
/// Dark mode active?
pub fn dark() -> bool { DARK.load(Ordering::Relaxed) }
const fn rgb(r: u8, g: u8, b: u8) -> Color32 { Color32::from_rgb(r, g, b) }
/// Pick the light or dark variant of a color.
fn ld(light: Color32, dark_c: Color32) -> Color32 { if dark() { dark_c } else { light } }

// Palette (light / dark)
pub fn teal() -> Color32 { ld(rgb(0x0d, 0x4a, 0x55), rgb(0x6c, 0xd0, 0xdb)) }
pub fn teal2() -> Color32 { rgb(0x1c, 0x9a, 0xa6) }
pub fn bg() -> Color32 { ld(rgb(0xec, 0xf0, 0xf3), rgb(0x1b, 0x1f, 0x23)) }
pub fn panel() -> Color32 { ld(rgb(0xf7, 0xf9, 0xfa), rgb(0x22, 0x27, 0x2c)) }
pub fn head() -> Color32 { ld(rgb(0xdd, 0xe4, 0xea), rgb(0x2e, 0x35, 0x3c)) }
pub fn head2() -> Color32 { ld(rgb(0xe8, 0xed, 0xf2), rgb(0x29, 0x30, 0x36)) }
pub fn line() -> Color32 { ld(rgb(0xc3, 0xcc, 0xd5), rgb(0x44, 0x4e, 0x58)) }
pub fn sel() -> Color32 { ld(rgb(0xcd, 0xe3, 0xf5), rgb(0x2a, 0x4a, 0x68)) }
pub fn hover() -> Color32 { ld(rgb(0xe3, 0xef, 0xf9), rgb(0x33, 0x40, 0x4d)) }
pub fn text() -> Color32 { ld(rgb(0x1d, 0x2a, 0x33), rgb(0xdd, 0xe3, 0xe8)) }
pub fn muted() -> Color32 { ld(rgb(0x6b, 0x78, 0x84), rgb(0x92, 0x9e, 0xa9)) }
pub fn orange() -> Color32 { ld(rgb(0xf5, 0xa6, 0x23), rgb(0xc9, 0x7d, 0x10)) }
pub fn green() -> Color32 { ld(rgb(0x19, 0xa0, 0x19), rgb(0x4c, 0xc9, 0x4c)) }
pub fn red() -> Color32 { ld(rgb(0xc8, 0x20, 0x20), rgb(0xf0, 0x5a, 0x5a)) }
pub fn blue() -> Color32 { ld(rgb(0x2c, 0x64, 0xa8), rgb(0x6f, 0xa8, 0xf0)) }
pub fn warn() -> Color32 { ld(rgb(0xd9, 0x8c, 0x00), rgb(0xf0, 0xb0, 0x40)) }
/// Editor / panel content background
pub fn content() -> Color32 { ld(Color32::WHITE, rgb(0x1e, 0x23, 0x28)) }
pub fn toolbar() -> Color32 { ld(rgb(0xf4, 0xf6, 0xf8), rgb(0x2a, 0x30, 0x36)) }
pub fn statusbar() -> Color32 { ld(rgb(0xdc, 0xe3, 0xe9), rgb(0x20, 0x25, 0x2a)) }
pub fn dlg_bg() -> Color32 { ld(rgb(0xf3, 0xf5, 0xf7), rgb(0x26, 0x2c, 0x31)) }
pub fn button() -> Color32 { ld(rgb(0xe6, 0xeb, 0xef), rgb(0x36, 0x3e, 0x46)) }
/// Area around the HMI panel in the screen editor
pub fn canvas() -> Color32 { ld(rgb(0xc9, 0xd2, 0xdb), rgb(0x30, 0x37, 0x3e)) }
/// LAD drawing colors
pub fn ink() -> Color32 { ld(Color32::BLACK, rgb(0xe8, 0xec, 0xef)) }
pub fn wire() -> Color32 { ld(rgb(0x30, 0x3a, 0x42), rgb(0xb8, 0xc2, 0xcb)) }
pub fn addr() -> Color32 { ld(rgb(0x55, 0x61, 0x6b), rgb(0x8f, 0x9c, 0xa8)) }
pub fn sel_elem() -> Color32 { ld(rgb(0xbf, 0xdc, 0xf6), rgb(0x2a, 0x45, 0x60)) }
/// Monitoring values (green = TRUE/value, blue = FALSE)
pub fn mon_text() -> Color32 { ld(rgb(0x10, 0x70, 0x10), rgb(0x6c, 0xdc, 0x6c)) }
pub fn mon_bg() -> Color32 { ld(rgb(0xd5, 0xf2, 0xd5), rgb(0x1d, 0x3a, 0x1d)) }
pub fn mon_bg_off() -> Color32 { ld(rgb(0xdd, 0xe8, 0xfa), rgb(0x1c, 0x2a, 0x44)) }
pub fn mon_off() -> Color32 { ld(rgb(0x2c, 0x64, 0xd8), rgb(0x6f, 0x9c, 0xf0)) }
pub fn mon_col() -> Color32 { ld(rgb(0xf3, 0xfa, 0xf3), rgb(0x1d, 0x2a, 0x1d)) }
/// Warning banner
pub fn banner() -> Color32 { ld(rgb(0xff, 0xf3, 0xd6), rgb(0x4a, 0x3a, 0x12)) }
pub fn banner_text() -> Color32 { ld(rgb(0x8a, 0x5a, 0x00), rgb(0xf0, 0xc8, 0x70)) }
/// SCL editor
pub fn gutter() -> Color32 { ld(rgb(0xee, 0xf1, 0xf4), rgb(0x26, 0x2b, 0x30)) }
pub fn gutter_text() -> Color32 { ld(rgb(0x8a, 0x96, 0xa2), rgb(0x6c, 0x78, 0x84)) }
pub fn err_line() -> Color32 { ld(rgb(0xff, 0xe0, 0xe0), rgb(0x4a, 0x22, 0x22)) }
pub fn scl_color(h: crate::scl::Hl) -> Color32 {
    use crate::scl::Hl;
    match h {
        Hl::Kw => ld(rgb(0x1a, 0x3d, 0xc0), rgb(0x7a, 0xa8, 0xff)),
        Hl::Fn => ld(rgb(0x8a, 0x2b, 0xb0), rgb(0xd0, 0x8a, 0xf0)),
        Hl::Gv | Hl::Lv => ld(rgb(0x00, 0x70, 0x60), rgb(0x5c, 0xd6, 0xc0)),
        Hl::Num | Hl::Str => ld(rgb(0xa0, 0x40, 0x10), rgb(0xf0, 0xa0, 0x6a)),
        Hl::Cm => ld(rgb(0x3a, 0x8a, 0x3a), rgb(0x7c, 0xb8, 0x7c)),
        Hl::Plain => text(),
    }
}

fn settings_file() -> Option<std::path::PathBuf> { dirs::config_dir().map(|d| d.join("faketia").join("settings.json")) }

/// Switch between light and dark mode (saved for the next start).
pub fn set_dark(ctx: &egui::Context, on: bool) {
    DARK.store(on, Ordering::Relaxed);
    apply(ctx);
    if let Some(f) = settings_file() {
        if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); }
        let _ = std::fs::write(f, format!("{{\n  \"dark\": {on}\n}}\n"));
    }
}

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
    let saved = settings_file().and_then(|f| std::fs::read_to_string(f).ok()).map(|s| s.contains("\"dark\": true")).unwrap_or(false);
    DARK.store(saved, Ordering::Relaxed);
    apply(ctx);
}

/// Apply the current palette to egui's style.
fn apply(ctx: &egui::Context) {
    let d = dark();
    ctx.set_theme(if d { egui::ThemePreference::Dark } else { egui::ThemePreference::Light });
    ctx.all_styles_mut(|s| {
        s.visuals = if d { egui::Visuals::dark() } else { egui::Visuals::light() };
        let v = &mut s.visuals;
        v.panel_fill = panel();
        v.window_fill = dlg_bg();
        v.window_stroke = Stroke::new(1.0, ld(rgb(0x5d, 0x6f, 0x80), rgb(0x55, 0x60, 0x6b)));
        v.window_corner_radius = CornerRadius::same(2);
        v.menu_corner_radius = CornerRadius::same(2);
        v.extreme_bg_color = ld(Color32::WHITE, rgb(0x17, 0x1b, 0x1f));
        v.faint_bg_color = ld(rgb(0xf1, 0xf4, 0xf7), rgb(0x27, 0x2d, 0x33));
        v.override_text_color = Some(text());
        v.selection.bg_fill = sel();
        v.selection.stroke = Stroke::new(1.0, teal());
        v.hyperlink_color = blue();
        for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = CornerRadius::same(2);
            w.fg_stroke = Stroke::new(1.0, text());
        }
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, line());
        v.widgets.inactive.weak_bg_fill = button();
        v.widgets.inactive.bg_fill = button();
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, ld(rgb(0xa8, 0xb4, 0xbf), rgb(0x55, 0x60, 0x6b)));
        v.widgets.hovered.weak_bg_fill = hover();
        v.widgets.hovered.bg_fill = hover();
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, ld(rgb(0x5a, 0x8f, 0xc0), rgb(0x5a, 0x8f, 0xc0)));
        v.widgets.active.weak_bg_fill = sel();
        v.widgets.active.bg_fill = sel();
        v.widgets.open.weak_bg_fill = sel();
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
    if on { ui.painter().rect(r.shrink(1.0), 2, sel(), Stroke::new(1.0, Color32::from_rgb(0x7a, 0xa7, 0xcf)), StrokeKind::Inside); }
    else if resp.hovered() { ui.painter().rect(r.shrink(1.0), 2, hover(), Stroke::new(1.0, Color32::from_rgb(0x9b, 0xbd, 0xdc)), StrokeKind::Inside); }
    super::icons::paint(ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(16.0)), icon);
    if !tip.is_empty() { resp.on_hover_text(tip) } else { resp }
}
/// Icon + text toolbar button.
pub fn icon_text_btn(ui: &mut Ui, icon: &str, label: &str, tip: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(label.to_string(), FontId::proportional(13.0), text());
    let (r, resp) = ui.allocate_exact_size(Vec2::new(galley.size().x + 30.0, 24.0), Sense::click());
    if resp.hovered() { ui.painter().rect(r.shrink(1.0), 2, hover(), Stroke::new(1.0, Color32::from_rgb(0x9b, 0xbd, 0xdc)), StrokeKind::Inside); }
    super::icons::paint(ui.painter(), Rect::from_min_size(r.min + Vec2::new(5.0, 4.0), Vec2::splat(16.0)), icon);
    ui.painter().galley(r.min + Vec2::new(25.0, (24.0 - galley.size().y) / 2.0), galley, text());
    if tip.is_empty() { resp } else { resp.on_hover_text(tip) }
}
pub fn sep(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(7.0, 22.0), Sense::hover());
    ui.painter().vline(r.center().x, r.y_range().shrink(3.0), Stroke::new(1.0, line()));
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
pub fn title_bar(ui: &mut Ui, text: &str, accent: bool) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 0, if accent { orange() } else { head() });
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, line()));
    p.text(r.left_center() + Vec2::new(8.0, 0.0), Align2::LEFT_CENTER, text, FontId::proportional(14.0), teal());
}

/// Collapsible pane header in task cards / inspector ("◢ Title").
pub fn pane_head(ui: &mut Ui, text: &str, open: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::click());
    let p = ui.painter();
    p.rect_filled(r, 0, if resp.hovered() { hover() } else { head2() });
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, line()));
    p.text(r.left_center() + Vec2::new(8.0, 0.0), Align2::LEFT_CENTER, if open { "\u{25E2}" } else { "\u{25B7}" }, FontId::proportional(9.0), muted());
    p.text(r.left_center() + Vec2::new(22.0, 0.0), Align2::LEFT_CENTER, text, FontId::proportional(13.0), teal());
    resp.clicked()
}

/// Simple tab strip; returns the clicked index.
pub fn tabs(ui: &mut Ui, labels: &[&str], cur: usize) -> Option<usize> {
    let mut out = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (i, l) in labels.iter().enumerate() {
            let galley = ui.painter().layout_no_wrap(l.to_string(), FontId::proportional(13.0), text());
            let (r, resp) = ui.allocate_exact_size(Vec2::new(galley.size().x + 24.0, 24.0), Sense::click());
            let p = ui.painter();
            if i == cur {
                p.rect(r, CornerRadius { nw: 2, ne: 2, sw: 0, se: 0 }, content(), Stroke::new(1.0, line()), StrokeKind::Inside);
                p.hline(r.x_range().shrink(1.0), r.bottom(), Stroke::new(2.0, content()));
            } else if resp.hovered() { p.rect_filled(r, 2, hover()); }
            p.galley(r.center() - galley.size() / 2.0, galley, if i == cur { text() } else { muted() });
            if resp.clicked() { out = Some(i); }
        }
    });
    out
}

/// A label + widget form row with a fixed label width.
pub fn form_row<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::new(205.0, 22.0), Sense::hover());
        ui.painter().text(r.left_center(), Align2::LEFT_CENTER, label, FontId::proportional(13.0), text());
        add(ui)
    }).inner
}

/// Hint text (muted, small).
pub fn hint(ui: &mut Ui, text: &str) { ui.label(egui::RichText::new(text).color(muted()).size(12.0)); }

/// Color edit bound to a "#rrggbb" string. Returns true if changed.
pub fn color_edit(ui: &mut Ui, s: &mut String) -> bool {
    let mut c = hex(s);
    let transparent = c == Color32::TRANSPARENT;
    if transparent { c = Color32::WHITE; }
    let mut rgb = [c.r(), c.g(), c.b()];
    let ch = ui.color_edit_button_srgb(&mut rgb).changed();
    if ch { *s = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]); }
    if transparent { ui.label(egui::RichText::new("transparent").color(muted()).size(11.0)); }
    ch
}

/// Status message icon for a message type.
pub fn msg_icon(ty: crate::plc::MsgType) -> &'static str {
    match ty { crate::plc::MsgType::Info => "info", crate::plc::MsgType::Ok => "ok", crate::plc::MsgType::Warn => "warn", crate::plc::MsgType::Err => "err" }
}
