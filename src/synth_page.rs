//! Oscillators, filter, envelopes, LFOs and voice settings.

use crate::help::Help;
use crate::modulate;
use crate::params::{self, P};
use crate::settings::VCA_MODE;
use crate::theme::pal;
use crate::widgets::{button, buttons, card, centered, dots, envelope, fader, lfo_graph, row, row_min, shape_slider, fixed_choice, LIST_WIDTH, toggle, wave_toggle, Ed, Lfo, Show};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Ui};

const FULL: (u8, u8) = (0, 255);
/// Between buttons in the narrow boxes.
const BUTTON_GAP: f32 = 4.0;
/// The values of an LFO's phase that are a spread.
const SPREAD: (u8, u8) = (2, 255);
/// Wide enough for the longest of the voice settings, within their box.
const VOICE_LIST_WIDTH: f32 = 144.0;
const GAP: f32 = 8.0;
// Content widths of the boxes.
const LFO_WIDTH: f32 = 220.0;
const OSC1_WIDTH: f32 = 212.0;
const OSC2_WIDTH: f32 = 344.0;
const VCF_WIDTH: f32 = 444.0;
const VCA_WIDTH: f32 = 244.0;
const VOICE_WIDTH: f32 = 340.0;
const ENV_WIDTH: f32 = 300.0;

/// A window wide enough gets two rows, the sound's path above and its shaping below.
const WIDE: [&[f32]; 2] = [
    &[LFO_WIDTH, LFO_WIDTH, OSC1_WIDTH, OSC2_WIDTH, VCF_WIDTH],
    &[VCA_WIDTH, VOICE_WIDTH, ENV_WIDTH, ENV_WIDTH, ENV_WIDTH],
];
const WIDE_HEIGHTS: [f32; 2] = [292.0, 292.0];
/// Otherwise there are three.
const NARROW: [&[f32]; 3] = [
    &[LFO_WIDTH, LFO_WIDTH, OSC1_WIDTH, OSC2_WIDTH],
    &[VCF_WIDTH, VCA_WIDTH, VOICE_WIDTH],
    &[ENV_WIDTH, ENV_WIDTH, ENV_WIDTH],
];
const NARROW_HEIGHTS: [f32; 3] = [292.0, 280.0, 228.0];
/// Wider than this, the boxes only grow emptier.
const MAX_WIDTH: [f32; 2] = [1800.0, 1320.0];

/// `vca_mode` is a global setting; it is returned changed when the user picks the other one.
pub fn show(ui: &mut Ui, ed: &mut Ed, vca_mode: &mut Option<u8>) {
    let view = ui.available_size();
    let available = view.x - ui.spacing().scroll.allocated_width();
    egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
        let narrowest = |rows: &[&[f32]]| rows.iter().map(|r| row_min(GAP, r)).fold(0.0, f32::max);
        let wide = available >= narrowest(&WIDE);
        let (rows, heights, most): (&[&[f32]], &[f32], f32) =
            if wide { (&WIDE, &WIDE_HEIGHTS, MAX_WIDTH[0]) } else { (&NARROW, &NARROW_HEIGHTS, MAX_WIDTH[1]) };
        let width = available.clamp(narrowest(rows), most);
        let height = heights.iter().sum::<f32>() + GAP * (heights.len() - 1) as f32;
        centered(ui, view, |ui| {
            let (area, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
            let mut y = area.top();
            let mut boxes = Vec::new();
            for (contents, &tall) in rows.iter().zip(heights) {
                boxes.extend(row(Pos2::new(area.left(), y), width, tall, GAP, contents));
                y += tall + GAP;
            }
            // In the order of the rows, which the two arrangements share.
            let mut next = boxes.into_iter();
            let mut take = || next.next().unwrap_or(Rect::NOTHING);
            lfo(ui, take(), ed, "LFO 1", 0);
            lfo(ui, take(), ed, "LFO 2", 7);
            osc1(ui, take(), ed);
            osc2(ui, take(), ed);
            vcf(ui, take(), ed);
            vca(ui, take(), ed, vca_mode);
            voice(ui, take(), ed);
            env(ui, take(), ed, "VCA ENVELOPE", 53, 57, 58, Color32::from_rgb(250, 170, 40));
            env(ui, take(), ed, "VCF ENVELOPE", 62, 66, 67, Color32::from_rgb(70, 200, 90));
            env(ui, take(), ed, "MOD ENVELOPE", 71, 75, 76, Color32::from_rgb(90, 130, 250));
        });
    });
}
fn lfo(ui: &mut Ui, rect: Rect, ed: &mut Ed, title: &str, base: usize) {
    card(ui, rect, title, LFO_WIDTH, |ui| {
        let lfo = Lfo {
            shape: ed.get(base + 2),
            rate: ed.get(base),
            delay: ed.get(base + 1),
            slew: ed.get(base + 6),
            phase: ed.get(base + 5),
        };
        lfo_graph(ui, lfo, params::LFO_SHAPES.get(lfo.shape as usize).unwrap_or(&"?"));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let rate = if ed.get(base + 4) != 0 { Show::Notes } else { Show::Raw };
            fader(ui, ed, base, "Rate", FULL, rate);
            fader(ui, ed, base + 1, "Delay", FULL, Show::Raw);
            shape_slider(ui, ed, base + 2, &params::LFO_SHAPES);
            fader(ui, ed, base + 6, "Slew", FULL, Show::Raw);
            fader(ui, ed, base + 5, "Phase", SPREAD, Show::Degrees);
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = BUTTON_GAP;
            toggle(ui, ed, base + 3, "Key sync");
            toggle(ui, ed, base + 4, "Arp sync");
        });
        // 0 is Poly and 1 is Mono; everything above spreads the voices' phases.
        let phase = ed.get(base + 5);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = BUTTON_GAP;
            if ui.add(button(phase == 0, "Poly")).help("Poly: each voice has its own LFO.").clicked() {
                ed.set(base + 5, 0);
            }
            if ui.add(button(phase == 1, "Mono")).help("Mono: all voices share one LFO.").clicked() {
                ed.set(base + 5, 1);
            }
            if ui.add(button(phase > 1, "Spread")).help("Spread: each voice's LFO starts a little later than the last.").clicked() && phase <= 1 {
                ed.set(base + 5, 91);
            }
        });
    });
}

