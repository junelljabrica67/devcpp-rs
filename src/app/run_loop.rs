//! eframe application run loop.

use super::*;

impl eframe::App for App {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, input: &mut egui::RawInput) {
        input.events.append(&mut self.events);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll(ctx);
        self.poll_debugger();
        self.poll_runner();
        self.autosave_tick();
        if self.settings.autosave_enabled {
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
        if self.options.is_none() && self.prompt.is_none() {
            let zoom = ctx.input(|i| i.zoom_delta());
            if (zoom - 1.0).abs() > 1e-4 {
                let new_size = (self.settings.font_size * zoom).clamp(6.0, 40.0);
                let snapped = (new_size * 2.0).round() / 2.0;
                if snapped != self.settings.font_size {
                    self.settings.font_size = snapped;
                    let _ = self.settings.save();
                }
            }
        }
        let mut action = self.shortcut_action(ctx);
        self.main_window(ctx, &mut action);

        if let Some(a) = action {
            self.act(ctx, a);
            ctx.request_repaint();
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            if self.force_quit {
                self.stop_activity();
                self.quitting = true;
            } else {
                let done = self.shutdown();
                // An answer is only meant for the shutdown it was given to.
                self.pending_answer = None;
                if done {
                    self.persist_ui_context(ctx);
                    let _ = self.settings.save();
                    self.stop_activity();
                    self.quitting = true;
                } else {
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                }
            }
        }
        self.sync_window_title(ctx);
        crate::memory::trim_periodically();
    }
}

impl App {
    /// Sends the window title to the OS only when it changed: the command
    /// itself schedules a repaint, so sending it every frame would keep the
    /// application repainting (and using CPU) forever.
    fn sync_window_title(&mut self, ctx: &egui::Context) {
        let title = self
            .tabs
            .get(self.active)
            .map_or("DevCpp-RS".into(), |t| format!("{} - DevCpp-RS", t.name));
        if title != self.window_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.window_title = title;
        }
    }

    /// Checks configured keyboard shortcuts and returns the triggered action.
    fn shortcut_action(&mut self, ctx: &egui::Context) -> Option<Action> {
        if self.prompt.is_some() || self.options.is_some() || self.confirm.is_some() {
            return None;
        }
        let shortcuts = if self.settings.shortcuts.is_empty() {
            default_shortcuts()
        } else {
            self.settings.shortcuts.clone()
        };
        for (name, key_text) in shortcuts {
            let (Some((modifiers, key)), Some(shortcut_action)) =
                (parse_shortcut(&key_text), action_for_shortcut(&name))
            else {
                continue;
            };
            if ctx.input_mut(|i| i.consume_key(modifiers, key)) {
                return Some(shortcut_action);
            }
        }
        None
    }
}
