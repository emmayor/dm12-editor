//! Two panes for copying presets between the synth's banks and banks kept on this computer.

use crate::help::Help;
use crate::browser::category_color;
use crate::library::{data_dir, LocalBank};
use crate::protocol::{Program, BANKS, CATEGORIES};
use crate::theme::pal;
use crate::{bank_letter, slot_label, App, Pending, PROGRAMS};
use eframe::egui::{self, Align2, Color32, FontId, Sense, Ui};

#[derive(Clone, Copy, PartialEq)]
enum Source {
    Synth(usize),
    Local(usize),
}

#[derive(Clone, Copy)]
struct Pane {
    source: Source,
    selected: usize,
}

pub struct State {
    panes: [Pane; 2],
}

impl Default for State {
    fn default() -> Self {
        Self {
            panes: [
                Pane { source: Source::Synth(0), selected: 0 },
                Pane { source: Source::Synth(1), selected: 0 },
            ],
        }
    }
}

impl State {
    /// Keeps the panes pointing at the right banks after one is deleted.
    pub fn bank_removed(&mut self, index: usize) {
        for pane in &mut self.panes {
            match pane.source {
                Source::Local(i) if i == index => pane.source = Source::Synth(0),
                Source::Local(i) if i > index => pane.source = Source::Local(i - 1),
                _ => {}
            }
        }
    }
}

impl App {
    pub fn manager_page(&mut self, ui: &mut Ui) {
        let width = (ui.available_width() - 130.0) / 2.0;
        let height = ui.available_height();
        ui.horizontal_top(|ui| {
            ui.allocate_ui(egui::vec2(width, height), |ui| self.pane(ui, 0, width));
            ui.vertical(|ui| {
                ui.set_width(110.0);
                ui.add_space(height * 0.3);
                for (label, from, to) in [("Copy  →", 0, 1), ("←  Copy", 1, 0)] {
                    if ui.add_sized([106.0, 28.0], egui::Button::new(label)).help(if from == 0 { "Copy the left pane's selected preset to the right pane's slot." } else { "Copy the right pane's selected preset to the left pane's slot." }).clicked() {
                        self.copy_preset(from, to);
                    }
                }
                ui.add_space(16.0);
                for (label, from, to) in [("Copy bank  →", 0, 1), ("←  Copy bank", 1, 0)] {
                    if ui.add_sized([106.0, 28.0], egui::Button::new(label)).help(if from == 0 { "Copy the whole left bank over the right one." } else { "Copy the whole right bank over the left one." }).clicked() {
                        self.copy_bank(from, to);
                    }
                }
            });
            ui.allocate_ui(egui::vec2(width, height), |ui| self.pane(ui, 1, width));
        });
    }

    fn source_name(&self, source: Source) -> String {
        match source {
            Source::Synth(b) => format!("Synth bank {}", bank_letter(b)),
            Source::Local(i) => self.library.banks.get(i).map_or_else(String::new, |b| b.name.clone()),
        }
    }

    fn preset(&self, source: Source, i: usize) -> Option<Program> {
        match source {
            Source::Synth(b) => self.library.programs[b * PROGRAMS + i].clone(),
            Source::Local(n) => self.library.banks.get(n)?.get(i),
        }
    }

