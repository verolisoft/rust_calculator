use eframe::egui;

#[derive(Clone, Copy)]
pub struct Palette {
    pub background: egui::Color32,
    pub number_button: egui::Color32,
    pub operation_button: egui::Color32,
    pub text: egui::Color32,
    pub secondary_text: egui::Color32,
}

const DARK: Palette = Palette {
    background: egui::Color32::from_rgb(31, 31, 31),
    number_button: egui::Color32::from_rgb(158, 158, 158),
    operation_button: egui::Color32::from_rgb(255, 149, 0),
    text: egui::Color32::WHITE,
    secondary_text: egui::Color32::from_gray(180),
};

const LIGHT: Palette = Palette {
    background: egui::Color32::from_rgb(242, 242, 247),
    number_button: egui::Color32::from_rgb(209, 209, 214),
    operation_button: egui::Color32::from_rgb(255, 149, 0),
    text: egui::Color32::from_rgb(28, 28, 30),
    secondary_text: egui::Color32::from_rgb(99, 99, 102),
};

pub fn palette(theme: egui::Theme) -> Palette {
    match theme {
        egui::Theme::Dark => DARK,
        egui::Theme::Light => LIGHT,
    }
}

pub fn apply(ui: &mut egui::Ui) {
    let palette = palette(ui.ctx().theme());
    let mut visuals = ui.ctx().theme().default_visuals();
    visuals.panel_fill = palette.background;
    visuals.window_fill = palette.background;
    visuals.override_text_color = Some(palette.text);
    ui.ctx().set_visuals(visuals);
}

#[cfg(test)]
mod tests {
    use super::palette;
    use eframe::egui;

    #[test]
    fn light_and_dark_palettes_have_distinct_backgrounds() {
        assert_ne!(
            palette(egui::Theme::Dark).background,
            palette(egui::Theme::Light).background
        );
    }

    #[test]
    fn operation_color_is_shared_by_both_themes() {
        assert_eq!(
            palette(egui::Theme::Dark).operation_button,
            palette(egui::Theme::Light).operation_button
        );
    }
}
