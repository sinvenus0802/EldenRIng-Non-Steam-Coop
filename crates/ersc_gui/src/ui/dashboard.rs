use eframe::egui::{self, Vec2};

use crate::app::ErscApp;
use crate::installer::detect_elden_ring_folders;
use crate::ui::theme::{
    card, glass_button, gold_button, section_title, status_pill, STATUS_ERR, STATUS_OK,
    STATUS_WARN, TEXT_MUTED, TEXT_PRIMARY,
};

pub fn show(app: &mut ErscApp, ui: &mut egui::Ui) {
    section_title(ui, "Overview", "Play vanilla Elden Ring or Seamless Co-op in one click.");

    let has_launcher = app.mod_dir.join("ersc_launcher.exe").is_file()
        || (!app.game_dir.as_os_str().is_empty()
            && app.game_dir.join("ersc_launcher.exe").is_file());
    let has_game_exe = app.mod_dir.join("eldenring.exe").is_file()
        || (!app.game_dir.as_os_str().is_empty()
            && app.game_dir.join("eldenring.exe").is_file());
    let has_mod_dll = app.mod_dir.join("SeamlessCoop").join("ersc.dll").is_file()
        || (!app.game_dir.as_os_str().is_empty()
            && app.game_dir.join("SeamlessCoop").join("ersc.dll").is_file());
    let can_launch = has_launcher && has_game_exe;

    // Hero launch card
    card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new("Ready to Play")
                        .size(16.0)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if has_game_exe {
                        status_pill(ui, "Game Found", STATUS_OK);
                    } else {
                        status_pill(ui, "Game Missing", STATUS_WARN);
                    }
                    if has_mod_dll {
                        status_pill(ui, "Mod Ready", STATUS_OK);
                    } else {
                        status_pill(ui, "Mod Missing", STATUS_ERR);
                    }
                    if app.bridge.is_running() {
                        status_pill(ui, "Bridge Active", STATUS_OK);
                    } else {
                        status_pill(ui, "Auto-Bridge", crate::ui::theme::ACCENT);
                    }
                });
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let coop_resp = ui.add_enabled_ui(can_launch, |ui| {
                    gold_button(ui, "▶  Seamless Co-op", Vec2::new(160.0, 42.0))
                });
                if coop_resp.inner.clicked() {
                    app.launch_mod();
                }

                ui.add_space(6.0);

                let vanilla_resp = ui.add_enabled_ui(has_game_exe, |ui| {
                    glass_button(ui, "Play Vanilla", Vec2::new(130.0, 42.0))
                });
                if vanilla_resp.inner.clicked() {
                    app.launch_vanilla();
                }
            });
        });

        if !has_game_exe {
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("Select your ELDEN RING\\Game folder below or tap Auto-Detect.")
                    .small()
                    .color(STATUS_WARN),
            );
        }
    });

    ui.add_space(12.0);

    // Compact paths card
    card(ui, |ui| {
        ui.label(egui::RichText::new("Folders").strong().color(TEXT_PRIMARY));
        ui.add_space(6.0);

        ui.label(egui::RichText::new("Mod Folder").small().color(TEXT_MUTED));
        ui.horizontal(|ui| {
            let mut editable = app.mod_dir.to_string_lossy().to_string();
            let resp = ui.add(
                egui::TextEdit::singleline(&mut editable)
                    .desired_width((ui.available_width() - 180.0).max(140.0)),
            );
            if resp.changed() {
                app.mod_dir = editable.into();
            }
            if ui.button("Browse").clicked() {
                if let Some(folder) = rfd::FileDialog::new()
                    .set_directory(&app.mod_dir)
                    .pick_folder()
                {
                    app.set_mod_dir(folder);
                }
            }
            if ui.button("Reload").clicked() {
                app.reload_all();
            }
        });

        ui.add_space(6.0);
        ui.label(
            egui::RichText::new("ELDEN RING\\Game Folder")
                .small()
                .color(TEXT_MUTED),
        );
        ui.horizontal(|ui| {
            let mut game_edit = app.game_dir.to_string_lossy().to_string();
            let resp = ui.add(
                egui::TextEdit::singleline(&mut game_edit)
                    .desired_width((ui.available_width() - 190.0).max(140.0))
                    .hint_text("Folder containing eldenring.exe"),
            );
            if resp.changed() {
                app.game_dir = game_edit.into();
                app.save_prefs();
            }
            if ui.button("Auto-Detect").clicked() {
                if let Some(found) = detect_elden_ring_folders().into_iter().next() {
                    app.game_dir = found.clone();
                    app.save_prefs();
                    app.set_status(format!("Detected {}", found.display()), false);
                } else {
                    app.set_status("Could not auto-detect ELDEN RING\\Game.", true);
                }
            }
            if ui.button("Browse").clicked() {
                let mut dlg = rfd::FileDialog::new();
                if app.game_dir.is_dir() {
                    dlg = dlg.set_directory(&app.game_dir);
                }
                if let Some(folder) = dlg.pick_folder() {
                    app.game_dir = folder;
                    app.save_prefs();
                }
            }
        });
    });

    ui.add_space(12.0);

    // Subtle secondary actions
    ui.horizontal(|ui| {
        if ui.button("Save Settings").clicked() {
            app.save_settings();
        }
        if ui.button("Restore Defaults").clicked() {
            app.settings = crate::config::ErscSettings::default();
            app.settings_dirty = true;
            app.set_status("Defaults loaded (not yet saved).", false);
        }
    });
}
