//! Iago Academy — native desktop entry point.

use eframe::egui;
use iago_desktop::app::IagoApp;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Iago Academy")
            .with_inner_size([1_020.0, 780.0])
            .with_min_inner_size([520.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Iago Academy",
        options,
        Box::new(|cc| Ok(Box::new(IagoApp::new(cc)))),
    )
}
