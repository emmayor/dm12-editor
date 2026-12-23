//! The preset browser: category sidebar and tile grid.

use crate::help::Help;
use crate::theme::pal;
use crate::protocol::BANKS;
use crate::library::{Filtered, Sort};
use crate::{bank_letter, slot_label, App, Filter, CATEGORIES};
use eframe::egui::{self, Align2, Color32, FontId, Key, Rect, RichText, Sense, Stroke, StrokeKind};
use std::collections::BTreeSet;

const TILE_MIN_WIDTH: f32 = 200.0;
const TILE_HEIGHT: f32 = 46.0;
pub const GAP: f32 = 6.0;

pub fn category_color(category: u8) -> Color32 {
    const COLORS: [(u8, u8, u8); 17] = [
        (110, 110, 118),
        (230, 80, 80),
        (90, 140, 240),
        (240, 180, 50),
        (240, 120, 50),
        (70, 190, 170),
        (210, 90, 190),
        (150, 210, 70),
        (170, 110, 240),
        (120, 130, 250),
        (200, 150, 110),
        (80, 190, 230),
        (90, 200, 110),
        (230, 120, 150),
        (190, 170, 90),
        (130, 180, 190),
        (180, 140, 200),
    ];
    let (r, g, b) = COLORS[category as usize % COLORS.len()];
    Color32::from_rgb(r, g, b)
}

