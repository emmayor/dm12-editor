//! The keyboard along the bottom: plays the synth with the mouse, and lights the notes that
//! come from the synth's keyboard and arpeggiator, from controllers and from the mouse.

use crate::chords;
use crate::help::Help;
use crate::theme::pal;
use crate::{App, Command};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui};
use std::collections::BTreeSet;

const HEIGHT: f32 = 92.0;
const WHEEL: f32 = 30.0;
const ARROW: f32 = 20.0;
/// White keys from the lowest MIDI note to the highest.
const WHITES: usize = 75;
/// The narrowest a white key is drawn.
const KEY_MIN: f32 = 14.0;
const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
/// Notes you play, or have put in a chord.
pub const PLAYED: Color32 = Color32::from_rgb(245, 160, 60);
/// The chord the synth adds to the keys held.
const CHORD: Color32 = Color32::from_rgb(90, 200, 120);
/// Notes reported by the synth itself.
pub const SYNTH: Color32 = Color32::from_rgb(80, 180, 245);

#[derive(Default)]
pub struct State {
    /// Held on the synth's keyboard, or played by its arpeggiator.
    pub synth: BTreeSet<u8>,
    /// Held on a controller.
    pub controller: BTreeSet<u8>,
    /// Under the mouse button.
    mouse: Option<u8>,
    /// -8192 to 8191.
    pub bend: i16,
    pub modulation: u8,
    /// Octaves the view is moved from the middle.
    shift: i8,
}

impl State {
    /// Forgets the notes held elsewhere, when their releases can no longer arrive.
    pub fn silence(&mut self) {
        self.synth.clear();
        self.controller.clear();
        self.bend = 0;
    }
}

fn black(note: u8) -> bool {
    matches!(note % 12, 1 | 3 | 6 | 8 | 10)
}

/// As the synth names notes: middle C is C3.
pub fn note_name(note: u8) -> String {
    format!("{}{}", NAMES[note as usize % 12], note as i32 / 12 - 2)
}

/// The note of the nth white key.
fn white_note(n: u8) -> u8 {
    n / 7 * 12 + [0, 2, 4, 5, 7, 9, 11][n as usize % 7]
}

/// Where each key of a keyboard of `whites` white keys starting at `low` is drawn.
pub fn keys(area: Rect, low: u8, whites: usize) -> Vec<(u8, Rect)> {
    let width = area.width() / whites as f32;
    let mut out = Vec::new();
    let mut n = 0;
    for note in low..=127 {
        let x = area.left() + n as f32 * width;
        if black(note) {
            let size = egui::vec2(width * 0.62, area.height() * 0.6);
            out.push((note, Rect::from_min_size(Pos2::new(x - size.x * 0.5, area.top()), size)));
        } else if n == whites {
            break;
        } else {
            out.push((note, Rect::from_min_size(Pos2::new(x, area.top()), egui::vec2(width, area.height()))));
            n += 1;
        }
    }
    out
}

