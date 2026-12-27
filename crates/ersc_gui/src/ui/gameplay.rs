use eframe::egui;

use crate::app::ErscApp;
use crate::config::OverheadDisplay;
use crate::ui::theme::{card, section_title, TEXT_MUTED, TEXT_PRIMARY};

pub fn show(app: &mut ErscApp, ui: &mut egui::Ui) {
    section_title(
        ui,
        "Gameplay",
        "Configure multiplayer rules, overhead player display, and boot behavior ([GAMEPLAY]).",
    );

    card(ui, |ui| {
        ui.label(egui::RichText::new("Multiplayer Rules").strong().color(TEXT_PRIMARY));
        ui.add_space(4.0);

        let mut changed = false;
        changed |= toggle_row(
            ui,
            &mut app.settings.allow_invaders,
            "Allow Invaders",
            "Other players can invade your world uninvited (allow_invaders).",
        );
        changed |= toggle_row(
            ui,
            &mut app.settings.death_debuffs,
            "Death Debuffs (Rot Essence)",
            "Acquire Rot Essence debuffs on death until resting at a Site of Grace (death_debuffs).",
        );
        changed |= toggle_row(
            ui,
            &mut app.settings.allow_summons,
            "Allow Spirit Summons",
            "Spirit ashes can aid your party in multiplayer (allow_summons).",
        );
        changed |= toggle_row(
            ui,
            &mut app.settings.always_spectate_on_death,
            "Always Spectate on Death",
            "Spectate teammates after death even outside boss fights/invasions (always_spectate_on_death).",
        );

        if changed {
            app.settings_dirty = true;
        }
    });

    ui.add_space(10.0);

    card(ui, |ui| {
        ui.label(egui::RichText::new("Display & Boot").strong().color(TEXT_PRIMARY));
        ui.add_space(4.0);

        let mut changed = false;

        ui.horizontal(|ui| {
            ui.label("Overhead Player Display:");
            egui::ComboBox::from_id_salt("overhead_display_combo")
                .selected_text(app.settings.overhead_player_display.label())
                .width(220.0)
                .show_ui(ui, |ui| {
                    for mode in OverheadDisplay::ALL {
                        if ui
                            .selectable_value(
                                &mut app.settings.overhead_player_display,
                                mode,
                                mode.label(),
                            )
                            .changed()
                        {
                            changed = true;
                        }
                    }
                });
        });
        ui.add_space(4.0);

        changed |= toggle_row(
            ui,
            &mut app.settings.skip_splash_screens,
            "Skip Splash Screens",
            "Skip intro logos when booting the game (skip_splash_screens).",
        );
        changed |= toggle_row(
            ui,
            &mut app.settings.append_steam_id_to_players,
            "Append Steam ID to Overhead Name",
            "Useful for identifying and blocking cheaters (append_steam_id_to_players).",
        );

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Default Boot Master Volume:");
            if ui
                .add(egui::Slider::new(
                    &mut app.settings.default_boot_master_volume,
                    0..=10,
                ))
                .changed()
            {
                changed = true;
            }
            ui.label(
                egui::RichText::new("(0 = Mute, 10 = Max)")
                    .small()
                    .color(TEXT_MUTED),
            );
        });

        if changed {
            app.settings_dirty = true;
        }
    });
}

fn toggle_row(ui: &mut egui::Ui, value: &mut bool, label: &str, description: &str) -> bool {
    let mut changed = false;
    ui.vertical(|ui| {
        if ui.checkbox(value, egui::RichText::new(label).strong()).changed() {
            changed = true;
        }
        ui.label(egui::RichText::new(description).small().color(TEXT_MUTED));
    });
    ui.add_space(2.0);
    changed
}
