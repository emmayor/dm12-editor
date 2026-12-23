//! Playing from another MIDI controller, and hearing the synth through an audio input.

use crate::help::Help;
use crate::audio::{self, DeviceEntry};
use crate::theme::pal;
use crate::widgets::{card, centered};
use crate::{App, Command};
use eframe::egui::{self, Color32, RichText, Sense, Ui};
use std::time::{Duration, Instant};

/// How long a controller's activity light stays on.
const LIGHT: Duration = Duration::from_millis(150);
const RETRY: Duration = Duration::from_secs(3);
/// Looking for a missing ASIO driver loads the others, so do it less often.
const ASIO_RETRY: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct State {
    pub devices: audio::Devices,
    pub available: Vec<String>,
    pub open: Vec<String>,
    pub activity: std::collections::BTreeMap<String, Instant>,
    monitor: Option<audio::Monitor>,
    error: Option<String>,
    retry: Option<Instant>,
    /// Left and right, as last drawn.
    level: [f32; 2],
}

impl State {
    pub fn new() -> Self {
        Self { devices: audio::devices(), ..Default::default() }
    }
}

impl App {
    pub fn save_prefs(&mut self) {
        if let Err(e) = self.prefs.save() {
            self.set_status(format!("Could not save the settings: {e}"), true);
        }
    }

    pub fn send_controller_channel(&self) {
        let channel = self.prefs.controller_channel.map(|c| c.clamp(1, 16) - 1);
        self.midi.send(Command::SetControllerChannel(channel));
    }

    /// Starts, stops or restarts the audio to match the preferences.
    pub fn restart_monitor(&mut self) {
        self.play.monitor = None;
        self.play.error = None;
        self.play.retry = None;
        self.play.level = [0.0; 2];
        let p = &self.prefs;
        let Some(input) = p.audio_input.as_deref().filter(|_| p.monitor) else { return };
        match audio::start(input, p.audio_output.as_deref(), (p.left, p.right), p.volume) {
            Ok(monitor) => self.play.monitor = Some(monitor),
            Err(e) => {
                self.play.error = Some(e);
                let asio = audio::is_asio(input);
                self.play.retry = Some(Instant::now() + if asio { ASIO_RETRY } else { RETRY });
            }
        }
    }

    fn uses_asio(&self) -> bool {
        let p = &self.prefs;
        [&p.audio_input, &p.audio_output].into_iter().flatten().any(|id| audio::is_asio(id))
    }

    /// Called when the Play tab is opened; leaves running ASIO audio alone.
    pub fn open_play_page(&mut self) {
        if self.play.monitor.is_none() || !self.uses_asio() {
            self.play.devices = audio::devices();
        }
    }

    /// Recovers the audio after a device is unplugged and comes back. Called every frame.
    pub fn watch_monitor(&mut self, ctx: &egui::Context) {
        if let Some(failure) = self.play.monitor.as_ref().and_then(|m| m.shared.failure()) {
            self.play.monitor = None;
            self.set_status(format!("Audio monitoring stopped: {failure}"), true);
            self.play.error = Some(failure);
            self.play.retry = Some(Instant::now() + RETRY);
        }
        if let Some(due) = self.play.retry {
            if Instant::now() >= due {
                self.restart_monitor();
            } else {
                ctx.request_repaint_after(due - Instant::now());
            }
        }
    }

