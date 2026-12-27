use eframe::egui;

use crate::app::ErscApp;
use crate::ui::theme::{card, section_title, TEXT_MUTED, TEXT_PRIMARY};

pub fn show(app: &mut ErscApp, ui: &mut egui::Ui) {
    section_title(
        ui,
        "Locale Editor",
        "Inspect and edit Seamless Co-op JSON text strings inside SeamlessCoop/locale/.",
    );

    card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("File:").strong().color(TEXT_PRIMARY));
            egui::ComboBox::from_id_salt("locale_file_combo")
                .selected_text(app.locale.file_name())
                .width(220.0)
                .show_ui(ui, |ui| {
                    let files = app.locale_files.clone();
                    for path in files {
                        let name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("unknown.json")
                            .to_string();
                        let selected = app.locale.path.as_ref() == Some(&path);
                        if ui.selectable_label(selected, name).clicked() {
                            app.load_locale(&path);
                        }
                    }
                });

            ui.add(
                egui::TextEdit::singleline(&mut app.locale_filter)
                    .hint_text("Filter by key or text…")
                    .desired_width(220.0),
            );

            if ui
                .add_enabled(app.locale.dirty, egui::Button::new("Save Locale"))
                .clicked()
            {
                app.save_locale();
            }
        });
    });

    ui.add_space(10.0);

    if app.locale.entries.is_empty() {
        card(ui, |ui| {
            ui.label(
                egui::RichText::new("No locale entries loaded. Verify SeamlessCoop/locale/*.json exists.")
                    .color(TEXT_MUTED),
            );
        });
        return;
    }

    let filter = app.locale_filter.to_ascii_lowercase();

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let mut dirty = false;
            for (key, value) in &mut app.locale.entries {
                if !filter.is_empty()
                    && !key.to_ascii_lowercase().contains(&filter)
                    && !value.to_ascii_lowercase().contains(&filter)
                {
                    continue;
                }

                card(ui, |ui| {
                    ui.monospace(egui::RichText::new(key.as_str()).small().color(TEXT_MUTED));
                    let lines = value.lines().count().clamp(1, 5);
                    let resp = ui.add(
                        egui::TextEdit::multiline(value)
                            .desired_rows(lines)
                            .desired_width(f32::INFINITY),
                    );
                    if resp.changed() {
                        dirty = true;
                    }
                });
                ui.add_space(6.0);
            }
            if dirty {
                app.locale.dirty = true;
            }
        });
}
