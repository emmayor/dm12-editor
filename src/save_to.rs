//! Stepping to the neighbouring preset, and writing the edit buffer to any slot.

use crate::help::Help;
use crate::theme::pal;
use crate::{bank_letter, slot_label, App, CATEGORIES, REPLACED_BANK};
use crate::protocol::{BANKS, PROGRAMS};
use crate::midi::Command;
use eframe::egui::{self, RichText};

pub struct Dialog {
    slot: usize,
    /// Bring the chosen slot into view on the next frame.
    scroll: bool,
}

/// The nearest slots before and after `current` among `listed`, which is in slot order.
fn neighbors(listed: &[usize], current: Option<usize>) -> (Option<usize>, Option<usize>) {
    let Some(current) = current else { return (None, listed.first().copied()) };
    (
        listed.iter().rev().copied().find(|&s| s < current),
        listed.iter().copied().find(|&s| s > current),
    )
}

impl App {
    /// The bank or category a preset belongs to, whichever the arrows go by.
    fn group_of(&self, slot: usize) -> Option<usize> {
        let program = self.library.programs[slot].as_ref()?;
        Some(if self.nav_by_category { program.category() as usize } else { slot / PROGRAMS })
    }

    /// The one chosen on the top bar, or else the current preset's. Loading another preset
    /// drops the choice.
    fn nav_group(&self) -> Option<usize> {
        match self.nav_pick {
            Some((at, group)) if at == self.selected => Some(group),
            _ => self.selected.and_then(|slot| self.group_of(slot)),
        }
    }

    /// The top bar's browsing controls: what to step through, and the arrows.
    pub fn nav_controls(&mut self, ui: &mut egui::Ui, ready: bool) {
        for (by_category, label) in [(true, "By category"), (false, "By bank")] {
            let button = egui::Button::selectable(self.nav_by_category == by_category, label).frame_when_inactive(true);
            let what = if by_category { "The list and arrows step through one category." } else { "The list and arrows step through one bank." };
            if ui.add(button).help(what).clicked() && self.nav_by_category != by_category {
                self.nav_by_category = by_category;
                self.nav_pick = None;
            }
        }

        let by_category = self.nav_by_category;
        let name = |group: usize| {
            if by_category { CATEGORIES[group].to_string() } else { format!("Bank {}", bank_letter(group)) }
        };
        let current = self.nav_group();
        let mut chosen = current;
        egui::ComboBox::from_id_salt("navigate within")
            .width(96.0)
            .height(420.0)
            .selected_text(current.map_or("—".into(), name))
            .show_ui(ui, |ui| {
                for group in 0..if by_category { CATEGORIES.len() } else { BANKS } {
                    ui.selectable_value(&mut chosen, Some(group), name(group));
                }
            })
            .response
            .help(if by_category { "Pick a category to load its first preset." } else { "Pick a bank to load its first preset." });
        if let Some(group) = chosen.filter(|_| chosen != current) {
            let first = (0..crate::SLOTS)
                .find(|&s| self.library.programs[s].is_some() && self.group_of(s) == Some(group));
            match first.filter(|_| ready) {
                Some(slot) => {
                    self.load_preset(slot);
                    self.scroll_to_selected = true;
                }
                // Nothing to load, but keep showing what was picked.
                None => self.nav_pick = Some((self.selected, group)),
            }
        }

        let group = self.nav_group();
        let listed: Vec<usize> = (0..crate::SLOTS)
            .filter(|&s| self.library.programs[s].is_some() && (group.is_none() || self.group_of(s) == group))
            .collect();
        let (previous, next) = neighbors(&listed, self.selected);
        for (arrow, target, hint) in [("\u{2190}", previous, "Previous preset"), ("\u{2192}", next, "Next preset")] {
            let button = egui::Button::new(arrow).min_size(egui::vec2(28.0, 0.0));
            if ui.add_enabled(ready && target.is_some(), button).help(hint).clicked() {
                if let Some(slot) = target {
                    self.load_preset(slot);
                    self.scroll_to_selected = true;
                }
            }
        }
    }
    pub fn open_save_to(&mut self) {
        self.save_to = Some(Dialog { slot: self.selected.unwrap_or(0), scroll: true });
    }

