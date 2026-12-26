//! Connection and global settings. Only bytes whose meaning was checked on hardware are shown.

use crate::fonts::{self, Role, FONTS};
use crate::help::{global, Help};
use crate::theme::{self, pal};
use crate::widgets::{card, centered, row, row_min};
use crate::{App, Command, Globals};
use eframe::egui::{self, Rect, RichText, Sense, Ui};

const PROGRAM_CHANGE: [&str; 4] = ["RX", "TX", "RX-TX", "None"];
const CONTROL: [&str; 3] = ["Off", "CC", "NRPN"];
const PEDAL: [&str; 7] = ["Foot Ctrl", "Mod Wheel", "Breath", "Volume", "Expression", "Porta Time", "Aftertouch"];
const SUSTAIN: [&str; 10] = [
    "Norm-Open", "Norm-Closed", "Tap N.O.", "Tap N.C.", "Arp+Gate", "Arp-Gate", "Seq+Gate",
    "Seq-Gate", "Arp&Seq+Gate", "Arp&Seq-Gate",
];
const PEDAL_MODE: [&str; 2] = ["Sustain", "Sostenuto"];
const BEND_MODE: [&str; 2] = ["All", "Held"];
pub const VCA_MODE: [&str; 2] = ["Transparent", "Ballsy"];

/// (title, offset of its RX channel byte, thru switches)
const PORTS: [(&str, usize, &[(usize, &str)]); 3] = [
    ("MIDI", 4, &[(8, "Soft thru"), (9, "MIDI → USB"), (10, "MIDI → WiFi")]),
    ("USB", 12, &[(16, "USB → MIDI"), (17, "USB → WiFi")]),
    ("WIFI", 19, &[(23, "WiFi → MIDI"), (24, "WiFi → USB")]),
];