/// The key at a point, and how hard it was struck: harder towards its near end.
pub fn key_at(keys: &[(u8, Rect)], at: Pos2) -> Option<(u8, u8)> {
    let hit = |dark: bool| keys.iter().find(|(n, r)| black(*n) == dark && r.contains(at));
    let (note, rect) = hit(true).or_else(|| hit(false))?;
    let depth = ((at.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
    Some((*note, 40 + (depth * 87.0) as u8))
}

impl App {
    fn play_message(&self, message: [u8; 3]) {
        self.midi.send(Command::Play(message));
    }

    pub fn piano_bar(&mut self, ui: &mut Ui) {
        ui.add_space(3.0);
        let (area, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), HEIGHT), Sense::hover());

        let pitch = Rect::from_min_size(area.min, egui::vec2(WHEEL, HEIGHT - 16.0));
        let response = ui.interact(pitch, egui::Id::unique("pitch-wheel"), Sense::click_and_drag());
        let pointer = response.interact_pointer_pos().filter(|_| response.is_pointer_button_down_on());
        // Springs back to the middle when let go.
        let held_id = egui::Id::unique("pitch-wheel-held");
        let held = ui.data(|d| d.get_temp::<bool>(held_id)).unwrap_or(false);
        if pointer.is_some() || held {
            let bend = pointer.map_or(0, |at| {
                let up = (pitch.center().y - at.y) / (pitch.height() * 0.5 - 8.0);
                (up.clamp(-1.0, 1.0) * 8191.0) as i16
            });
            if bend != self.piano.bend {
                self.piano.bend = bend;
                let raw = (bend as i32 + 8192) as u16;
                self.play_message([0xE0, (raw & 0x7F) as u8, (raw >> 7) as u8]);
            }
            ui.data_mut(|d| d.insert_temp(held_id, pointer.is_some()));
        }
        response.help("Pitch bend wheel. Drag up or down; it springs back.");
        wheel(ui, pitch, self.piano.bend as f32 / 16384.0 + 0.5, "Pitch");

        let modulation = pitch.translate(egui::vec2(WHEEL + 6.0, 0.0));
        let response = ui.interact(modulation, egui::Id::unique("mod-wheel"), Sense::click_and_drag());
        if let Some(at) = response.interact_pointer_pos().filter(|_| response.is_pointer_button_down_on()) {
            let up = (modulation.bottom() - 8.0 - at.y) / (modulation.height() - 16.0);
            let value = (up.clamp(0.0, 1.0) * 127.0).round() as u8;
            if value != self.piano.modulation {
                self.piano.modulation = value;
                self.play_message([0xB0, 1, value]);
            }
        }
        response.help("Modulation wheel. It stays where you leave it.");
        wheel(ui, modulation, self.piano.modulation as f32 / 127.0, "Mod");

        let left = modulation.right() + 8.0;
        let mut board = Rect::from_min_max(Pos2::new(left, area.top()), area.max);
        // With room for every note there is nothing to move to.
        let all = board.width() >= WHITES as f32 * KEY_MIN;
        let whites = if all { WHITES } else { ((board.width() - 2.0 * (ARROW + 4.0)) / KEY_MIN) as usize };
        // The view is centred on middle C, the 36th white key, and moves by octaves.
        let last = (WHITES - whites) as i32;
        let start = (35 - whites as i32 / 2 + self.piano.shift as i32 * 7).clamp(0, last);
        if !all {
            let down = Rect::from_min_size(board.min, egui::vec2(ARROW, HEIGHT));
            let up = Rect::from_min_max(Pos2::new(area.right() - ARROW, area.top()), area.max);
            for (rect, label, step, more) in [(down, "\u{2190}", -1, start > 0), (up, "\u{2192}", 1, start < last)] {
                let button = ui.add_enabled_ui(more, |ui| ui.put(rect, egui::Button::new(label))).inner;
                if button.help("Move the keyboard by an octave.").clicked() {
                    self.piano.shift += step;
                }
            }
            board = Rect::from_min_max(Pos2::new(down.right() + 4.0, area.top()), Pos2::new(up.left() - 4.0, area.bottom()));
        }
        let keys = keys(board, white_note(start as u8), whites);
        let response = ui.interact(board, egui::Id::unique("piano-keys"), Sense::click_and_drag());
        let pressed = response
            .interact_pointer_pos()
            .filter(|_| response.is_pointer_button_down_on())
            .and_then(|at| key_at(&keys, at));
        if pressed.map(|k| k.0) != self.piano.mouse {
            if let Some(note) = self.piano.mouse.take() {
                self.play_message([0x80, note, 0]);
            }
            if let Some((note, velocity)) = pressed {
                self.play_message([0x90, note, velocity]);
                self.piano.mouse = Some(note);
            }
        }
        response.help("Click or drag to play, harder towards the bottom. Orange keys are yours, blue come from the synth, green are chord notes (see the Chords page).");

        let held: Vec<u8> = self.piano.mouse.into_iter().chain(self.piano.controller.iter().copied()).collect();
        let chorded: BTreeSet<u8> = held
            .iter()
            .chain(&self.piano.synth)
            .flat_map(|&key| {
                chords::sounding(self.prefs.chord_view, self.chords.stored_chord.as_ref(), self.chords.stored_bank.as_deref(), key)
            })
            .collect();
        draw(&ui.painter_at(area), &keys, |note| {
            if held.contains(&note) {
                Some(PLAYED)
            } else if self.piano.synth.contains(&note) {
                Some(SYNTH)
            } else {
                chorded.contains(&note).then_some(CHORD)
            }
        });
    }
}

