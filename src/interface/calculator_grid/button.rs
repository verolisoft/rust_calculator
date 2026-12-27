use eframe::egui;

use crate::calculator::action::CalculatorAction;

use super::super::theme::Palette;

#[derive(Clone, Copy)]
pub(super) enum ButtonTone {
    Gray,
    Orange,
}

impl ButtonTone {
    fn fill(self, palette: Palette) -> egui::Color32 {
        match self {
            Self::Gray => palette.number_button,
            Self::Orange => palette.operation_button,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct ButtonSpec {
    pub label: &'static str,
    pub tone: ButtonTone,
    pub action: CalculatorAction,
}

impl ButtonSpec {
    pub const fn new(
        label: &'static str,
        tone: ButtonTone,
        action: CalculatorAction,
    ) -> Self {
        Self {
            label,
            tone,
            action,
        }
    }
}

pub(super) fn add_button(
    ui: &mut egui::Ui,
    spec: ButtonSpec,
    size: f32,
    palette: Palette,
) -> egui::Response {
    ui.add_sized(
        egui::Vec2::splat(size),
        egui::Button::new(
            egui::RichText::new(spec.label)
                .size(size * 0.414)
                .color(palette.text),
        )
        .fill(spec.tone.fill(palette))
        .corner_radius(egui::CornerRadius::same(
            (size / 2.0).round().min(u8::MAX as f32) as u8,
        )),
    )
}