fn osc1(ui: &mut Ui, rect: Rect, ed: &mut Ed) {
    card(ui, rect, "OSC 1", OSC1_WIDTH, |ui| {
        ui.horizontal(|ui| {
            fader(ui, ed, 21, "P.mod", FULL, Show::Raw);
            fader(ui, ed, 25, "PWM", FULL, Show::Raw);
            fader(ui, ed, 23, "AT>Mod", FULL, Show::Raw);
            fader(ui, ed, 24, "MW>Mod", FULL, Show::Raw);
        });
        ui.add_space(4.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            dots(ui, ed, 14, &params::RANGES);
            ui.vertical(|ui| {
                fixed_choice(ui, ed, 22, "P.mod src", &params::PITCH_SOURCES, LIST_WIDTH);
                fixed_choice(ui, ed, 16, "PWM src", &params::PWM_SOURCES, LIST_WIDTH);
                fixed_choice(ui, ed, 38, "P.mod to", &params::PITCH_MOD_MODE, LIST_WIDTH);
            });
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = BUTTON_GAP;
            wave_toggle(ui, ed, 19, 3, "Saw");
            wave_toggle(ui, ed, 18, 2, "Square");
            toggle(ui, ed, 20, "Sync");
        });
    });
}

fn osc2(ui: &mut Ui, rect: Rect, ed: &mut Ed) {
    card(ui, rect, "OSC 2", OSC2_WIDTH, |ui| {
        ui.horizontal(|ui| {
            fader(ui, ed, 27, "Pitch", FULL, Show::Center(128));
            fader(ui, ed, 26, "Level", FULL, Show::Raw);
            fader(ui, ed, 28, "T.mod", FULL, Show::Raw);
            fader(ui, ed, 29, "P.mod", FULL, Show::Raw);
            fader(ui, ed, 33, "Noise", FULL, Show::Raw);
            fader(ui, ed, 30, "AT>Mod", FULL, Show::Raw);
            fader(ui, ed, 31, "MW>Mod", FULL, Show::Raw);
        });
        ui.add_space(4.0);
        ui.horizontal_top(|ui| {
            dots(ui, ed, 15, &params::RANGES);
            ui.vertical(|ui| {
                fixed_choice(ui, ed, 32, "P.mod src", &params::PITCH_SOURCES, LIST_WIDTH);
                fixed_choice(ui, ed, 17, "T.mod src", &params::PWM_SOURCES, LIST_WIDTH);
            });
        });
    });
}

fn vcf(ui: &mut Ui, rect: Rect, ed: &mut Ed) {
    card(ui, rect, "VCF", VCF_WIDTH, |ui| {
        ui.horizontal(|ui| {
            fader(ui, ed, 39, "Freq", FULL, Show::Raw);
            fader(ui, ed, 41, "Res", FULL, Show::Raw);
            fader(ui, ed, 42, "Env", FULL, Show::Raw);
            fader(ui, ed, 45, "LFO", FULL, Show::Raw);
            fader(ui, ed, 49, "Kybd", FULL, Show::Raw);
            fader(ui, ed, 43, "Vel", FULL, Show::Raw);
            fader(ui, ed, 44, "P.bend", FULL, Show::Raw);
            fader(ui, ed, 47, "AT>LFO", FULL, Show::Raw);
            fader(ui, ed, 48, "MW>LFO", FULL, Show::Raw);
        });
        buttons(ui, ed, 46, "LFO", &[(0, "LFO 1"), (1, "LFO 2")]);
        buttons(ui, ed, 50, "Envelope", &[(1, "Normal"), (0, "Inverted")]);
        buttons(ui, ed, 51, "Slope", &[(1, "2 pole"), (0, "4 pole")]);
    });
}

