use super::centered_grid_rect;
use eframe::egui;

#[test]
fn grid_rect_is_horizontally_centered_in_its_parent() {
    let parent = egui::Rect::from_min_size(
        egui::pos2(0.0, 0.0),
        egui::vec2(715.0, 500.0),
    );

    let grid = centered_grid_rect(parent, 58.0);

    assert_eq!(grid.center().x, parent.center().x);
}
