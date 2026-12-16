//! FakeTIA - PLC and HMI practice simulator (native Rust edition).

// No console window on Windows (release builds).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! Independent training tool; not affiliated with any PLC vendor.

// Some model/helper API is kept for completeness even where the UI does not use it yet.
#![allow(dead_code)]

mod app;
mod hmi;
mod lad;
mod model;
mod plc;
mod scl;
mod types;
mod ui;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let example = args.iter().any(|a| a == "--example");
    let file = args.iter().skip(1).find(|a| !a.starts_with("--")).cloned();
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1600.0, 950.0]).with_min_inner_size([1000.0, 640.0]).with_title("FakeTIA").with_app_id("faketia").with_icon(std::sync::Arc::new(icon())),
        renderer: renderer(),
        ..Default::default()
    };
    eframe::run_native("FakeTIA", opts, Box::new(move |cc| {
        let mut a = app::App::new(cc, example);
        if let Some(f) = file { a.core.act(app::Action::OpenFile(f.into())); }
        Ok(Box::new(a))
    }))
}

/// 64x64 window icon: teal panel with a ladder rung, drawn in code.
fn icon() -> egui::IconData {
    let n = 64usize;
    let mut rgba = vec![0u8; n * n * 4];
    let mut px = |x: usize, y: usize, c: [u8; 4]| { if x < n && y < n { let i = (y * n + x) * 4; rgba[i..i + 4].copy_from_slice(&c); } };
    let teal = [0x1c, 0x9a, 0xa6, 255];
    let white = [0xe8, 0xf2, 0xf4, 255];
    let dark = [0x0d, 0x4a, 0x55, 255];
    for y in 6..58 { for x in 2..62 { let corner = (x < 6 || x > 57) && (y < 10 || y > 53); if !corner { px(x, y, teal); } } }
    for y in 14..40 { for x in 8..56 { px(x, y, white); } }
    for x in 10..54 { px(x, 27, dark); px(x, 28, dark); }
    for y in 18..37 { px(10, y, dark); px(11, y, dark); px(22, y, dark); px(23, y, dark); px(30, y, dark); px(31, y, dark); }
    for k in 0..7 { let (cx, cy) = (45i32, 27i32); let (a, b) = (k as i32 - 3, (9 - (k as i32 - 3).pow(2)) as i32); let _ = b; px((cx - 6 + a.abs()) as usize, (cy + a * 2) as usize, dark); px((cx + 6 - a.abs()) as usize, (cy + a * 2) as usize, dark); }
    for (i, c) in [[0x33, 0xdd, 0x33, 255], [0xf3, 0xc0, 0x3c, 255]].iter().enumerate() { for y in 44..50 { for x in 10 + i * 12..16 + i * 12 { px(x, y, *c); } } }
    egui::IconData { rgba, width: n as u32, height: n as u32 }
}

/// Windows uses wgpu (DirectX 12/Vulkan) by default; set FAKETIA_RENDERER=glow to use OpenGL instead.
#[cfg(windows)]
fn renderer() -> eframe::Renderer {
    if std::env::var("FAKETIA_RENDERER").map(|v| v.eq_ignore_ascii_case("glow")).unwrap_or(false) { eframe::Renderer::Glow } else { eframe::Renderer::Wgpu }
}
#[cfg(not(windows))]
fn renderer() -> eframe::Renderer { eframe::Renderer::Glow }