fn vca(ui: &mut Ui, rect: Rect, ed: &mut Ed, mode: &mut Option<u8>) {
    card(ui, rect, "VCA / HPF", VCA_WIDTH, |ui| {
        ui.horizontal(|ui| {
            fader(ui, ed, 80, "Level", FULL, Show::Raw);
            fader(ui, ed, 40, "HPF", FULL, Show::Raw);
            fader(ui, ed, 81, "Env", FULL, Show::Raw);
            fader(ui, ed, 82, "Vel", FULL, Show::Raw);
            fader(ui, ed, 83, "Pan", FULL, Show::Center(128));
        });
        toggle(ui, ed, 52, "Bass boost");
        if let Some(mode) = mode {
            ui.horizontal(|ui| {
                ui.label(RichText::new("VCA mode").small().weak());
                for (i, name) in VCA_MODE.iter().enumerate() {
                    if ui.add(button(*mode == i as u8, name)).help(crate::help::global(47)).clicked() {
                        *mode = i as u8;
                    }
                }
            });
        }
    });
}

fn voice(ui: &mut Ui, rect: Rect, ed: &mut Ed) {
    card(ui, rect, "VOICE / PORTAMENTO", VOICE_WIDTH, |ui| {
        ui.horizontal(|ui| {
            fader(ui, ed, 87, "Detune", FULL, Show::Raw);
            fader(ui, ed, 34, "Porta", FULL, Show::Raw);
            fader(ui, ed, 91, "Osc bal", FULL, Show::Center(128));
            fader(ui, ed, 88, "Drift", FULL, Show::Raw);
            fader(ui, ed, 89, "P.drift", FULL, Show::Raw);
            fader(ui, ed, 90, "Rate", FULL, Show::Raw);
        });
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                fixed_choice(ui, ed, 35, "Porta", &params::PORTA_MODES, VOICE_LIST_WIDTH);
                fixed_choice(ui, ed, 85, "Polyphony", &params::POLYPHONY, VOICE_LIST_WIDTH);
                fixed_choice(ui, ed, 84, "Priority", &params::PRIORITY, VOICE_LIST_WIDTH);
                fixed_choice(ui, ed, 86, "Trigger", &params::TRIGGER_MODES, VOICE_LIST_WIDTH);
            });
            ui.vertical(|ui| {
                signed(ui, ed, 36, "Bend up");
                signed(ui, ed, 37, "Bend down");
                let mut transpose = ed.get(P::TRANSPOSE) as i16 - 128;
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut transpose).range(-48..=48).speed(0.2)).help("Transpose: shifts this preset's pitch in semitones.");
                    ui.label(RichText::new("Transpose").small().weak());
                });
                ed.set(P::TRANSPOSE, (transpose + 128) as u8);
                toggle(ui, ed, 92, "Osc key reset");
            });
        });
    });
}
/// A byte holding a signed number of semitones.
fn signed(ui: &mut Ui, ed: &mut Ed, offset: usize, label: &str) {
    let mut v = ed.get(offset) as i8;
    ui.horizontal(|ui| {
        ui.add(egui::DragValue::new(&mut v).range(-24..=24).speed(0.2)).help(crate::help::parameter(offset).unwrap_or(label));
        ui.label(RichText::new(label).small().weak());
    });
    ed.set(offset, v as u8);
}

#[allow(clippy::too_many_arguments)]
fn env(ui: &mut Ui, rect: Rect, ed: &mut Ed, title: &str, adsr: usize, trigger: usize, curves: usize, color: Color32) {
    card(ui, rect, title, ENV_WIDTH, |ui| {
        envelope(ui, ed, adsr, curves, color);
        // These four are the envelope faders on the front panel.
        egui::Frame::new().fill(pal().plate).corner_radius(6).inner_margin(egui::Margin::symmetric(6, 2)).show(ui, |ui| {
            stages(ui, ed, adsr, "Time", "Attack, decay and release times, and the sustain level");
        });
        egui::Frame::new().inner_margin(egui::Margin::symmetric(6, 0)).show(ui, |ui| {
            stages(ui, ed, curves, "Curve", "Shape of each stage; 128 is a straight line");
        });        fixed_choice(ui, ed, trigger, "Trigger", &params::ENV_TRIGGERS, LIST_WIDTH);
    });
}

/// The A, D, S and R values of four consecutive bytes, in columns.
fn stages(ui: &mut Ui, ed: &mut Ed, first: usize, label: &str, hint: &str) {
    ui.horizontal(|ui| {
        ui.add_sized([40.0, 18.0], egui::Label::new(RichText::new(label).small().weak())).help(hint);
        for (i, name) in ["A", "D", "S", "R"].iter().enumerate() {
            let mut v = ed.get(first + i);
            ui.label(RichText::new(*name).small().weak());
            let number = ui.add_sized([38.0, 18.0], egui::DragValue::new(&mut v).speed(1.0)).about(first + i);
            if !modulate::holding_right(ui) {
                ed.set(first + i, v);
            }
            modulate::boxed(ui, ed, &number, first + i);
        }
    });
}
