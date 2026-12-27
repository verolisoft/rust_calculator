use super::calculator_icon;

#[test]
fn bundled_icon_is_square() {
    let icon = calculator_icon();

    assert_eq!(icon.width, icon.height);
    assert!(!icon.rgba.is_empty());
}