    fn pane(&mut self, ui: &mut Ui, side: usize, width: f32) {
        ui.vertical(|ui| {
            ui.set_width(width);
            let mut source = self.manager.panes[side].source;
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt(("source", side))
                    .width(200.0)
                    .height(480.0)
                    .selected_text(self.source_name(source))
                    .show_ui(ui, |ui| {
                        let synth = (0..BANKS).map(Source::Synth);
                        let local = (0..self.library.banks.len()).map(Source::Local);
                        for s in synth.chain(local) {
                            ui.selectable_value(&mut source, s, self.source_name(s));
                        }
                    }).response.help("Which bank this pane shows: one on the synth or one kept on this computer.");
                if let Source::Local(i) = source {
                    if let Some(bank) = self.library.banks.get_mut(i) {
                        let name = ui.add(egui::TextEdit::singleline(&mut bank.name).desired_width(140.0)).help("Name of this local bank.");
                        if name.lost_focus() {
                            self.save_library();
                        }
                    }
                }
            });
            self.manager.panes[side].source = source;
            self.bank_buttons(ui, side);
            self.preset_list(ui, side);
        });
    }

    fn bank_buttons(&mut self, ui: &mut Ui, side: usize) {
        let Pane { source, selected } = self.manager.panes[side];
        ui.horizontal_wrapped(|ui| {
            if ui.button("New").help("New empty local bank.").clicked() {
                let name = format!("Local bank {}", self.library.banks.len() + 1);
                self.add_bank(side, LocalBank::new(name));
            }
            if ui.button("Duplicate").help("Copy this bank into a new local bank.").clicked() {
                let mut bank = LocalBank::new(format!("{} copy", self.source_name(source)));
                for i in 0..PROGRAMS {
                    bank.set(i, self.preset(source, i).as_ref());
                }
                self.add_bank(side, bank);
            }
            if ui.button("Import .syx").help("Add the presets of a SysEx file as a local bank.").clicked() {
                self.import(side);
            }
            if ui.button("Export .syx").help("Save this bank to a SysEx file.").clicked() {
                self.export(source);
            }
            if let Source::Local(n) = source {
                if ui.button("Delete bank").help("Delete this local bank, after asking.").clicked() {
                    let message = format!("Delete the local bank \"{}\"?", self.source_name(source));
                    self.confirm = Some((message, Pending::DeleteBank(n)));
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("Save current here").help("Write the preset being edited into the selected slot.").clicked() {
                if let Some(edit) = self.edit.clone() {
                    self.put(source, selected, edit);
                }
            }
            if ui.button("Favorite").help("Mark or unmark the selected synth slot as a favorite.").clicked() {
                if let Source::Synth(b) = source {
                    self.toggle_favorite(b * PROGRAMS + selected);
                }
            }
            if let Source::Local(n) = source {
                if ui.button("Clear slot").help("Empty the selected slot of this local bank, after asking.").clicked() {
                    let message = format!("Remove preset {} from this local bank?", selected + 1);
                    self.confirm = Some((message, Pending::ClearSlot(n, selected)));
                }
            }
        });
    }

    fn preset_list(&mut self, ui: &mut Ui, side: usize) {
        let Pane { source, mut selected } = self.manager.panes[side];
        let mut clicked = None;
        egui::ScrollArea::vertical().id_salt(("list", side)).auto_shrink(false).show_rows(
            ui,
            22.0,
            PROGRAMS,
            |ui, rows| {
                for i in rows {
                    let (rect, response) =
                        ui.allocate_exact_size(egui::vec2(ui.available_width(), 22.0), Sense::click());
                    let painter = ui.painter();
                    if i == selected {
                        painter.rect_filled(rect, 4.0, pal().accent.gamma_multiply(0.22));
                    } else if response.hovered() {
                        painter.rect_filled(rect, 4.0, pal().hover);
                    }
                    let text = |x: f32, align: Align2, s: String, color: Color32| {
                        painter.text(egui::pos2(x, rect.center().y), align, s, FontId::proportional(13.5), color);
                    };
                    text(rect.left() + 8.0, Align2::LEFT_CENTER, format!("{:03}", i + 1), pal().weak);
                    if let Some(p) = self.preset(source, i) {
                        text(rect.left() + 44.0, Align2::LEFT_CENTER, p.name(), pal().text);
                        let category = p.category();
                        text(rect.right() - 8.0, Align2::RIGHT_CENTER, CATEGORIES[category as usize].into(), category_color(category));
                    }
                    if let Source::Synth(b) = source {
                        if self.library.favorites.contains(&(b * PROGRAMS + i)) {
                            text(rect.right() - 90.0, Align2::RIGHT_CENTER, "★".into(), pal().accent);
                        }
                    }
                    let response = response.help("Click to select this slot and hear its preset.");
                    if response.clicked() {
                        clicked = Some(i);
                    }
                }
            },
        );
        if let Some(i) = clicked {
            selected = i;
            self.manager.panes[side].selected = selected;
            // Clicking loads: synth slots are selected, local presets go to the edit buffer.
            match source {
                Source::Synth(b) => self.load_preset(b * PROGRAMS + i),
                Source::Local(_) => {
                    if let Some(p) = self.preset(source, i).filter(|_| self.ready()) {
                        self.selected = None;
                        self.audition(p);
                    }
                }
            }
        }
    }

    fn put(&mut self, source: Source, i: usize, program: Program) {
        match source {
            Source::Synth(b) => {
                if self.ready() {
                    self.ask_store(b * PROGRAMS + i, program);
                }
            }
            Source::Local(n) => {
                if let Some(bank) = self.library.banks.get_mut(n) {
                    bank.set(i, Some(&program));
                    self.save_library();
                }
            }
        }
    }

    fn copy_preset(&mut self, from: usize, to: usize) {
        let (from, to) = (self.manager.panes[from], self.manager.panes[to]);
        match self.preset(from.source, from.selected) {
            Some(p) => self.put(to.source, to.selected, p),
            None => self.set_status("That slot is empty.", true),
        }
    }

    fn copy_bank(&mut self, from: usize, to: usize) {
        let (from, to) = (self.manager.panes[from].source, self.manager.panes[to].source);
        let presets: Vec<(usize, Program)> =
            (0..PROGRAMS).filter_map(|i| self.preset(from, i).map(|p| (i, p))).collect();
        if from == to || presets.is_empty() {
            return;
        }
        match to {
            Source::Synth(b) => {
                if !self.ready() {
                    return;
                }
                let message = format!(
                    "Overwrite {} presets in {} on the synth with \"{}\"?\n{} to {} are affected. Old presets are kept in local banks.",
                    presets.len(),
                    self.source_name(to),
                    self.source_name(from),
                    slot_label(b * PROGRAMS + presets[0].0),
                    slot_label(b * PROGRAMS + presets[presets.len() - 1].0),
                );
                let writes = presets.into_iter().map(|(i, p)| (b * PROGRAMS + i, p)).collect();
                self.confirm = Some((message, Pending::Store(writes)));
            }
            Source::Local(n) => {
                if let Some(bank) = self.library.banks.get_mut(n) {
                    for (i, p) in presets {
                        bank.set(i, Some(&p));
                    }
                    self.save_library();
                }
            }
        }
    }

    fn add_bank(&mut self, side: usize, bank: LocalBank) {
        self.library.banks.push(bank);
        self.manager.panes[side].source = Source::Local(self.library.banks.len() - 1);
        self.save_library();
    }

    fn import(&mut self, side: usize) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("SysEx", &["syx"])
            .set_directory(data_dir())
            .pick_file()
        else {
            return;
        };
        let name = path.file_stem().map_or_else(|| "Imported".into(), |s| s.to_string_lossy().into_owned());
        match std::fs::read(&path) {
            Ok(bytes) => {
                let banks = LocalBank::from_syx(&name, &bytes);
                if banks.is_empty() {
                    self.set_status("No DeepMind presets found in that file.", true);
                }
                for bank in banks {
                    self.add_bank(side, bank);
                }
            }
            Err(e) => self.set_status(format!("Could not read the file: {e}"), true),
        }
    }

    fn export(&mut self, source: Source) {
        let mut bank = LocalBank::new(self.source_name(source));
        for i in 0..PROGRAMS {
            bank.set(i, self.preset(source, i).as_ref());
        }
        let Some(path) = rfd::FileDialog::new()
            .add_filter("SysEx", &["syx"])
            .set_directory(data_dir())
            .set_file_name(format!("{}.syx", bank.name))
            .save_file()
        else {
            return;
        };
        match std::fs::write(&path, bank.to_syx()) {
            Ok(()) => self.set_status(format!("Saved {}", path.display()), false),
            Err(e) => self.set_status(format!("Could not save: {e}"), true),
        }
    }
}