impl App {
    pub fn browser(&mut self, ui: &mut egui::Ui) {
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
            self.search.clear();
        }
        egui::Panel::top("filters").show(ui, |ui| self.filter_bar(ui));
        let found = self.listed();
        egui::Panel::left("categories")
            .resizable(false)
            .exact_size(170.0)
            .show(ui, |ui| self.sidebar(ui, &found));
        egui::CentralPanel::default().show(ui, |ui| self.grid(ui, &found.slots));
    }

    /// What the browser lists. Only the filter the sidebar is showing applies.
    pub fn listed(&self) -> Filtered {
        let none = (BTreeSet::new(), BTreeSet::new());
        let (categories, banks) =
            if self.by_bank { (&none.0, &self.banks) } else { (&self.categories, &none.1) };
        self.library.filtered(&Filter {
            search: &self.search,
            categories,
            banks,
            favorites_only: self.favorites_only,
            sort: self.sort,
        })
    }

    fn filter_bar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            let search = ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .id_salt("search")
                    .hint_text("Search names  (Ctrl+F)")
                    .desired_width(220.0),
            ).help("Show only presets whose name contains this. Ctrl+F jumps here, Esc clears.");
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::F)) {
                search.request_focus();
            }

            ui.toggle_value(&mut self.favorites_only, "★ Favorites").help("Show only your favorites.");
            ui.separator();
            ui.selectable_value(&mut self.sort, Sort::Slot, "By slot").help("List presets in the order of their slots.");
            ui.selectable_value(&mut self.sort, Sort::Name, "By name").help("List presets alphabetically.");
            ui.selectable_value(&mut self.sort, Sort::Category, "By category").help("List presets grouped by category.");

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_enabled(self.ready(), egui::Button::new("⟳ Rescan"))
                    .help("Read all presets from the synth again.")
                    .clicked()
                {
                    self.start_scan();
                }
                // Left out when the window is too narrow for it.
                if ui.available_width() >= 300.0 {
                    ui.label(RichText::new("Arrows browse · Enter reloads · Ctrl+D favorite").small().weak());
                }
            });
        });
        ui.add_space(2.0);
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, found: &Filtered) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let width = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
            for (by_bank, name) in [(false, "Categories"), (true, "Banks")] {
                let button = egui::Button::selectable(self.by_bank == by_bank, name)
                    .frame_when_inactive(true)
                    .min_size(egui::vec2(width, 24.0));
                let what = if by_bank { "Filter the list by bank." } else { "Filter the list by category." };
                if ui.add(button).help(what).clicked() && self.by_bank != by_bank {
                    self.by_bank = by_bank;
                    self.scroll_offset = 0.0;
                }
            }
        });
        ui.add_space(4.0);
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let command = ui.input(|input| input.modifiers.command);
            if self.by_bank {
                let total = found.banks.iter().sum();
                if category_row(ui, "All", total, None, self.banks.is_empty()).help("Show every bank.").clicked() {
                    self.banks.clear();
                }
                for b in 0..BANKS {
                    let name = format!("Bank {}", bank_letter(b));
                    let row = category_row(ui, &name, found.banks[b], None, self.banks.contains(&b));
                    if row.help(format!("Show {name}. Ctrl+click to combine banks.")).clicked() {
                        pick(&mut self.banks, b, command);
                        self.scroll_offset = 0.0;
                    }
                }
            } else {
                let total = found.categories.iter().sum();
                if category_row(ui, "All", total, None, self.categories.is_empty()).help("Show every category.").clicked() {
                    self.categories.clear();
                }
                for (i, name) in CATEGORIES.iter().enumerate() {
                    let c = i as u8;
                    let color = Some(category_color(c));
                    let row = category_row(ui, name, found.categories[i], color, self.categories.contains(&c));
                    if row.help(format!("Show {name} presets. Ctrl+click to combine categories.")).clicked() {
                        pick(&mut self.categories, c, command);
                        self.scroll_offset = 0.0;
                    }
                }
            }
            ui.add_space(8.0);
            ui.label(RichText::new("Ctrl+click to combine").small().weak());
        });
    }
    fn grid(&mut self, ui: &mut egui::Ui, slots: &[usize]) {
        if slots.is_empty() {
            let text = if self.library.programs.iter().all(Option::is_none) {
                "No presets yet. Connect the DeepMind over USB and they will be read automatically."
            } else {
                "No preset matches these filters."
            };
            ui.centered_and_justified(|ui| ui.label(RichText::new(text).weak()));
            return;
        }

        let width = ui.available_width() - ui.spacing().scroll.allocated_width();
        let columns = (((width + GAP) / (TILE_MIN_WIDTH + GAP)) as usize).max(1);
        let tile_width = (width - GAP * (columns - 1) as f32) / columns as f32;
        let step = TILE_HEIGHT + GAP;
        let typing = ui.ctx().egui_wants_keyboard_input();

        // Keyboard browsing: every move loads the preset on the synth.
        let mut delta = 0isize;
        let (mut enter, mut favorite) = (false, false);
        let dialog = self.confirm.is_some() || self.save_to.is_some();
        ui.input_mut(|i| {
            if dialog {
                return;
            }
            let none = egui::Modifiers::NONE;
            if i.consume_key(none, Key::ArrowDown) {
                delta += columns as isize;
            }
            if i.consume_key(none, Key::ArrowUp) {
                delta -= columns as isize;
            }
            if !typing {
                if i.consume_key(none, Key::ArrowRight) {
                    delta += 1;
                }
                if i.consume_key(none, Key::ArrowLeft) {
                    delta -= 1;
                }
                enter = i.consume_key(none, Key::Enter);
            }
            favorite = i.consume_key(egui::Modifiers::COMMAND, Key::D);
        });
        let position = self.selected.and_then(|s| slots.iter().position(|&x| x == s));
        if delta != 0 {
            let next = match position {
                Some(p) => (p as isize + delta).clamp(0, slots.len() as isize - 1) as usize,
                None => 0,
            };
            if position != Some(next) {
                self.load_preset(slots[next]);
                self.scroll_to_selected = true;
            }
        }
        if let Some(slot) = self.selected {
            if enter {
                self.load_preset(slot);
            }
            if favorite {
                self.toggle_favorite(slot);
            }
        }

        let mut area = egui::ScrollArea::vertical().auto_shrink(false);
        if std::mem::take(&mut self.scroll_to_selected) {
            if let Some(p) = self.selected.and_then(|s| slots.iter().position(|&x| x == s)) {
                let top = (p / columns) as f32 * step;
                if top < self.scroll_offset {
                    area = area.vertical_scroll_offset(top);
                } else if top + TILE_HEIGHT > self.scroll_offset + self.viewport_height {
                    area = area.vertical_scroll_offset(top + TILE_HEIGHT - self.viewport_height);
                }
            }
        }

        let mut clicked = None;
        let mut starred = None;
        let output = area.show_rows(ui, TILE_HEIGHT, slots.len().div_ceil(columns), |ui, rows| {
            for row in rows {
                ui.horizontal(|ui| {
                    for &slot in slots.iter().skip(row * columns).take(columns) {
                        let (rect, response) =
                            ui.allocate_exact_size(egui::vec2(tile_width, TILE_HEIGHT), Sense::click());
                        let star = Rect::from_min_size(
                            rect.right_top() + egui::vec2(-28.0, 0.0),
                            egui::vec2(28.0, 26.0),
                        );
                        let response = response.help("Click to load this preset. The star or a right click marks it as a favorite.");
                        if response.clicked() {
                            match response.interact_pointer_pos() {
                                Some(p) if star.contains(p) => starred = Some(slot),
                                _ => clicked = Some(slot),
                            }
                        }
                        if response.secondary_clicked() {
                            starred = Some(slot);
                        }
                        self.paint_tile(ui, rect, slot, response.hovered());
                    }
                });
            }
        });
        self.scroll_offset = output.state.clamped_offset().y;
        self.viewport_height = output.inner_rect.height();

        if let Some(slot) = starred {
            self.toggle_favorite(slot);
        }
        if let Some(slot) = clicked {
            // Release the search box so the arrow keys browse from here.
            if let Some(id) = ui.memory(|m| m.focused()) {
                ui.memory_mut(|m| m.surrender_focus(id));
            }
            self.load_preset(slot);
        }
    }

    fn paint_tile(&self, ui: &egui::Ui, rect: Rect, slot: usize, hovered: bool) {
        let Some(program) = &self.library.programs[slot] else { return };
        let selected = self.selected == Some(slot);
        let color = category_color(program.category());
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        let fill = match (selected, hovered) {
            (true, _) => pal().accent.gamma_multiply(0.22),
            (false, true) => pal().hover,
            (false, false) => pal().card,
        };
        painter.rect_filled(rect, 6.0, fill);
        if selected {
            painter.rect_stroke(rect, 6.0, Stroke::new(1.5, pal().accent), StrokeKind::Inside);
        } else {
            painter.rect_stroke(rect, 6.0, Stroke::new(1.0, pal().border), StrokeKind::Inside);
        }
        painter.rect_filled(Rect::from_min_size(rect.min, egui::vec2(5.0, rect.height())), 3.0, color);
        painter.text(
            rect.min + egui::vec2(14.0, 6.0),
            Align2::LEFT_TOP,
            program.name(),
            FontId::proportional(16.0),
            pal().text,
        );
        painter.text(
            rect.left_bottom() + egui::vec2(14.0, -5.0),
            Align2::LEFT_BOTTOM,
            slot_label(slot),
            FontId::monospace(12.0),
            pal().weak,
        );
        painter.text(
            rect.right_bottom() + egui::vec2(-8.0, -5.0),
            Align2::RIGHT_BOTTOM,
            CATEGORIES[program.category() as usize],
            FontId::proportional(12.0),
            color,
        );
        let favorite = self.library.favorites.contains(&slot);
        if favorite || hovered {
            painter.text(
                rect.right_top() + egui::vec2(-8.0, 5.0),
                Align2::RIGHT_TOP,
                if favorite { "★" } else { "☆" },
                FontId::proportional(15.0),
                if favorite { pal().accent } else { pal().weak },
            );
        }
    }
}

/// A click selects one entry; with Ctrl it adds or removes it.
fn pick<T: Ord>(set: &mut BTreeSet<T>, value: T, combine: bool) {
    if !combine {
        set.clear();
        set.insert(value);
    } else if !set.remove(&value) {
        set.insert(value);
    }
}

fn category_row(ui: &mut egui::Ui, name: &str, count: usize, color: Option<Color32>, on: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), Sense::click());
    let painter = ui.painter();
    if on {
        painter.rect_filled(rect, 5.0, pal().accent.gamma_multiply(0.22));
    } else if response.hovered() {
        painter.rect_filled(rect, 5.0, pal().hover);
    }
    if let Some(color) = color {
        painter.circle_filled(rect.left_center() + egui::vec2(11.0, 0.0), 4.5, color);
    }
    let text = if count == 0 && !on { pal().weak.gamma_multiply(0.6) } else { pal().text };
    painter.text(
        rect.left_center() + egui::vec2(23.0, 0.0),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(14.0),
        text,
    );
    painter.text(
        rect.right_center() + egui::vec2(-8.0, 0.0),
        Align2::RIGHT_CENTER,
        count.to_string(),
        FontId::monospace(12.0),
        pal().weak,
    );
    response
}