/// Draws the keys, naming the Cs and whichever are lit.
pub fn draw(painter: &egui::Painter, keys: &[(u8, Rect)], lit: impl Fn(u8) -> Option<Color32>) {
    for dark in [false, true] {
        for (note, rect) in keys.iter().filter(|(n, _)| black(*n) == dark) {
            let color = lit(*note);
            let plain = if dark { Color32::from_gray(25) } else { Color32::from_gray(225) };
            painter.rect_filled(*rect, 2.0, color.unwrap_or(plain));
            painter.rect_stroke(*rect, 2.0, Stroke::new(1.0, Color32::from_gray(90)), StrokeKind::Inside);
            if !dark && (note % 12 == 0 || color.is_some()) {
                let at = rect.center_bottom() - egui::vec2(0.0, 3.0);
                painter.text(at, Align2::CENTER_BOTTOM, note_name(*note), FontId::proportional(9.0), Color32::from_gray(40));
            }
        }
    }
}
/// A wheel seen edge on, with its mark `at` of the way up.
fn wheel(ui: &Ui, rect: Rect, at: f32, label: &str) {
    let p = pal();
    let painter = ui.painter();
    painter.rect(rect, 6.0, p.track, Stroke::new(1.0, p.border), StrokeKind::Inside);
    let y = rect.bottom() - 8.0 - at.clamp(0.0, 1.0) * (rect.height() - 16.0);
    let mark = Rect::from_center_size(Pos2::new(rect.center().x, y), egui::vec2(rect.width() - 6.0, 8.0));
    painter.rect_filled(mark, 3.0, p.text);
    let under = Pos2::new(rect.center().x, rect.bottom() + 2.0);
    painter.text(under, Align2::CENTER_TOP, label, FontId::proportional(12.0), p.weak);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_full_keyboard_runs_from_the_first_note_to_the_last() {
        let area = Rect::from_min_size(Pos2::ZERO, egui::vec2(1050.0, 100.0));
        let keys = keys(area, white_note(0), WHITES);
        assert_eq!(keys.iter().map(|k| k.0).collect::<Vec<_>>(), (0..=127).collect::<Vec<_>>());
    }

    #[test]
    fn keys_are_hit_where_they_are_drawn() {
        let area = Rect::from_min_size(Pos2::ZERO, egui::vec2(140.0, 100.0));
        let keys = keys(area, 60, 7);
        // C to B, the five black keys between, and nothing past the last white key.
        assert_eq!(keys.iter().map(|k| k.0).collect::<Vec<_>>(), (60..72).collect::<Vec<_>>());
        assert_eq!(key_at(&keys, Pos2::new(10.0, 99.0)).map(|k| k.0), Some(60));
        assert_eq!(key_at(&keys, Pos2::new(20.0, 10.0)).map(|k| k.0), Some(61));
        assert_eq!(key_at(&keys, Pos2::new(25.0, 90.0)).map(|k| k.0), Some(62));
        assert_eq!(key_at(&keys, Pos2::new(200.0, 10.0)), None);
        let soft = key_at(&keys, Pos2::new(10.0, 0.0)).unwrap().1;
        assert!(soft < key_at(&keys, Pos2::new(10.0, 99.0)).unwrap().1);
    }
}
