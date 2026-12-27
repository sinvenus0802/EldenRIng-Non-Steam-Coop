use eframe::egui::{self, Vec2};

use crate::app::ErscApp;
use crate::installer::{detect_elden_ring_folders, install_seamless_coop, ModInstallStatus};
use crate::ui::theme::{card, gold_button, section_title, STATUS_ERR, STATUS_OK, STATUS_WARN, TEXT_MUTED, TEXT_PRIMARY};

pub fn show(app: &mut ErscApp, ui: &mut egui::Ui) {
    section_title(
        ui,
        "Mod Files Installer",
        "Copy SeamlessCoop/ from your base mod folder into your ELDEN RING\\Game folder without overwriting your settings unless requested.",
    );

    card(ui, |ui| {
        ui.label(
            egui::RichText::new("Source Mod Folder (Base)")
                .strong()
                .color(TEXT_PRIMARY),
        );
        ui.horizontal(|ui| {
            let mut src_str = app.mod_dir.to_string_lossy().to_string();
            let resp = ui.add(
                egui::TextEdit::singleline(&mut src_str)
                    .desired_width((ui.available_width() - 100.0).max(160.0)),
            );
            if resp.changed() {
                app.mod_dir = src_str.into();
                app.save_prefs();
            }
            if ui.button("Browse…").clicked() {
                if let Some(folder) = rfd::FileDialog::new()
                    .set_directory(&app.mod_dir)
                    .pick_folder()
                {
                    app.set_mod_dir(folder);
                }
            }
        });

        ui.add_space(10.0);

        ui.label(
            egui::RichText::new("Target ELDEN RING\\Game Folder")
                .strong()
                .color(TEXT_PRIMARY),
        );
        ui.horizontal(|ui| {
            let mut game_str = app.game_dir.to_string_lossy().to_string();
            let resp = ui.add(
                egui::TextEdit::singleline(&mut game_str)
                    .desired_width((ui.available_width() - 190.0).max(160.0))
                    .hint_text(r"e.g. C:\SteamLibrary\steamapps\common\ELDEN RING\Game"),
            );
            if resp.changed() {
                app.game_dir = game_str.into();
                app.save_prefs();
            }
            if ui.button("Auto-Detect").clicked() {
                let found = detect_elden_ring_folders();
                if let Some(first) = found.into_iter().next() {
                    app.game_dir = first.clone();
                    app.save_prefs();
                    app.set_status(format!("Detected game folder: {}", first.display()), false);
                } else {
                    app.set_status(
                        "Could not auto-detect ELDEN RING\\Game. Use Browse… to pick it manually.",
                        true,
                    );
                }
            }
            if ui.button("Browse…").clicked() {
                let mut dialog = rfd::FileDialog::new();
                if app.game_dir.is_dir() {
                    dialog = dialog.set_directory(&app.game_dir);
                }
                if let Some(folder) = dialog.pick_folder() {
                    app.game_dir = folder;
                    app.save_prefs();
                    app.set_status("Updated target game folder.", false);
                }
            }
        });
    });

    ui.add_space(10.0);

    let status = ModInstallStatus::check(&app.game_dir);

    card(ui, |ui| {
        ui.label(
            egui::RichText::new("Target Folder Status")
                .strong()
                .color(TEXT_PRIMARY),
        );
        ui.add_space(4.0);

        egui::Grid::new("mod_install_status_grid")
            .num_columns(2)
            .spacing([24.0, 6.0])
            .show(ui, |ui| {
                status_row(ui, "eldenring.exe", status.has_game_exe, false);
                status_row(ui, "SeamlessCoop/", status.has_seamless_dir, true);
                status_row(ui, "SeamlessCoop/ersc.dll", status.has_ersc_dll, true);
                status_row(
                    ui,
                    "SeamlessCoop/ersc_settings.ini",
                    status.has_settings_ini,
                    false,
                );
                status_row(ui, "SeamlessCoop/locale/", status.has_locale_dir, false);
                status_row(
                    ui,
                    "SeamlessCoop/crashpad/crashpad_handler.exe",
                    status.has_crashpad,
                    false,
                );
            });
    });

    ui.add_space(10.0);

    card(ui, |ui| {
        ui.checkbox(
            &mut app.overwrite_settings_on_install,
            "Overwrite existing ersc_settings.ini in the game folder",
        );
        ui.label(
            egui::RichText::new(
                "Leave unchecked to preserve your existing co-op password and scaling settings when updating mod files.",
            )
            .small()
            .color(TEXT_MUTED),
        );
        ui.add_space(8.0);

        if gold_button(
            ui,
            "Install SeamlessCoop Files",
            Vec2::new(230.0, 38.0),
        )
        .clicked()
        {
            match install_seamless_coop(
                &app.mod_dir,
                &app.game_dir,
                app.overwrite_settings_on_install,
            ) {
                Ok(count) => {
                    app.set_status(
                        format!(
                            "Installed {count} file(s) into {}\\SeamlessCoop.",
                            app.game_dir.display()
                        ),
                        false,
                    );
                }
                Err(e) => {
                    app.set_status(format!("Install failed: {e}"), true);
                }
            }
        }
    });
}

fn status_row(ui: &mut egui::Ui, label: &str, ok: bool, required: bool) {
    ui.monospace(label);
    if ok {
        ui.label(egui::RichText::new("● Present").color(STATUS_OK));
    } else if required {
        ui.label(egui::RichText::new("● Missing").color(STATUS_ERR));
    } else {
        ui.label(egui::RichText::new("○ Not found").color(STATUS_WARN));
    }
    ui.end_row();
}