impl App {
    /// The look of this app. Nothing here is sent to the synth.
    fn appearance(&mut self, ui: &mut Ui, width: f32, height: f32) {
        heading(ui, "THIS APP");
        let (area, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
        let before = (self.prefs.theme, self.prefs.fonts.clone());
        card(ui, area, "APPEARANCE", width - 24.0, |ui| {
            egui::Grid::new("appearance").num_columns(3).spacing([16.0, 6.0]).show(ui, |ui| {
                ui.label("Color theme");
                let name = theme::THEMES.iter().find(|t| t.0 == before.0).map_or("", |t| t.1);
                egui::ComboBox::from_id_salt("theme")
                    .width(220.0)
                    .selected_text(name)
                    .show_ui(ui, |ui| {
                        for (value, name) in theme::THEMES {
                            ui.selectable_value(&mut self.prefs.theme, value, name);
                        }
                    })
                    .response
                    .help("Color theme of the app.");
                ui.end_row();

                for (label, role, sample, help) in [
                    ("Title font", Role::Title, "VCF  LFO 1  MODULATION MATRIX", "Font of section titles and headings."),
                    ("Interface font", Role::Interface, "Pitch mod  Bass boost  Up In Clouds", "Font of labels, buttons, lists and preset names."),
                    ("Readout font", Role::Readout, "247  -128  3/128  -9.00 dB", "Font of values, numbers and effect screens."),
                ] {
                    ui.label(label);
                    let chosen = self.prefs.fonts.get_mut(role);
                    let current = FONTS.iter().find(|f| f.name == chosen.as_str()).unwrap_or(&FONTS[0]).name;
                    egui::ComboBox::from_id_salt(label)
                        .width(220.0)
                        .height(580.0)
                        .selected_text(RichText::new(current).family(fonts::family(current)))
                        .show_ui(ui, |ui| {
                            ui.set_min_width(300.0);
                            for font in &FONTS {
                                let text = RichText::new(font.name).family(fonts::family(font.name));
                                let item = ui.selectable_label(current == font.name, text).help(font.note);
                                if item.clicked() {
                                    *chosen = font.name.to_owned();
                                }
                            }
                        })
                        .response
                        .help(help);
                    ui.label(RichText::new(sample).family(fonts::family(current)));
                    ui.end_row();
                }
            });
            ui.add_space(6.0);
            if ui.button("Original fonts").help("Go back to the fonts the app started with.").clicked() {
                self.prefs.fonts = Default::default();
            }
        });
        if self.prefs.theme != before.0 {
            theme::apply(ui.ctx(), self.prefs.theme);
        }
        if self.prefs.fonts != before.1 {
            fonts::apply(ui.ctx(), &self.prefs.fonts);
        }
        if self.prefs.theme != before.0 || self.prefs.fonts != before.1 {
            self.save_prefs();
        }
    }

    pub fn settings_page(&mut self, ui: &mut Ui) {
        const GAP: f32 = 8.0;
        const HEIGHTS: [f32; 3] = [96.0, 250.0, 214.0];
        const APPEARANCE: f32 = 190.0;
        const UPDATES: f32 = 110.0;
        const PORT_ROW: [f32; 3] = [320.0, 320.0, 320.0];
        const LOWER_ROW: [f32; 4] = [260.0, 260.0, 180.0, 200.0];
        let view = ui.available_size();
        let available = view.x - ui.spacing().scroll.allocated_width();
        egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
            centered(ui, view, |ui| {
                let width = available.clamp(row_min(GAP, &LOWER_ROW).max(row_min(GAP, &PORT_ROW)), 1120.0);
                self.appearance(ui, width, APPEARANCE);
                ui.add_space(GAP);
                let (area, _) = ui.allocate_exact_size(egui::vec2(width, UPDATES), Sense::hover());
                self.update_card(ui, area);
                ui.add_space(GAP);
                heading(ui, "SYNTH");
                let height = HEIGHTS.iter().sum::<f32>() + GAP * 2.0;
                let (area, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());

                let top = Rect::from_min_size(area.min, egui::vec2(width, HEIGHTS[0]));
                card(ui, top, "CONNECTION", width - 20.0, |ui| {
                    ui.label(self.port.as_deref().unwrap_or("Not connected"));
                    ui.horizontal(|ui| {
                        if ui.button("Reconnect").help("Look for the synth again.").clicked() {
                            self.midi.send(Command::Reconnect);
                        }
                        if ui.add_enabled(self.ready(), egui::Button::new("Re-read all presets")).help("Read all presets from the synth again.").clicked() {
                            self.start_scan();
                        }
                        if ui.add_enabled(self.ready(), egui::Button::new("Re-read settings")).help("Read the global settings from the synth again.").clicked() {
                            self.midi.send(Command::ReadGlobals);
                        }
                    });
                });

                let ready = self.ready();
                let second = area.min + egui::vec2(0.0, HEIGHTS[0] + GAP);
                let Some(globals) = &mut self.globals else {
                    let message = RichText::new("Waiting for the global settings from the synth…").weak();
                    ui.put(Rect::from_min_size(second, egui::vec2(width, 30.0)), egui::Label::new(message));
                    return;
                };
                let before = globals.clone();
                ui.add_enabled_ui(ready, |ui| {
                    let ports = row(second, width, HEIGHTS[1], GAP, &PORT_ROW);
                    for ((title, base, thrus), rect) in PORTS.into_iter().zip(ports) {
                        card(ui, rect, title, rect.width() - 24.0, |ui| {
                            number(ui, globals, base, "RX channel (0 = all)", 0, 16, 0);
                            number(ui, globals, base + 1, "TX channel", 1, 16, 0);
                            list(ui, globals, base + 2, "Program change", &PROGRAM_CHANGE);
                            list(ui, globals, base + 3, "Control", &CONTROL);
                            for &(offset, label) in thrus {
                                switch(ui, globals, offset, label);
                            }
                        });
                    }
                    let third = second + egui::vec2(0.0, HEIGHTS[1] + GAP);
                    let lower = row(third, width, HEIGHTS[2], GAP, &LOWER_ROW);
                    card(ui, lower[0], "KEYBOARD", lower[0].width() - 24.0, |ui| {
                        number(ui, globals, 53, "Transpose", -48, 48, 48);
                        number(ui, globals, 31, "Master tune", -128, 127, 128);
                        list(ui, globals, 54, "Pitch bend mode", &BEND_MODE);
                        switch(ui, globals, 50, "Key range on");
                        note(ui, globals, 51, "Lowest note");
                        note(ui, globals, 52, "Highest note");
                    });
                    card(ui, lower[1], "PEDALS", lower[1].width() - 24.0, |ui| {
                        list(ui, globals, 32, "Pedal", &PEDAL);
                        list(ui, globals, 33, "Sustain input", &SUSTAIN);
                        list(ui, globals, 44, "Pedal mode", &PEDAL_MODE);
                        ui.add_space(12.0);
                        let hint = "Set USB control to NRPN to see knob moves on the synth here.";
                        ui.label(RichText::new(hint).small().weak());
                    });
                    card(ui, lower[2], "POLY CHAIN", lower[2].width() - 24.0, |ui| {
                        switch(ui, globals, 48, "Poly chain on");
                        ui.add_enabled_ui(globals.0.get(48) == Some(&1), |ui| switch(ui, globals, 49, "Program link"));
                    });
                    card(ui, lower[3], "SOUND", lower[3].width() - 24.0, |ui| {
                        list(ui, globals, 47, "VCA mode", &VCA_MODE);
                    });
                });
                // Send once a drag has ended rather than for every value passed.
                let id = egui::Id::unique("globals-dirty");
                if *globals != before {
                    ui.data_mut(|d| d.insert_temp(id, true));
                }
                let original = egui::Id::unique("globals-original");
                if *globals != before {
                    ui.data_mut(|d| d.get_temp_mut_or_insert_with(original, || before.0.clone()).len());
                }
                if !ui.input(|i| i.pointer.any_down()) && ui.data_mut(|d| d.remove_temp::<bool>(id)).unwrap_or(false) {
                    let old = ui.data_mut(|d| d.remove_temp::<Vec<u8>>(original)).unwrap_or_default();
                    let changes: Vec<(usize, u8)> =
                        globals.0.iter().enumerate().filter(|(i, v)| old.get(*i) != Some(*v)).map(|(i, v)| (i, *v)).collect();
                    self.midi.send(Command::SetGlobals(changes));
                    self.set_status("Settings sent to the synth.", false);
                }
            });
        });
    }
}

