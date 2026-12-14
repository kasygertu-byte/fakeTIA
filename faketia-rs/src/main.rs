//! FakeTIA - PLC and HMI practice simulator (native Rust edition).
//! Independent training tool; not affiliated with any PLC vendor.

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
        viewport: egui::ViewportBuilder::default().with_inner_size([1600.0, 950.0]).with_min_inner_size([1000.0, 640.0]).with_title("FakeTIA"),
        ..Default::default()
    };
    eframe::run_native("FakeTIA", opts, Box::new(move |cc| {
        let mut a = app::App::new(cc, example);
        if let Some(f) = file { a.core.act(app::Action::OpenFile(f.into())); }
        Ok(Box::new(a))
    }))
}
