//! Colors tab of the Editor Options dialog.

use crate::app::verbose;
use crate::model::*;
use crate::settings;
use crate::ui::editor_options::previews::*;
use crate::ui::helpers::*;
use crate::widgets::color_picker::color_combo;
use eframe::egui;

/// Ensures the settings contain every canonical color element in order.
fn ensure_color_elements(s: &mut settings::Settings) {
    if s.colors.len() == COLOR_ELEMENTS.len()
        && COLOR_ELEMENTS
            .iter()
            .all(|name| s.colors.iter().any(|c| c.name == *name))
    {
        return;
    }
    let defaults = settings::default_colors(s.dark_editor);
    let existing = std::mem::take(&mut s.colors);
    s.colors = COLOR_ELEMENTS
        .iter()
        .map(|name| {
            existing
                .iter()
                .find(|c| c.name == *name)
                .cloned()
                .or_else(|| defaults.iter().find(|c| c.name == *name).cloned())
                .unwrap_or_else(|| ElementColor::new(name, [0, 0, 0], [0x2a, 0x30, 0x33]))
        })
        .collect();
}

/// Draws the Colors tab of Editor Options.
pub(crate) fn editor_colors_tab(
    ui: &mut egui::Ui,
    s: &mut settings::Settings,
    selection: &mut usize,
) {
    ensure_color_elements(s);
    *selection = (*selection).min(COLOR_ELEMENTS.len().saturating_sub(1));
    ui.horizontal_top(|ui| {
        draw_element_column(ui, s, selection);
        draw_preview_column(ui, s, selection);
    });
    ui.add_space(8.0);
    draw_theme_row(ui, s);
}

/// Draws the element list, selected element swatches and style checkboxes.
fn draw_element_column(ui: &mut egui::Ui, s: &mut settings::Settings, selection: &mut usize) {
    ui.allocate_ui_with_layout(
        egui::vec2(170.0, 0.0),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            egui::Frame::none()
                .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                .inner_margin(2.0)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("color-elements")
                        .max_height(218.0)
                        .min_scrolled_height(218.0)
                        .show(ui, |ui| {
                            for (i, name) in COLOR_ELEMENTS.iter().enumerate() {
                                if ui.selectable_label(*selection == i, *name).clicked() {
                                    *selection = i;
                                }
                            }
                        });
                });
            ui.add_space(8.0);
            let idx = (*selection).min(s.colors.len().saturating_sub(1));
            draw_selected_colors(ui, s, idx);
            ui.add_space(4.0);
            group_box(ui, "Styles", |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                ui.checkbox(&mut s.colors[idx].bold, "Bold");
                ui.checkbox(&mut s.colors[idx].italic, "Italic");
                ui.checkbox(&mut s.colors[idx].underline, "Underlined");
            });
        },
    );
}

/// Draws foreground/background swatch pickers for one element.
fn draw_selected_colors(ui: &mut egui::Ui, s: &mut settings::Settings, idx: usize) {
    ui.horizontal(|ui| {
        ui.label("Foreground:");
        let changed = color_combo(
            ui,
            "element-fg",
            &mut s.colors[idx].fg,
            &mut s.theme_config.custom_colors,
        );
        if changed {
            verbose::log(
                "color-applied-to-element",
                format!(
                    "element={} channel=fg rgb={:?}",
                    s.colors[idx].name, s.colors[idx].fg
                ),
            );
        }
    });
    ui.horizontal(|ui| {
        ui.label("Background:");
        let changed = color_combo(
            ui,
            "element-bg",
            &mut s.colors[idx].bg,
            &mut s.theme_config.custom_colors,
        );
        if changed {
            verbose::log(
                "color-applied-to-element",
                format!(
                    "element={} channel=bg rgb={:?}",
                    s.colors[idx].name, s.colors[idx].bg
                ),
            );
        }
    });
}

/// Draws the separator and interactive live preview; clicks select elements.
fn draw_preview_column(ui: &mut egui::Ui, s: &settings::Settings, selection: &mut usize) {
    let (divider, _) = ui.allocate_exact_size(egui::vec2(1.0, 252.0), egui::Sense::hover());
    ui.painter().rect_filled(
        divider,
        0.0,
        ui.visuals().widgets.noninteractive.bg_stroke.color,
    );
    ui.vertical(|ui| {
        ui.label(egui::RichText::new("Live Preview").strong());
        ui.add_space(2.0);
        if let Some(clicked) = colors_preview(ui, s, 350.0) {
            *selection = clicked;
        }
        ui.weak("Click a line or token to select its color element.");
    });
}

