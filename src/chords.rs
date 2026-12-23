//! The synth's CHORD and POLY CHORD memories: their layout, and the page that edits them.
//!
//! The manual names the messages but not the layout; this one was read back from chords recorded
//! on a synth. A chord is its key (the root, or the trigger of a poly chord), eight bytes that
//! are kept as found, a count and that many (note, velocity) pairs.

use crate::help::Help;
use crate::piano;
use crate::theme::pal;
use crate::widgets::{card, centered};
use crate::{App, Command, Pending};
use eframe::egui::{self, RichText, Sense, Ui};

/// Bytes in the chord memory: a chord with room for every note, and a closing zero.
const CHORD_LEN: usize = 35;
/// Bytes in one bank of poly chords.
const POLY_LEN: usize = 896;
pub const MAX_NOTES: usize = 12;
/// The eight bytes of a chord played in by hand.
const CUSTOM: [u8; 8] = [1, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0xFF];
const VELOCITY: u8 = 100;
/// Ready-made shapes, in semitones above the root.
const SHAPES: [(&str, &[u8]); 9] = [
    ("Major", &[0, 4, 7]),
    ("Minor", &[0, 3, 7]),
    ("7", &[0, 4, 7, 10]),
    ("Major 7", &[0, 4, 7, 11]),
    ("Minor 7", &[0, 3, 7, 10]),
    ("Sus 4", &[0, 5, 7]),
    ("Sus 2", &[0, 2, 7]),
    ("Diminished", &[0, 3, 6]),
    ("Octave", &[0, 12]),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chord {
    pub key: u8,
    pub info: [u8; 8],
    /// (note, velocity)
    pub notes: Vec<(u8, u8)>,
}

impl Chord {
    /// Reads the record at the start of `data`, returning it and its length.
    fn read(data: &[u8]) -> Option<(Self, usize)> {
        let count = *data.get(9)? as usize;
        let key = data[0];
        if key > 127 || count > MAX_NOTES {
            return None;
        }
        let end = 10 + count * 2;
        let notes: Vec<(u8, u8)> = data.get(10..end)?.chunks(2).map(|p| (p[0], p[1])).collect();
        if notes.iter().any(|n| n.0 > 127 || n.1 > 127) {
            return None;
        }
        Some((Chord { key, info: data[1..9].try_into().ok()?, notes }, end))
    }

    fn write(&self, out: &mut Vec<u8>) {
        out.push(self.key);
        out.extend(self.info);
        out.push(self.notes.len() as u8);
        out.extend(self.notes.iter().flat_map(|&(note, velocity)| [note, velocity]));
    }

    pub fn parse_memory(data: &[u8]) -> Option<Self> {
        (data.len() == CHORD_LEN).then(|| Self::read(data))?.map(|r| r.0)
    }

    pub fn to_memory(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.write(&mut out);
        out.resize(CHORD_LEN - 1, 0xFF);
        out.push(0);
        out
    }

    /// Takes the notes given, lowest first, keeping the velocity of those already there.
    fn set_notes(&mut self, mut notes: Vec<u8>) {
        notes.sort_unstable();
        notes.dedup();
        notes.truncate(MAX_NOTES);
        let old = std::mem::take(&mut self.notes);
        self.notes = notes.iter().map(|&n| (n, old.iter().find(|o| o.0 == n).map_or(VELOCITY, |o| o.1))).collect();
        // No longer whatever the synth's wizard called it.
        self.info = CUSTOM;
    }

    fn toggle(&mut self, note: u8) {
        let mut notes: Vec<u8> = self.notes.iter().map(|n| n.0).collect();
        match notes.iter().position(|&n| n == note) {
            Some(i) => {
                notes.remove(i);
            }
            None => notes.push(note),
        }
        self.set_notes(notes);
    }

    fn lowest(&self) -> Option<u8> {
        self.notes.iter().map(|n| n.0).min()
    }

    fn names(&self) -> String {
        let names: Vec<String> = self.notes.iter().map(|n| piano::note_name(n.0)).collect();
        names.join("  ")
    }
}

/// The poly chords of a bank, or `None` for data that is not laid out as expected.
pub fn parse_bank(data: &[u8]) -> Option<Vec<Chord>> {
    if data.len() != POLY_LEN {
        return None;
    }
    let mut chords = Vec::new();
    let mut at = 0;
    // The list closes with FF 00; an empty bank is FF throughout.
    while at < data.len() && data[at] != 0xFF {
        let (chord, len) = Chord::read(&data[at..])?;
        chords.push(chord);
        at += len;
    }
    Some(chords)
}

/// `None` if the chords do not fit in a bank.
pub fn bank_memory(chords: &[Chord]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    for chord in chords {
        chord.write(&mut out);
    }
    if !chords.is_empty() {
        out.extend([0xFF, 0]);
    }
    (out.len() <= POLY_LEN).then(|| {
        out.resize(POLY_LEN, 0xFF);
        out
    })
}

/// Which of the synth's chord switches is on, which it does not report.
pub const VIEWS: [&str; 3] = ["Off", "Chord", "Poly chord"];

/// The notes the synth adds when `key` is played.
pub fn sounding(view: u8, chord: Option<&Chord>, bank: Option<&[Chord]>, key: u8) -> Vec<u8> {
    match view {
        1 => chord.map_or_else(Vec::new, |c| {
            let shift = key as i16 - c.key as i16;
            c.notes.iter().filter_map(|n| u8::try_from(n.0 as i16 + shift).ok().filter(|n| *n < 128)).collect()
        }),
        2 => bank
            .and_then(|b| b.iter().find(|c| c.key == key))
            .map_or_else(Vec::new, |c| c.notes.iter().map(|n| n.0).collect()),
        _ => Vec::new(),
    }
}

#[derive(Default)]
pub struct State {
    /// Being edited, and as the synth last reported it.
    pub chord: Option<Chord>,
    pub stored_chord: Option<Chord>,
    pub bank: Option<Vec<Chord>>,
    pub stored_bank: Option<Vec<Chord>>,
    /// Trigger of the poly chord on show.
    selected: Option<u8>,
    /// Sent to the synth while a "Hold to hear" button is down.
    hearing: Vec<u8>,
}

impl State {
    /// A reading from the synth. Unsent edits are left alone.
    pub fn read_chord(&mut self, chord: Chord) {
        if self.chord == self.stored_chord {
            self.chord = Some(chord.clone());
        }
        self.stored_chord = Some(chord);
    }

    pub fn read_bank(&mut self, bank: Vec<Chord>) {
        if self.bank == self.stored_bank {
            self.bank = Some(bank.clone());
        }
        self.stored_bank = Some(bank);
    }
}

/// A small keyboard on which the notes of a chord are clicked in and out.
fn editor(ui: &mut Ui, chord: &mut Chord, salt: &str, mark: Option<u8>) {
    // Four octaves around the chord.
    let lowest = chord.lowest().unwrap_or(chord.key);
    let low = ui.data_mut(|d| *d.get_temp_mut_or_insert_with(egui::Id::unique((salt, "low")), || (lowest / 12).saturating_sub(1).min(6) * 12));
    let (area, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 70.0), Sense::hover());
    let keys = piano::keys(area, low, 29);
    let response = ui.interact(area, egui::Id::unique((salt, "keys")), Sense::click());
    if let Some((note, _)) = response.clicked().then(|| response.interact_pointer_pos()).flatten().and_then(|at| piano::key_at(&keys, at)) {
        chord.toggle(note);
    }
    response.help("Click a key to add or remove that note.");
    piano::draw(&ui.painter_at(area), &keys, |note| {
        if chord.notes.iter().any(|n| n.0 == note) {
            Some(piano::PLAYED)
        } else {
            (mark == Some(note)).then_some(piano::SYNTH)
        }
    });

    ui.horizontal(|ui| {
        ui.label(format!("{} of {MAX_NOTES} notes", chord.notes.len()));
        ui.label(RichText::new(chord.names()).monospace());
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Shape").small().weak());
        let root = chord.lowest().unwrap_or(chord.key);
        for (name, steps) in SHAPES {
            if ui.button(name).help("Replace the notes with this shape, built on the lowest one.").clicked() {
                chord.set_notes(steps.iter().map(|s| root + s).filter(|n| *n < 128).collect());
            }
        }
    });
}