/// Names the two halves of the page: this app, and the synth.
fn heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).family(fonts::title()).size(16.0).color(pal().accent));
}

fn number(ui: &mut Ui, g: &mut Globals, offset: usize, label: &str, min: i16, max: i16, zero: i16) {
    let Some(byte) = g.0.get_mut(offset) else { return };
    let mut value = *byte as i16 - zero;
    ui.horizontal(|ui| {
        ui.label(label);
        if ui.add(egui::DragValue::new(&mut value).range(min..=max).speed(0.2)).help(global(offset)).changed() {
            *byte = (value + zero) as u8;
        }
    });
}

fn list(ui: &mut Ui, g: &mut Globals, offset: usize, label: &str, names: &[&str]) {
    let Some(byte) = g.0.get_mut(offset) else { return };
    ui.horizontal(|ui| {
        ui.label(label);
        egui::ComboBox::from_id_salt(("global", offset))
            .height(320.0)
            .selected_text(names.get(*byte as usize).copied().unwrap_or("?"))
            .show_ui(ui, |ui| {
                for (i, name) in names.iter().enumerate() {
                    ui.selectable_value(byte, i as u8, *name);
                }
            }).response.help(global(offset));
    });
}

fn switch(ui: &mut Ui, g: &mut Globals, offset: usize, label: &str) {
    let Some(byte) = g.0.get_mut(offset) else { return };
    let mut on = *byte != 0;
    if ui.checkbox(&mut on, label).help(global(offset)).changed() {
        *byte = on as u8;
    }
}

fn note(ui: &mut Ui, g: &mut Globals, offset: usize, label: &str) {
    const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    let Some(byte) = g.0.get_mut(offset) else { return };
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(
            egui::DragValue::new(byte)
                .range(0..=127)
                .speed(0.2)
                .custom_formatter(|v, _| format!("{}{}", NAMES[v as usize % 12], v as i32 / 12 - 2)),
        )
        .help(global(offset));
    });
}