/// Draws theme selector, save-as-name prompt and syntax file type options.
fn draw_theme_row(ui: &mut egui::Ui, s: &mut settings::Settings) {
    ui.horizontal_top(|ui| {
        draw_theme_controls(ui, s);
        ui.allocate_ui_with_layout(
            egui::vec2(342.0, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.checkbox(
                    &mut s.syntax_filetypes_enabled,
                    "Use syntax highlighting for the following file types:",
                );
                ui.add(egui::TextEdit::singleline(&mut s.syntax_filetypes).desired_width(336.0));
            },
        );
    });
}

/// Draws the save icon, theme combo box and inline save prompt.
fn draw_theme_controls(ui: &mut egui::Ui, s: &mut settings::Settings) {
    ui.allocate_ui_with_layout(
        egui::vec2(240.0, 0.0),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.label("Select theme:");
            ui.horizontal(|ui| {
                let open_id = egui::Id::new("devcpp-color-save-open");
                let name_id = egui::Id::new("devcpp-color-save-name");
                let field_id = egui::Id::new("devcpp-color-save-field");
                let mut save_open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
                if ui
                    .small_button("💾")
                    .on_hover_text("Save current colors as a named theme")
                    .clicked()
                {
                    save_open = true;
                    if ui
                        .data(|d| d.get_temp::<String>(name_id))
                        .unwrap_or_default()
                        .trim()
                        .is_empty()
                    {
                        let n = s.saved_themes.len() + 1;
                        ui.data_mut(|d| d.insert_temp(name_id, format!("My Theme {n}")));
                    }
                    ui.memory_mut(|m| m.request_focus(field_id));
                }
                draw_theme_combo(ui, s);
                ui.data_mut(|d| d.insert_temp(open_id, save_open));
                if save_open {
                    draw_save_theme_row(ui, s, open_id, name_id, field_id);
                }
            });
        },
    );
}

/// Draws the theme dropdown with built-in and saved themes.
fn draw_theme_combo(ui: &mut egui::Ui, s: &mut settings::Settings) {
    let current = if s.color_theme.is_empty() {
        "Dark".to_string()
    } else {
        s.color_theme.clone()
    };
    let mut chosen: Option<String> = None;
    egui::ComboBox::from_id_salt("color-theme")
        .selected_text(&current)
        .width(140.0)
        .show_ui(ui, |ui| {
            if ui
                .selectable_label(s.color_theme.is_empty(), "Dark")
                .clicked()
            {
                chosen = Some("Dark".to_string());
            }
            for name in THEMES {
                if *name == "Dark" {
                    continue;
                }
                if ui.selectable_label(s.color_theme == *name, *name).clicked() {
                    chosen = Some((*name).to_string());
                }
            }
            if !s.saved_themes.is_empty() {
                ui.separator();
                ui.weak("Saved themes");
                for theme in &s.saved_themes {
                    if ui
                        .selectable_label(s.color_theme == theme.name, &theme.name)
                        .clicked()
                    {
                        chosen = Some(theme.name.clone());
                    }
                }
            }
        });
    if let Some(name) = chosen {
        if s.saved_themes.iter().any(|t| t.name == name) {
            s.apply_saved_theme(&name);
        } else {
            s.apply_theme(&name);
        }
    }
}

/// Draws the inline name prompt used to save the current colors as a theme.
fn draw_save_theme_row(
    ui: &mut egui::Ui,
    s: &mut settings::Settings,
    open_id: egui::Id,
    name_id: egui::Id,
    field_id: egui::Id,
) {
    ui.vertical(|ui| {
        let mut name = ui
            .data(|d| d.get_temp::<String>(name_id))
            .unwrap_or_default();
        let resp = ui.add(
            egui::TextEdit::singleline(&mut name)
                .id(field_id)
                .desired_width(160.0)
                .hint_text("Theme name"),
        );
        ui.data_mut(|d| d.insert_temp(name_id, name.clone()));
        let entered = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let escaped = ui.input(|i| i.key_pressed(egui::Key::Escape));
        ui.horizontal(|ui| {
            if (ui.button("Save").clicked() || entered) && !name.trim().is_empty() {
                s.save_named_theme(&name);
                ui.data_mut(|d| d.insert_temp(open_id, false));
            }
            if ui.button("Cancel").clicked() || escaped {
                ui.data_mut(|d| d.insert_temp(open_id, false));
            }
        });
    });
}