    pub fn play_page(&mut self, ui: &mut Ui) {
        const WIDTH: f32 = 480.0;
        let view = ui.available_size();
        // The controller box grows with the list.
        let count = self.play.available.len().max(self.prefs.controllers.len());
        let heights = [130.0 + count.max(1) as f32 * 26.0, 260.0];
        egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
            centered(ui, view, |ui| {
                for (title, height) in ["MIDI CONTROLLERS", "AUDIO MONITOR"].into_iter().zip(heights) {
                    let (area, _) = ui.allocate_exact_size(egui::vec2(WIDTH, height), Sense::hover());
                    card(ui, area, title, WIDTH - 24.0, |ui| match title {
                        "MIDI CONTROLLERS" => self.controller_box(ui),
                        _ => self.audio_box(ui),
                    });
                }
            });
        });
    }
    fn controller_box(&mut self, ui: &mut Ui) {
        ui.label(RichText::new("Tick the controllers that should play the synth.").weak());
        // Chosen controllers stay listed while unplugged, so they can be unticked.
        let mut names = self.play.available.clone();
        names.extend(self.prefs.controllers.iter().filter(|n| !self.play.available.contains(n)).cloned());
        if names.is_empty() {
            ui.label("No MIDI controller found. Plug one in and it appears here.");
        }
        let mut changed = false;
        for name in &names {
            ui.horizontal(|ui| {
                let lit = self.play.activity.get(name).is_some_and(|t| t.elapsed() < LIGHT);
                let (rect, light) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 4.5, if lit { pal().accent } else { pal().dim });
                light.help("Lights up when this controller sends something.");
                let mut on = self.prefs.controllers.contains(name);
                if ui.checkbox(&mut on, name).help("Let this controller play the synth.").changed() {
                    if on {
                        self.prefs.controllers.insert(name.clone());
                    } else {
                        self.prefs.controllers.remove(name);
                    }
                    changed = true;
                }
                if !self.play.available.contains(name) {
                    ui.label(RichText::new("unplugged").small().weak());
                } else if on && !self.play.open.contains(name) {
                    ui.label(RichText::new("in use elsewhere?").small().color(pal().warn));
                }
            });
            if self.play.activity.get(name).is_some_and(|t| t.elapsed() < LIGHT) {
                ui.ctx().request_repaint_after(LIGHT);
            }
        }
        if changed {
            self.midi.send(Command::SetControllers(self.prefs.controllers.clone()));
            self.save_prefs();
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Input channel");
            let name = |c: Option<u8>| c.map_or_else(|| "Any".to_string(), |c| c.to_string());
            let before = self.prefs.controller_channel;
            let help = "Listen to the controllers on every MIDI channel, or on one only.";
            egui::ComboBox::from_id_salt("controller-channel")
                .width(70.0)
                .height(460.0)
                .selected_text(name(before))
                .show_ui(ui, |ui| {
                    for c in std::iter::once(None).chain((1..=16).map(Some)) {
                        ui.selectable_value(&mut self.prefs.controller_channel, c, name(c));
                    }
                })
                .response
                .help(help);
            if self.prefs.controller_channel != before {
                self.send_controller_channel();
                self.save_prefs();
            }
        });
        ui.label(
            RichText::new("Notes, wheels, pedals and knobs are sent on the synth's channel, whichever channel they arrived on.")
                .small()
                .weak(),
        );
    }

    fn audio_box(&mut self, ui: &mut Ui) {
        let (mut restart, mut save) = (false, false);
        restart |= device_list(ui, "Input", &self.play.devices.inputs, &mut self.prefs.audio_input, "Choose an input");
        restart |= device_list(ui, "Output", &self.play.devices.outputs, &mut self.prefs.audio_output, "System default");

        let input = self.prefs.audio_input.as_ref();
        let channels = self.play.devices.inputs.iter().find(|d| Some(&d.id) == input).map_or(2, |d| d.channels);
        ui.horizontal(|ui| {
            for (label, channel) in [("Left", &mut self.prefs.left), ("Right", &mut self.prefs.right)] {
                ui.label(label);
                let help = "Which channel of the audio input feeds this side of the monitor.";
                egui::ComboBox::from_id_salt(("channel", label))
                    .width(60.0)
                    .selected_text((*channel + 1).to_string())
                    .show_ui(ui, |ui| {
                        for c in 0..channels {
                            restart |= ui.selectable_value(channel, c, (c + 1).to_string()).changed();
                        }
                    }).response.help(help);
            }
            ui.label(RichText::new("input channels").small().weak());
        });

        ui.horizontal(|ui| {
            ui.label("Volume");
            let slider = ui.add(
                egui::Slider::new(&mut self.prefs.volume, 0.0..=2.0)
                    .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
            ).help("Monitoring volume on this computer.");
            if slider.changed() {
                if let Some(m) = &self.play.monitor {
                    m.shared.set_volume(self.prefs.volume);
                }
            }
            save |= slider.drag_stopped() || (slider.changed() && !slider.dragged());
        });

        ui.horizontal(|ui| {
            let ready = self.prefs.audio_input.is_some();
            restart |= ui.add_enabled(ready, egui::Checkbox::new(&mut self.prefs.monitor, "Monitor")).help("Hear the synth through this computer.").changed();
            if ui.button("Refresh devices").help("Look for audio devices again.").clicked() {
                // Stop first: a running ASIO driver hides the others.
                self.play.monitor = None;
                self.play.devices = audio::devices();
                restart = true;
            }
        });
        self.meter(ui);
        if let Some(error) = &self.play.error {
            ui.colored_label(pal().warn, error);
        } else if let Some(m) = &self.play.monitor {
            ui.label(RichText::new(&m.description).small().weak());
        }
        ui.label(
            RichText::new("Use headphones, or an input that is not a microphone, to avoid feedback.")
                .small()
                .weak(),
        );

        if restart {
            self.restart_monitor();
        }
        if restart || save {
            self.save_prefs();
        }
    }

    /// A bar for each side on a 60 dB scale, green turning to yellow and red towards full.
    fn meter(&mut self, ui: &mut Ui) {
        if let Some(monitor) = &self.play.monitor {
            // Rises at once and falls gently.
            for (level, peak) in self.play.level.iter_mut().zip(monitor.shared.take_peaks()) {
                *level = peak.max(*level * 0.85);
            }
            ui.ctx().request_repaint_after(Duration::from_millis(40));
        }
        for (name, level) in ["L", "R"].into_iter().zip(self.play.level) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.add_sized([10.0, 10.0], egui::Label::new(RichText::new(name).small().weak()));
                let (rect, meter) = ui.allocate_exact_size(egui::vec2(366.0, 10.0), Sense::hover());
                meter.help("Level coming from the audio input, left and right.");
                ui.painter().rect_filled(rect, 2.0, pal().track);
                let t = ((20.0 * level.max(1e-4).log10() + 60.0) / 60.0).clamp(0.0, 1.0);
                // One segment for each dB.
                let step = rect.width() / 60.0;
                for i in 0..(t * 60.0).round() as usize {
                    let at = egui::pos2(rect.left() + i as f32 * step, rect.top());
                    let segment = egui::Rect::from_min_size(at, egui::vec2(step - 1.0, rect.height()));
                    ui.painter().rect_filled(segment, 0.0, meter_color((i as f32 + 0.5) / 60.0));
                }
            });
        }
    }
}