    pub fn save_to_dialog(&mut self, ctx: &egui::Context) {
        let Some(program) = self.edit.clone() else {
            self.save_to = None;
            return;
        };
        let ready = self.ready();
        let Some(dialog) = &mut self.save_to else { return };
        let library = &self.library;
        let name = |slot: usize| library.programs[slot].as_ref().map(|p| p.name());
        let mut answer = None;
        let modal = egui::Modal::new(egui::Id::unique("save to")).show(ctx, |ui| {
            ui.set_width(360.0);
            ui.label(RichText::new(format!("Save \"{}\" to", program.name())).family(crate::fonts::title()).strong());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                for bank in 0..BANKS {
                    let on = dialog.slot / PROGRAMS == bank;
                    let button = egui::Button::selectable(on, bank_letter(bank).to_string())
                        .frame_when_inactive(true)
                        .min_size(egui::vec2(38.0, 24.0));
                    if ui.add(button).help(format!("Show the slots of bank {}.", bank_letter(bank))).clicked() {
                        dialog.slot = bank * PROGRAMS + dialog.slot % PROGRAMS;
                    }
                }
            });
            ui.separator();
            let first = dialog.slot - dialog.slot % PROGRAMS;
            egui::ScrollArea::vertical().max_height(300.0).auto_shrink(false).show(ui, |ui| {
                for slot in first..first + PROGRAMS {
                    let text = format!("{}   {}", slot_label(slot), name(slot).unwrap_or_default());
                    let row = ui.selectable_label(dialog.slot == slot, text);
                    let row = row.help("Choose this as the slot to write to.");
                    if row.clicked() {
                        dialog.slot = slot;
                    }
                    if dialog.scroll && dialog.slot == slot {
                        row.scroll_to_me(Some(egui::Align::Center));
                    }
                }
            });
            dialog.scroll = false;
            ui.separator();
            let old = name(dialog.slot).unwrap_or_default();
            ui.label(format!("Overwrites {} \"{old}\" on the synth.", slot_label(dialog.slot)));
            ui.label(RichText::new(format!("The old preset is kept in the local bank \"{REPLACED_BANK}\".")).small().color(pal().weak));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let text = format!("Save to {}", slot_label(dialog.slot));
                if ui.add_enabled(ready, egui::Button::new(text)).help("Overwrite the chosen slot on the synth.").clicked() {
                    answer = Some(true);
                }
                if ui.button("Cancel").help("Close without saving.").clicked() {
                    answer = Some(false);
                }
            });
        });
        if modal.should_close() {
            answer = answer.or(Some(false));
        }
        let Some(yes) = answer else { return };
        let Some(Dialog { slot, .. }) = self.save_to.take() else { return };
        if yes {
            self.store(vec![(slot, program.clone())]);
            // Move to the new slot, so that Save and Revert refer to it from now on.
            self.midi.send(Command::Select { bank: (slot / PROGRAMS) as u8, prog: (slot % PROGRAMS) as u8 });
            self.selected = Some(slot);
            self.scroll_to_selected = true;
            self.expected = Some(program.name());
            self.set_edit(program);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::neighbors;

    #[test]
    fn steps_to_the_nearest_slot_of_the_group() {
        let listed = [2, 5, 9];
        assert_eq!(neighbors(&listed, Some(5)), (Some(2), Some(9)));
        assert_eq!(neighbors(&listed, Some(2)), (None, Some(5)));
        // The current preset is outside a group just chosen.
        assert_eq!(neighbors(&listed, Some(7)), (Some(5), Some(9)));
        assert_eq!(neighbors(&listed, Some(0)), (None, Some(2)));
        assert_eq!(neighbors(&listed, None), (None, Some(2)));
    }
}