impl App {
    pub fn read_chords(&self) {
        self.midi.send(Command::ReadChords);
    }

    /// Plays these notes for as long as the button is held.
    fn hear(&mut self, ui: &mut Ui, id: &str, notes: &[u8]) {
        let response = ui.button("Hold to hear").help("Play these notes. With CHORD on at the synth each one is chorded again.");
        let held_id = egui::Id::unique((id, "hear"));
        let was = ui.data(|d| d.get_temp::<bool>(held_id)).unwrap_or(false);
        let down = response.is_pointer_button_down_on();
        if down && !was {
            self.chords.hearing = notes.to_vec();
            for &note in &self.chords.hearing {
                self.midi.send(Command::Play([0x90, note, VELOCITY]));
            }
        } else if !down && was {
            for note in std::mem::take(&mut self.chords.hearing) {
                self.midi.send(Command::Play([0x80, note, 0]));
            }
        }
        ui.data_mut(|d| d.insert_temp(held_id, down));
    }

    pub fn chords_page(&mut self, ui: &mut Ui) {
        const WIDTH: f32 = 640.0;
        let view = ui.available_size();
        egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
            centered(ui, view, |ui| {
                ui.set_width(WIDTH);
                ui.horizontal(|ui| {
                    ui.label("Keyboard shows");
                    let before = self.prefs.chord_view;
                    for (i, name) in VIEWS.into_iter().enumerate() {
                        ui.selectable_value(&mut self.prefs.chord_view, i as u8, name)
                            .help("Match the CHORD and POLY CHORD switches on the synth, which it does not report.");
                    }
                    if self.prefs.chord_view != before {
                        self.save_prefs();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let button = ui.add_enabled(self.ready(), egui::Button::new("Reload from synth"));
                        if button.help("Read both memories again, dropping changes that were not sent.").clicked() {
                            self.chords = State::default();
                            self.read_chords();
                        }
                    });
                });
                ui.add_space(6.0);
                self.chord_card(ui, WIDTH);
                ui.add_space(8.0);
                self.bank_card(ui, WIDTH);
            });
        });
    }

    fn chord_card(&mut self, ui: &mut Ui, width: f32) {
        let (area, _) = ui.allocate_exact_size(egui::vec2(width, 210.0), Sense::hover());
        card(ui, area, "CHORD", width - 24.0, |ui| {
            let Some(mut chord) = self.chords.chord.clone() else {
                ui.label(RichText::new("Waiting for the chord memory from the synth…").weak());
                return;
            };
            ui.label(RichText::new("One chord, moved to whatever key you play.").small().weak());
            editor(ui, &mut chord, "chord", None);
            // The chord is played from its lowest note.
            if Some(&chord) != self.chords.chord.as_ref() {
                chord.key = chord.lowest().unwrap_or(chord.key);
            }
            self.chords.chord = Some(chord.clone());
            ui.horizontal(|ui| {
                let changed = self.chords.chord != self.chords.stored_chord;
                let send = ui.add_enabled(changed && self.ready() && !chord.notes.is_empty(), egui::Button::new("Send to synth"));
                if send.help("Replace the synth's chord memory with this chord.").clicked() {
                    self.confirm = Some(("Replace the chord stored on the synth?".into(), Pending::StoreChord(chord.clone())));
                }
                if ui.add_enabled(changed, egui::Button::new("Undo changes")).help("Go back to what the synth holds.").clicked() {
                    self.chords.chord = self.chords.stored_chord.clone();
                }
                let notes: Vec<u8> = chord.notes.iter().map(|n| n.0).collect();
                self.hear(ui, "chord", &notes);
            });
        });
    }

    fn bank_card(&mut self, ui: &mut Ui, width: f32) {
        let (area, _) = ui.allocate_exact_size(egui::vec2(width, 270.0), Sense::hover());
        card(ui, area, "POLY CHORD", width - 24.0, |ui| {
            let Some(mut bank) = self.chords.bank.clone() else {
                ui.label(RichText::new("Waiting for the poly chord memory from the synth…").weak());
                return;
            };
            ui.label(RichText::new("A chord of its own for each trigger key, in the bank now chosen on the synth.").small().weak());
            if !bank.iter().any(|c| Some(c.key) == self.chords.selected) {
                self.chords.selected = bank.iter().map(|c| c.key).min();
            }
            ui.horizontal_wrapped(|ui| {
                let mut triggers: Vec<u8> = bank.iter().map(|c| c.key).collect();
                triggers.sort_unstable();
                for key in triggers {
                    let chosen = self.chords.selected == Some(key);
                    if ui.selectable_label(chosen, piano::note_name(key)).help("Show the chord on this trigger key.").clicked() {
                        self.chords.selected = Some(key);
                    }
                }
                egui::ComboBox::from_id_salt("new-trigger")
                    .width(110.0)
                    .height(360.0)
                    .selected_text("Add trigger")
                    .show_ui(ui, |ui| {
                        for key in 36..=96u8 {
                            if bank.iter().any(|c| c.key == key) || !ui.selectable_label(false, piano::note_name(key)).clicked() {
                                continue;
                            }
                            let mut chord = Chord { key, info: CUSTOM, notes: Vec::new() };
                            chord.set_notes(vec![key, key + 4, key + 7]);
                            bank.push(chord);
                            self.chords.selected = Some(key);
                        }
                    })
                    .response
                    .help("Choose a key to put a new chord on.");
            });
            let selected = self.chords.selected;
            let mut remove = false;
            match bank.iter_mut().find(|c| Some(c.key) == selected) {
                Some(chord) => editor(ui, chord, &format!("poly-{}", chord.key), Some(chord.key)),
                None => {
                    ui.label("This bank has no poly chords.");
                }
            }
            let fits = bank_memory(&bank).is_some() && bank.iter().all(|c| !c.notes.is_empty());
            ui.horizontal(|ui| {
                let changed = Some(&bank) != self.chords.stored_bank.as_ref();
                let send = ui.add_enabled(changed && fits && self.ready(), egui::Button::new("Send bank to synth"));
                if send.help("Replace the synth's current poly chord bank with these chords.").clicked() {
                    self.confirm = Some(("Replace the poly chord bank chosen on the synth?".into(), Pending::StoreBank(bank.clone())));
                }
                if ui.add_enabled(changed, egui::Button::new("Undo changes")).help("Go back to what the synth holds.").clicked() {
                    bank = self.chords.stored_bank.clone().unwrap_or_default();
                }
                if let Some(chord) = bank.iter().find(|c| Some(c.key) == selected) {
                    let notes: Vec<u8> = chord.notes.iter().map(|n| n.0).collect();
                    remove = ui.button("Remove trigger").help("Take this key's chord out of the bank.").clicked();
                    self.hear(ui, "poly", &notes);
                }
                if !fits {
                    ui.label(RichText::new("A chord is empty, or the bank is full.").color(pal().warn));
                }
            });
            if remove {
                bank.retain(|c| Some(c.key) != selected);
            }
            self.chords.bank = Some(bank);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As read from a synth after recording C3 E3 G3, the old notes still behind them.
    const RECORDED: [u8; 35] = [
        0x3C, 1, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0xFF, 3, 0x43, 0x4A, 0x3C, 0x50, 0x40, 0x5D, 0x3A, 0x48, 0x3E, 0x50, 0x41,
        0x60, 0x47, 0x46, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0,
    ];

    #[test]
    fn a_recorded_chord_reads_and_writes() {
        let chord = Chord::parse_memory(&RECORDED).unwrap();
        assert_eq!((chord.key, &chord.notes), (60, &vec![(67, 74), (60, 80), (64, 93)]));
        let written = chord.to_memory();
        assert_eq!(written.len(), 35);
        assert_eq!(written[..16], RECORDED[..16]);
        assert_eq!(Chord::parse_memory(&written), Some(chord));
    }

    #[test]
    fn a_recorded_bank_reads_and_writes_byte_for_byte() {
        let mut data = vec![
            0x30, 1, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0xFF, 3, 0x42, 0x62, 0x3E, 0x5B, 0x45, 0x5A, //
            0x32, 1, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0xFF, 4, 0x40, 0x63, 0x43, 0x56, 0x3C, 0x5A, 0x47, 0x4D, //
            0xFF, 0,
        ];
        data.resize(896, 0xFF);
        let bank = parse_bank(&data).unwrap();
        assert_eq!(bank.iter().map(|c| (c.key, c.notes.len())).collect::<Vec<_>>(), [(48, 3), (50, 4)]);
        assert_eq!(bank_memory(&bank), Some(data));
        assert_eq!(parse_bank(&[0xFF; 896]), Some(Vec::new()));
        assert_eq!(bank_memory(&[]), Some(vec![0xFF; 896]));
    }

    #[test]
    fn a_full_bank_is_refused() {
        let chord = Chord { key: 60, info: CUSTOM, notes: vec![(60, 100); 12] };
        assert!(bank_memory(&vec![chord; 27]).is_none());
    }

    #[test]
    fn chord_mode_follows_the_key_and_poly_mode_only_triggers() {
        let chord = Chord { key: 60, info: CUSTOM, notes: vec![(60, 1), (64, 1)] };
        assert_eq!(sounding(1, Some(&chord), None, 62), [62, 66]);
        let bank = [chord];
        assert_eq!(sounding(2, None, Some(&bank), 60), [60, 64]);
        assert!(sounding(2, None, Some(&bank), 61).is_empty());
        assert!(sounding(0, Some(&bank[0]), Some(&bank), 60).is_empty());
    }
}
