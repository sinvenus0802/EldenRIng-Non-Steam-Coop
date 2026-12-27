use eframe::egui;

use crate::app::ErscApp;
use crate::launcher::format_size;
use crate::saves::{backup_save_files, elden_ring_saves_root, open_folder};
use crate::ui::theme::{card, section_title, STATUS_ERR, STATUS_OK, TEXT_MUTED, TEXT_PRIMARY};

pub fn show(app: &mut ErscApp, ui: &mut egui::Ui) {
    section_title(
        ui,
        "Session, Save & Language",
        "Manage matchmaking password, save extension, and custom locale override.",
    );

    card(ui, |ui| {
        ui.label(egui::RichText::new("[PASSWORD]").strong().color(TEXT_PRIMARY));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Session Password:");
            let edit = if app.show_password {
                egui::TextEdit::singleline(&mut app.settings.cooppassword)
            } else {
                egui::TextEdit::singleline(&mut app.settings.cooppassword).password(true)
            };
            if ui.add(edit.desired_width(240.0)).changed() {
                app.settings_dirty = true;
            }
            ui.checkbox(&mut app.show_password, "Show");
        });
        ui.label(
            egui::RichText::new("Everyone in your co-op party must use the exact same password.")
                .small()
                .color(TEXT_MUTED),
        );
    });

    ui.add_space(10.0);

    card(ui, |ui| {
        ui.label(egui::RichText::new("[SAVE]").strong().color(TEXT_PRIMARY));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Save File Extension:");
            if ui
                .add(egui::TextEdit::singleline(&mut app.settings.save_file_extension).desired_width(200.0))
                .changed()
            {
                app.settings_dirty = true;
            }
        });
        let ext = app.settings.save_file_extension.trim();
        let valid = !ext.is_empty()
            && ext.len() <= 120
            && ext.chars().all(|c| c.is_ascii_alphanumeric());
        if valid {
            ui.label(
                egui::RichText::new(format!("✓ Valid extension (.{ext}) — vanilla Elden Ring uses .sl2"))
                    .small()
                    .color(STATUS_OK),
            );
        } else {
            ui.label(
                egui::RichText::new(
                    "✗ Must be 1–120 ASCII alphanumeric characters with no dot or spaces.",
                )
                .small()
                .color(STATUS_ERR),
            );
        }
    });

    ui.add_space(10.0);

    card(ui, |ui| {
        ui.label(egui::RichText::new("[LANGUAGE]").strong().color(TEXT_PRIMARY));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Locale Override:");
            if ui
                .add(
                    egui::TextEdit::singleline(&mut app.settings.mod_language_override)
                        .desired_width(240.0)
                        .hint_text("Leave blank for game default"),
                )
                .changed()
            {
                app.settings_dirty = true;
            }
        });
        ui.label(
            egui::RichText::new("Optional filename (without .json) from SeamlessCoop/locale/.")
                .small()
                .color(TEXT_MUTED),
        );
    });

    ui.add_space(10.0);

    card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Save File Backups")
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            if ui.button("Refresh").clicked() {
                app.refresh_saves();
            }
            if ui.button("Backup All Saves").clicked() {
                match backup_save_files(&app.save_files) {
                    Ok((dir, count)) => {
                        app.set_status(
                            format!("Backed up {count} save file(s) to {}", dir.display()),
                            false,
                        );
                    }
                    Err(e) => app.set_status(e, true),
                }
            }
            if let Some(root) = elden_ring_saves_root() {
                if ui.button("Open Save Folder").clicked() {
                    if let Err(e) = open_folder(&root) {
                        app.set_status(e, true);
                    }
                }
            }
        });
        ui.add_space(4.0);

        if app.save_files.is_empty() {
            ui.label(
                egui::RichText::new(
                    "No .co2/.sl2 save files found in %APPDATA%\\EldenRing.",
                )
                .small()
                .color(TEXT_MUTED),
            );
        } else {
            egui::Grid::new("save_files_grid")
                .num_columns(3)
                .spacing([18.0, 4.0])
                .striped(true)
                .show(ui, |ui| {
                    ui.label(egui::RichText::new("File").small().color(TEXT_MUTED));
                    ui.label(egui::RichText::new("Size").small().color(TEXT_MUTED));
                    ui.label(egui::RichText::new("Path").small().color(TEXT_MUTED));
                    ui.end_row();
                    for s in &app.save_files {
                        ui.monospace(&s.name);
                        ui.label(format_size(s.size_bytes));
                        ui.label(
                            egui::RichText::new(s.path.to_string_lossy())
                                .small()
                                .color(TEXT_MUTED),
                        );
                        ui.end_row();
                    }
                });
        }
    });
}
