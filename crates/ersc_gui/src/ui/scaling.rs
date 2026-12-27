use eframe::egui;

use crate::app::ErscApp;
use crate::ui::theme::{card, section_title, TEXT_MUTED, TEXT_PRIMARY};

pub fn show(app: &mut ErscApp, ui: &mut egui::Ui) {
    section_title(
        ui,
        "Enemy & Boss Scaling",
        "Percentage scaling added per additional player in the session ([SCALING]).",
    );

    card(ui, |ui| {
        ui.label(egui::RichText::new("Regular Enemies").strong().color(TEXT_PRIMARY));
        ui.add_space(4.0);

        let mut changed = false;
        changed |= scaling_slider(
            ui,
            "Health scaling (%)",
            &mut app.settings.enemy_health_scaling,
            0..=300,
            "Default: 35%",
        );
        changed |= scaling_slider(
            ui,
            "Damage scaling (%)",
            &mut app.settings.enemy_damage_scaling,
            0..=200,
            "Default: 0%",
        );
        changed |= scaling_slider(
            ui,
            "Posture scaling (%)",
            &mut app.settings.enemy_posture_scaling,
            0..=200,
            "Default: 15%",
        );

        if changed {
            app.settings_dirty = true;
        }
    });

    ui.add_space(10.0);

    card(ui, |ui| {
        ui.label(egui::RichText::new("Bosses").strong().color(TEXT_PRIMARY));
        ui.add_space(4.0);

        let mut changed = false;
        changed |= scaling_slider(
            ui,
            "Health scaling (%)",
            &mut app.settings.boss_health_scaling,
            0..=500,
            "Default: 100%",
        );
        changed |= scaling_slider(
            ui,
            "Damage scaling (%)",
            &mut app.settings.boss_damage_scaling,
            0..=200,
            "Default: 0%",
        );
        changed |= scaling_slider(
            ui,
            "Posture scaling (%)",
            &mut app.settings.boss_posture_scaling,
            0..=200,
            "Default: 20%",
        );

        if changed {
            app.settings_dirty = true;
        }
    });

    ui.add_space(10.0);

    card(ui, |ui| {
        ui.label(egui::RichText::new("Quick Presets").strong().color(TEXT_PRIMARY));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.button("Seamless Default").clicked() {
                app.settings.enemy_health_scaling = 35;
                app.settings.enemy_damage_scaling = 0;
                app.settings.enemy_posture_scaling = 15;
                app.settings.boss_health_scaling = 100;
                app.settings.boss_damage_scaling = 0;
                app.settings.boss_posture_scaling = 20;
                app.settings_dirty = true;
                app.set_status("Applied default scaling preset.", false);
            }
            if ui.button("No Scaling (0%)").clicked() {
                app.settings.enemy_health_scaling = 0;
                app.settings.enemy_damage_scaling = 0;
                app.settings.enemy_posture_scaling = 0;
                app.settings.boss_health_scaling = 0;
                app.settings.boss_damage_scaling = 0;
                app.settings.boss_posture_scaling = 0;
                app.settings_dirty = true;
                app.set_status("Applied zero scaling preset.", false);
            }
            if ui.button("Hardcore (+50% dmg)").clicked() {
                app.settings.enemy_health_scaling = 75;
                app.settings.enemy_damage_scaling = 50;
                app.settings.enemy_posture_scaling = 35;
                app.settings.boss_health_scaling = 150;
                app.settings.boss_damage_scaling = 50;
                app.settings.boss_posture_scaling = 40;
                app.settings_dirty = true;
                app.set_status("Applied hardcore scaling preset.", false);
            }
        });
    });
}

fn scaling_slider(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut i32,
    range: std::ops::RangeInclusive<i32>,
    hint: &str,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.add_sized([150.0, 20.0], egui::Label::new(label));
        if ui.add(egui::Slider::new(value, range).suffix("%")).changed() {
            changed = true;
        }
        ui.label(egui::RichText::new(hint).small().color(TEXT_MUTED));
    });
    changed
}
