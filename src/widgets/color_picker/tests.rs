//! Tests for opacity, hex text and typed-hex handling.

use super::hex::apply_typed_hex;
use super::sliders::opacity_percent;
use super::*;

fn picker_frame(
    ctx: &egui::Context,
    color: &mut Rgba,
    palette: &mut Vec<Rgba>,
    events: Vec<egui::Event>,
) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(800.0, 800.0),
        )),
        events,
        ..Default::default()
    };
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            color_combo(ui, "test-color", color, palette);
        });
    });
}

fn layer_widgets(
    ctx: &egui::Context,
) -> Vec<(egui::LayerId, egui::Id, egui::Rect, egui::Sense)> {
    ctx.viewport(|vp| {
        vp.prev_pass
            .widgets
            .layers()
            .flat_map(|(layer, rects)| {
                rects
                    .iter()
                    .map(move |w| (*layer, w.id, w.rect, w.sense))
            })
            .collect()
    })
}

fn clickable_widgets(
    ctx: &egui::Context,
    foreground: bool,
    drag: Option<bool>,
) -> Vec<(egui::Id, egui::Rect)> {
    layer_widgets(ctx)
        .into_iter()
        .filter(|(layer, _, _, _sense)| {
            layer.order == egui::Order::Foreground && foreground
                || layer.order != egui::Order::Foreground && !foreground
        })
        .filter(|(_, _, _, sense)| sense.click && drag.map_or(true, |d| sense.drag == d))
        .map(|(_, id, rect, _)| (id, rect))
        .collect()
}

fn click_at(
    ctx: &egui::Context,
    color: &mut Rgba,
    palette: &mut Vec<Rgba>,
    pos: egui::Pos2,
) {
    let press = egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    };
    let release = egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    };
    picker_frame(
        ctx,
        color,
        palette,
        vec![egui::Event::PointerMoved(pos)],
    );
    picker_frame(ctx, color, palette, vec![press]);
    picker_frame(ctx, color, palette, vec![release]);
}

/// Advances one frame so a just-closed popup is no longer in `prev_pass`.
fn settle(ctx: &egui::Context, color: &mut Rgba, palette: &mut Vec<Rgba>) {
    picker_frame(ctx, color, palette, Vec::new());
}

fn open_picker(ctx: &egui::Context, color: &mut Rgba, palette: &mut Vec<Rgba>) {
    let swatch = clickable_widgets(ctx, false, None)
        .into_iter()
        .next()
        .expect("color swatch")
        .1;
    click_at(ctx, color, palette, swatch.center());
    settle(ctx, color, palette);
}

/// Clicks the hex text field and replaces its contents with `hex`.
fn type_hex(
    ctx: &egui::Context,
    color: &mut Rgba,
    palette: &mut Vec<Rgba>,
    hex: &str,
) {
    let field = layer_widgets(ctx)
        .into_iter()
        .find(|(layer, _, _, sense)| {
            layer.order == egui::Order::Foreground
                && sense.click
                && sense.drag
                && sense.focusable
        })
        .map(|(_, _, rect, _)| rect)
        .expect("hex text field");
    click_at(ctx, color, palette, field.center());
    picker_frame(
        ctx,
        color,
        palette,
        vec![egui::Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        }],
    );
    picker_frame(
        ctx,
        color,
        palette,
        vec![egui::Event::Text(hex.to_string())],
    );
}

#[test]
fn picker_buttons_apply_ok_cancel_store_and_palette_slots() {
    let ctx = egui::Context::default();
    let mut color: Rgba = [10, 20, 30, 255];
    let mut palette: Vec<Rgba> = vec![[0x40, 0x48, 0x50, 255]; 16];

    picker_frame(&ctx, &mut color, &mut palette, Vec::new());
    picker_frame(&ctx, &mut color, &mut palette, Vec::new());
    open_picker(&ctx, &mut color, &mut palette);

    // Select the hex field, replace its contents and verify the live color.
    type_hex(&ctx, &mut color, &mut palette, "#A1B2C3");
    assert_eq!(color, [0xA1, 0xB2, 0xC3, 255]);

    // Click-only popup controls: RGB, HSV, Store, 16 slots, OK, Cancel.
    let buttons = clickable_widgets(&ctx, true, Some(false));
    assert!(buttons.len() >= 21, "expected popup buttons, got {}", buttons.len());
    let store = buttons[2].1;
    click_at(&ctx, &mut color, &mut palette, store.center());
    assert_eq!(palette[0], [0xA1, 0xB2, 0xC3, 255]);

    let buttons = clickable_widgets(&ctx, true, Some(false));
    let ok = buttons[buttons.len() - 2].1;
    click_at(&ctx, &mut color, &mut palette, ok.center());
    assert_eq!(color, [0xA1, 0xB2, 0xC3, 255]);
    settle(&ctx, &mut color, &mut palette);
    assert!(clickable_widgets(&ctx, true, None).is_empty());

    // Cancel restores the color from before the picker opened.
    color = [9, 9, 9, 255];
    picker_frame(&ctx, &mut color, &mut palette, Vec::new());
    open_picker(&ctx, &mut color, &mut palette);
    type_hex(&ctx, &mut color, &mut palette, "#445566");
    assert_eq!(color, [0x44, 0x55, 0x66, 255]);
    let buttons = clickable_widgets(&ctx, true, Some(false));
    let cancel = buttons[buttons.len() - 1].1;
    click_at(&ctx, &mut color, &mut palette, cancel.center());
    assert_eq!(color, [9, 9, 9, 255]);
    settle(&ctx, &mut color, &mut palette);
    assert!(clickable_widgets(&ctx, true, None).is_empty());

    // Clicking a custom palette slot applies that stored color on OK.
    picker_frame(&ctx, &mut color, &mut palette, Vec::new());
    open_picker(&ctx, &mut color, &mut palette);
    let buttons = clickable_widgets(&ctx, true, Some(false));
    let slot0 = buttons[3].1;
    click_at(&ctx, &mut color, &mut palette, slot0.center());
    assert_eq!(color, [0xA1, 0xB2, 0xC3, 255]);
    let buttons = clickable_widgets(&ctx, true, Some(false));
    let ok = buttons[buttons.len() - 2].1;
    click_at(&ctx, &mut color, &mut palette, ok.center());
    assert_eq!(color, [0xA1, 0xB2, 0xC3, 255]);
    settle(&ctx, &mut color, &mut palette);
    assert!(clickable_widgets(&ctx, true, None).is_empty());
}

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