/// The colour at a point along the meter: green up to -18 dB, yellow around -9, red at the top.
fn meter_color(t: f32) -> Color32 {
    let green = Color32::from_rgb(60, 200, 80);
    let yellow = Color32::from_rgb(235, 205, 50);
    let red = Color32::from_rgb(235, 60, 50);
    if t < 0.85 {
        green.lerp_to_gamma(yellow, ((t - 0.7) / 0.15).clamp(0.0, 1.0))
    } else {
        yellow.lerp_to_gamma(red, ((t - 0.85) / 0.12).clamp(0.0, 1.0))
    }
}

/// Returns true when another device is picked.
fn device_list(ui: &mut Ui, label: &str, devices: &[DeviceEntry], chosen: &mut Option<String>, none: &str) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.add_sized([50.0, 18.0], egui::Label::new(label));
        let text = match chosen {
            Some(id) => devices.iter().find(|d| d.id == *id).map_or("(unplugged)", |d| d.name.as_str()),
            None => none,
        };
        let help = if label == "Input" { "Audio input the synth is plugged into." } else { "Where monitoring is heard." };
        egui::ComboBox::from_id_salt(("audio", label)).width(320.0).selected_text(text).show_ui(ui, |ui| {
            if label == "Output" {
                changed |= ui.selectable_value(chosen, None, none).changed();
            }
            for d in devices {
                changed |= ui.selectable_value(chosen, Some(d.id.clone()), &d.name).changed();
            }
        }).response.help(help);
    });
    changed
}
