//! Tests for opacity, hex text and typed-hex handling.

use super::hex::apply_typed_hex;
use super::sliders::opacity_percent;
use super::*;

#[test]
fn opacity_percent_maps_alpha_bytes() {
    assert_eq!(opacity_percent(0), 0);
    assert_eq!(opacity_percent(255), 100);
    assert_eq!(opacity_percent(128), 50);
}

#[test]
fn hex_text_is_short_when_opaque_and_long_when_translucent() {
    assert_eq!(hex_text([255, 0, 170, 255]), "#FF00AA");
    assert_eq!(hex_text([255, 0, 170, 128]), "#FF00AA80");
}

#[test]
fn typed_hex_keeps_alpha_for_six_digits_and_sets_it_for_eight() {
    let mut mem = ColorPicker::default();
    let mut color: Rgba = [1, 2, 3, 100];
    mem.hex = "#0a141e".into();
    assert!(apply_typed_hex(&mut mem, &mut color));
    assert_eq!(color, [10, 20, 30, 100]);
    mem.hex = "#0a141e40".into();
    assert!(apply_typed_hex(&mut mem, &mut color));
    assert_eq!(color, [10, 20, 30, 64]);
    mem.hex = "#0a14".into();
    assert!(!apply_typed_hex(&mut mem, &mut color));
    assert_eq!(color, [10, 20, 30, 64]);
}