/// Colors tab of the Editor Options dialog.
pub(crate) struct ColorsTab;

impl crate::ui::editor_options::SettingsTab for ColorsTab {
    fn title(&self) -> &'static str {
        "Colors"
    }
    fn show(
        &self,
        ui: &mut egui::Ui,
        settings: &mut settings::Settings,
        state: &mut crate::ui::editor_options::TabState,
    ) {
        editor_colors_tab(ui, settings, &mut state.selection);
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::highlight;

    const SCREEN: egui::Vec2 = egui::vec2(1000.0, 800.0);

    fn run_frame(
        ctx: &egui::Context,
        s: &mut settings::Settings,
        selection: &mut usize,
        events: Vec<egui::Event>,
    ) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                editor_colors_tab(ui, s, selection);
            });
        });
    }

    fn clickables(
        ctx: &egui::Context,
        order: egui::Order,
        drag: Option<bool>,
    ) -> Vec<(egui::Id, egui::Rect)> {
        ctx.viewport(|vp| {
            vp.prev_pass
                .widgets
                .layers()
                .filter(|(layer, _)| layer.order == order)
                .flat_map(|(_, rects)| rects.iter())
                .filter(|w| {
                    w.enabled
                        && w.sense.click
                        && w.interact_rect.width() > 1.0
                        && w.interact_rect.height() > 1.0
                        && drag.map_or(true, |d| w.sense.drag == d)
                })
                .map(|w| (w.id, w.interact_rect))
                .collect()
        })
    }

    fn click_at(
        ctx: &egui::Context,
        s: &mut settings::Settings,
        sel: &mut usize,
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
        run_frame(ctx, s, sel, vec![egui::Event::PointerMoved(pos)]);
        run_frame(ctx, s, sel, vec![egui::Event::PointerMoved(pos)]);
        run_frame(ctx, s, sel, vec![press]);
        run_frame(ctx, s, sel, vec![release]);
        run_frame(ctx, s, sel, Vec::new());
    }

    fn setup() -> (egui::Context, settings::Settings, usize) {
        let ctx = egui::Context::default();
        let mut s = settings::Settings::defaults();
        highlight::install_fonts(&ctx, &s.editor_font, &s.gutter_font);
        let mut sel = 0usize;
        run_frame(&ctx, &mut s, &mut sel, Vec::new());
        run_frame(&ctx, &mut s, &mut sel, Vec::new());
        (ctx, s, sel)
    }

    fn clickable_at(
        ctx: &egui::Context,
        s: &mut settings::Settings,
        sel: &mut usize,
        order: egui::Order,
        find: impl Fn(egui::Rect) -> bool,
    ) -> egui::Rect {
        let rect = clickables(ctx, order, None)
            .into_iter()
            .map(|(_, r)| r)
            .find(|r| find(*r))
            .expect("clickable widget");
        click_at(ctx, s, sel, rect.center());
        rect
    }

    #[test]
    fn style_checkboxes_update_the_selected_element() {
        let (ctx, mut s, mut sel) = setup();
        let mut boxes: Vec<egui::Rect> = clickables(&ctx, egui::Order::Background, Some(false))
            .into_iter()
            .map(|(_, r)| r)
            .filter(|r| r.left() < 130.0 && r.top() > 290.0 && r.top() < 390.0)
            .collect();
        boxes.sort_by(|a, b| a.top().total_cmp(&b.top()));
        assert_eq!(boxes.len(), 3, "Bold, Italic and Underlined checkboxes");

        click_at(&ctx, &mut s, &mut sel, boxes[0].center());
        assert!(s.colors[0].bold);
        assert!(!s.colors[0].italic);
        click_at(&ctx, &mut s, &mut sel, boxes[1].center());
        assert!(s.colors[0].italic);
        click_at(&ctx, &mut s, &mut sel, boxes[2].center());
        assert!(s.colors[0].underline);
        // Clicking again turns a style back off.
        click_at(&ctx, &mut s, &mut sel, boxes[0].center());
        assert!(!s.colors[0].bold);
    }

    #[test]
    fn preview_clicks_select_fold_marker_and_guide_elements() {
        let (ctx, mut s, mut sel) = setup();
        let preview = clickables(&ctx, egui::Order::Background, Some(false))
            .into_iter()
            .map(|(_, r)| r)
            .find(|r| r.left() > 170.0 && r.width() > 300.0 && r.height() > 180.0)
            .expect("live preview");
        let font_size = preview_font_size(&s);
        let font = highlight::editor_font(font_size);
        let row_h = ctx
            .fonts(|f| f.row_height(&font))
            .max(font_size + 2.0);
        let char_w = ctx.fonts(|f| f.glyph_width(&font, ' ')).max(1.0);
        let digit_count = if s.gutter_auto_size {
            LIVE_SAMPLE.len().max(1).to_string().len().max(3)
        } else {
            4
        };
        let gutter_w = if s.gutter_visible {
            (font_size * 0.65 * digit_count as f32 * s.gutter_width.max(1) as f32 + 32.0)
                .max(38.0)
                .min(preview.width() * 0.32)
        } else {
            0.0
        };
        let text_x = preview.left() + gutter_w + 6.0;
        let fold_x = preview_fold_x(text_x);
        let y = |row: usize| preview.top() + 6.0 + row as f32 * row_h + row_h * 0.5;
        assert!(char_w > 0.0);

        let marker_idx = COLOR_ELEMENTS.iter().position(|n| *n == "Fold Marker").unwrap();
        click_at(&ctx, &mut s, &mut sel, egui::pos2(fold_x, y(7)));
        assert_eq!(sel, marker_idx);
        let guide_idx = COLOR_ELEMENTS.iter().position(|n| *n == "Fold Guide").unwrap();
        click_at(&ctx, &mut s, &mut sel, egui::pos2(fold_x, y(3)));
        assert_eq!(sel, guide_idx);
    }

    #[test]
    fn theme_combo_applies_builtin_and_save_prompt_cancel_and_save() {
        let (ctx, mut s, mut sel) = setup();
        let theme = s.color_theme.clone();
        clickable_at(&ctx, &mut s, &mut sel, egui::Order::Background, |r| {
            r.left() < 80.0
                && r.width() > 100.0
                && r.width() < 200.0
                && r.top() > 380.0
        });
        let mut items: Vec<egui::Rect> = clickables(&ctx, egui::Order::Foreground, None)
            .into_iter()
            .map(|(_, r)| r)
            .filter(|r| r.width() > 80.0 && r.height() < 30.0)
            .collect();
        items.sort_by(|a, b| a.top().total_cmp(&b.top()));
        assert!(items.len() >= 5, "theme choices: {:?}", items);
        // Dark, Classic, Twilight, Monokai, Solarized Light.
        click_at(&ctx, &mut s, &mut sel, items[2].center());
        assert_eq!(s.color_theme, "Twilight");
        assert!(s.dark_editor);
        assert_eq!(s.element("Reserved Word").unwrap().fg, [0xcd, 0xa8, 0x69, 255]);
        assert_eq!(ctx.data(|d| d.get_temp::<bool>(egui::Id::new("devcpp-color-save-open"))), Some(false));

        // Open the save prompt and cancel: no theme is added.
        clickable_at(&ctx, &mut s, &mut sel, egui::Order::Background, |r| {
            r.left() < 35.0 && r.width() < 35.0 && r.top() > 380.0
        });
        let prompt_buttons = |ctx: &egui::Context| {
            let mut buttons: Vec<egui::Rect> = clickables(ctx, egui::Order::Background, Some(false))
                .into_iter()
                .map(|(_, r)| r)
                .filter(|r| r.top() > 430.0 && r.width() > 25.0 && r.width() < 70.0)
                .collect();
            buttons.sort_by(|a, b| a.left().total_cmp(&b.left()));
            buttons
        };
        let buttons = prompt_buttons(&ctx);
        assert_eq!(buttons.len(), 2, "Save and Cancel buttons: {:?}", buttons);
        click_at(&ctx, &mut s, &mut sel, buttons[1].center());
        assert!(s.saved_themes.is_empty());
        assert_eq!(s.color_theme, "Twilight");
        assert_eq!(ctx.data(|d| d.get_temp::<bool>(egui::Id::new("devcpp-color-save-open"))), Some(false));

        // Open again and save a named theme.
        clickable_at(&ctx, &mut s, &mut sel, egui::Order::Background, |r| {
            r.left() < 35.0 && r.width() < 35.0 && r.top() > 380.0
        });
        let buttons = prompt_buttons(&ctx);
        assert_eq!(buttons.len(), 2);
        click_at(&ctx, &mut s, &mut sel, buttons[0].center());
        assert_eq!(s.saved_themes.len(), 1);
        assert_eq!(s.saved_themes[0].name, "My Theme 1");
        assert_eq!(s.color_theme, "My Theme 1");
        assert_eq!(ctx.data(|d| d.get_temp::<bool>(egui::Id::new("devcpp-color-save-open"))), Some(false));
        assert_ne!(theme, s.color_theme);
    }

    #[test]
    fn color_picker_swatches_apply_foreground_and_background_colors() {
        let (ctx, mut s, mut sel) = setup();
        let mut swatches: Vec<egui::Rect> = clickables(&ctx, egui::Order::Background, Some(false))
            .into_iter()
            .map(|(_, r)| r)
            .filter(|r| {
                r.left() < 150.0
                    && (r.width() - 30.0).abs() < 2.0
                    && (r.height() - 20.0).abs() < 2.0
            })
            .collect();
        swatches.sort_by(|a, b| a.top().total_cmp(&b.top()));
        assert_eq!(swatches.len(), 2, "foreground and background swatches");

        let edit_hex = |ctx: &egui::Context, s: &mut settings::Settings, sel: &mut usize, hex: &str| {
            let field = ctx
                .viewport(|vp| {
                    vp.prev_pass
                        .widgets
                        .layers()
                        .filter(|(layer, _)| layer.order == egui::Order::Foreground)
                        .flat_map(|(_, rects)| rects.iter())
                        .filter(|w| w.enabled && w.sense.click && w.sense.drag && w.sense.focusable)
                        .map(|w| w.interact_rect)
                        .next()
                })
                .expect("hex text field");
            click_at(ctx, s, sel, field.center());
            run_frame(
                ctx,
                s,
                sel,
                vec![egui::Event::Key {
                    key: egui::Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::COMMAND,
                }],
            );
            run_frame(
                ctx,
                s,
                sel,
                vec![egui::Event::Text(hex.to_string())],
            );
        };

        // Foreground picker: type a new hex and confirm with OK.
        click_at(&ctx, &mut s, &mut sel, swatches[0].center());
        edit_hex(&ctx, &mut s, &mut sel, "#A1B2C3");
        assert_eq!(s.colors[0].fg, [0xA1, 0xB2, 0xC3, 255]);
        let mut buttons: Vec<egui::Rect> = clickables(&ctx, egui::Order::Foreground, Some(false))
            .into_iter()
            .map(|(_, r)| r)
            .collect();
        assert!(buttons.len() >= 2);
        let ok = buttons.remove(buttons.len() - 2);
        click_at(&ctx, &mut s, &mut sel, ok.center());
        assert_eq!(s.colors[0].fg, [0xA1, 0xB2, 0xC3, 255]);
        assert!(clickables(&ctx, egui::Order::Foreground, None).is_empty());

        // Background picker: edits preview live, Cancel restores the old bg.
        let old_bg = s.colors[0].bg;
        click_at(&ctx, &mut s, &mut sel, swatches[1].center());
        edit_hex(&ctx, &mut s, &mut sel, "#102030");
        assert_eq!(s.colors[0].bg, [0x10, 0x20, 0x30, 255]);
        let mut buttons: Vec<egui::Rect> = clickables(&ctx, egui::Order::Foreground, Some(false))
            .into_iter()
            .map(|(_, r)| r)
            .collect();
        let cancel = buttons.pop().expect("cancel button");
        click_at(&ctx, &mut s, &mut sel, cancel.center());
        assert_eq!(s.colors[0].bg, old_bg);
        assert!(clickables(&ctx, egui::Order::Foreground, None).is_empty());
    }
}
