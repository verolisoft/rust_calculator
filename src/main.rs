mod calculator;
mod interface;
mod models;

use eframe::egui;

use interface::window::CalculatorApp;

fn native_options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Rust Calculator")
            .with_icon(calculator_icon())
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
            .with_inner_size([340.0, 480.0])
            .with_min_inner_size([320.0, 440.0]),

        ..Default::default()
    }
}

fn calculator_icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!(
        "../assets/icon.png"
    ))
    .expect("the bundled calculator icon must be a valid PNG")
}

fn main() -> eframe::Result {
    eframe::run_native(
        "rust_calculator",
        native_options(),
        Box::new(|_creation_context| {
            Ok(Box::new(CalculatorApp::default()))
        }),
    )
}

#[cfg(test)]
mod tests;
