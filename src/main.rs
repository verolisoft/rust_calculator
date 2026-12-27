mod calculator;
mod interface;
mod models;

use eframe::egui;

use interface::window::CalculatorApp;

fn main() -> eframe::Result {

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Rust Calculator")
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
            .with_inner_size([340.0, 480.0])
            .with_min_inner_size([320.0, 440.0]),

        ..Default::default()
    };

    eframe::run_native(
        "rust_calculator",
        options,
        Box::new(|_creation_context| {
            Ok(Box::new(CalculatorApp::default()))
        }),
    )
}