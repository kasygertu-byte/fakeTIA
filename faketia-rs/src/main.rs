mod types;
mod model;
mod lad;
mod scl;
mod plc;
mod hmi;

fn main() -> eframe::Result<()> {
    let opts = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([1200.0, 700.0]), ..Default::default() };
    eframe::run_native("FakeTIA", opts, Box::new(|_cc| Ok(Box::new(App))))
}
struct App;
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| { ui.heading("hello"); });
    }
}
