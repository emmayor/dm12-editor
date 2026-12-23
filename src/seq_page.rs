//! Control sequencer and arpeggiator, including arpeggiator pattern editing.

use crate::help::Help;
use crate::modulate;
use crate::params::{self, P};
use crate::protocol::{Pattern, PATTERNS};
use crate::theme::pal;
use crate::widgets::{choice, group, toggle, Ed};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Ui};

const STEPS: usize = 32;
const RULER: f32 = 22.0;

/// The strip above a step grid: step numbers, and a "]" marking where the pattern ends.
/// Click or drag it to move the end. Returns its place and the new length.
fn ruler(ui: &mut Ui, width: f32, length: usize, min: usize) -> (Rect, usize) {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, RULER), Sense::click_and_drag());
    let step = width / STEPS as f32;
    let mut new = length;
    if let Some(pos) = response.interact_pointer_pos() {
        if response.clicked() || response.dragged() {
            // Clicking inside a step ends the pattern after it; dragging snaps to the nearest edge.
            let steps = (pos.x - rect.left()) / step;
            let steps = if response.clicked() { steps.ceil() } else { steps.round() };
            new = (steps.max(0.0) as usize).clamp(min, STEPS);
        }
    }
    let response = response.on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
    response.help(format!("{new} steps. Click or drag the ] to move the end of the pattern."));
    let p = pal();
    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, p.track);
    let played = Rect::from_min_size(rect.min, egui::vec2(new as f32 * step, RULER));
    painter.rect_filled(played, 4.0, p.accent.gamma_multiply(0.22));
    for i in 0..STEPS {
        let ink = if i < new { p.text } else { p.weak };
        let at = Pos2::new(rect.left() + (i as f32 + 0.5) * step, rect.center().y);
        painter.text(at, Align2::CENTER_CENTER, (i + 1).to_string(), FontId::monospace(9.0), ink);
    }
    (rect, new)
}

/// Draws the "]" at the end of the pattern, from the ruler down over the steps.
fn end_bracket(ui: &Ui, ruler: Rect, length: usize, bottom: f32) {
    let x = ruler.left() + ruler.width() * length as f32 / STEPS as f32 - 1.5;
    let x = x.min(ruler.right() - 1.5);
    let stroke = Stroke::new(3.0, pal().warn);
    let points = vec![
        Pos2::new(x - 9.0, ruler.top() + 1.5),
        Pos2::new(x, ruler.top() + 1.5),
        Pos2::new(x, bottom - 1.5),
        Pos2::new(x - 9.0, bottom - 1.5),
    ];
    ui.painter().line(points, stroke);
}

pub fn sequencer(ui: &mut Ui, ed: &mut Ed) {
    egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
        group(ui, "CONTROL SEQUENCER", |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                toggle(ui, ed, P::SEQ_ON, "Sequencer on");
                choice(ui, ed, P::SEQ_CLOCK, "Note length", &params::SEQ_CLOCKS);
                choice(ui, ed, P::SEQ_KEY_LOOP, "Key / loop", &params::KEY_LOOP);
            });
            ui.horizontal(|ui| {
                swing(ui, ed, P::SEQ_SWING);
                let mut slew = ed.get(P::SEQ_SLEW);
                ui.label("Slew");
                let response = ui.add(egui::Slider::new(&mut slew, 0..=255)).about(P::SEQ_SLEW);
                if !modulate::holding_right(ui) {
                    ed.set(P::SEQ_SLEW, slew);
                }
                modulate::slider(ui, ed, &response, P::SEQ_SLEW, ed.get(P::SEQ_SLEW), (0, 255, 255));
            });
        });
        let hint = "Drag across the bars to draw, right-click a step to skip it, drag the ] to set the length.";
        ui.label(RichText::new(hint).small().weak());

        // Stored as 0..=30 for 2..=32 steps.
        let width = ui.available_width().max(640.0);
        let (strip, length) = ruler(ui, width, ed.get(P::SEQ_LENGTH) as usize + 2, 2);
        ed.set(P::SEQ_LENGTH, (length - 2) as u8);
        let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 300.0), Sense::click_and_drag());
        let area = Rect::from_min_max(rect.min, rect.max - egui::vec2(0.0, 22.0));
        let step_width = area.width() / STEPS as f32;
        if let Some(pos) = response.interact_pointer_pos() {
            let step = (((pos.x - area.left()) / step_width).max(0.0) as usize).min(STEPS - 1);
            if response.secondary_clicked() {
                ed.set(P::SEQ_STEPS + step, 0);
            } else if response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down()) {
                let t = ((area.bottom() - pos.y) / area.height()).clamp(0.0, 1.0);
                // 0 is "skip", so drawn values span 1..=255 with 128 as zero.
                ed.set(P::SEQ_STEPS + step, (1.0 + t * 254.0).round() as u8);
            }
        }
        response.help("Sequencer steps: drag to draw values, right-click a step to skip it.");
        let painter = ui.painter();
        painter.rect_filled(area, 4.0, pal().track);
        painter.line_segment(
            [Pos2::new(area.left(), area.center().y), Pos2::new(area.right(), area.center().y)],
            Stroke::new(1.0, pal().weak),
        );
        for i in 0..STEPS {
            let value = ed.get(P::SEQ_STEPS + i);
            let x = area.left() + i as f32 * step_width;
            let active = i < length;
            let color = if active { pal().accent } else { pal().dim };
            let centre = x + step_width * 0.5;
            if value == 0 {
                painter.text(Pos2::new(centre, area.center().y), Align2::CENTER_CENTER, "×", FontId::proportional(18.0), color);
            } else {
                let y = area.bottom() - (value as f32 - 1.0) / 254.0 * area.height();
                let bar = Rect::from_two_pos(Pos2::new(x + 2.0, area.center().y), Pos2::new(x + step_width - 2.0, y));
                painter.rect_filled(bar, 2.0, color.gamma_multiply(0.7));
                painter.line_segment([Pos2::new(x + 2.0, y), Pos2::new(x + step_width - 2.0, y)], Stroke::new(2.0, color));
            }
            let text = if value == 0 { "–".into() } else { format!("{}", value as i16 - 128) };
            painter.text(Pos2::new(centre, rect.bottom()), Align2::CENTER_BOTTOM, text, FontId::monospace(9.0), pal().weak);
        }
        end_bracket(ui, strip, length, area.bottom());
    });
}

fn swing(ui: &mut Ui, ed: &mut Ed, offset: usize) {
    let mut value = ed.get(offset).min(25) + 50;
    ui.label("Swing");
    ui.add(egui::Slider::new(&mut value, 50..=75).suffix("%")).help(crate::help::parameter(offset).unwrap_or_default());
    ed.set(offset, value - 50);
}

/// What the arpeggiator page asks of the synth.
pub enum PatternAction {
    /// The pattern being edited changed.
    Edited,
    Load(u8),
    Save(u8),
    Reload,
}

pub fn pattern_name(n: u8) -> String {
    match n {
        0 => "None".into(),
        1..=32 => format!("Preset-{n}"),
        _ => format!("User-{}", n - 32),
    }
}

pub fn arpeggiator(
    ui: &mut Ui,
    ed: &mut Ed,
    pattern: Option<&mut Pattern>,
    user_slot: &mut u8,
) -> Option<PatternAction> {
    let mut action = None;
    egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
        group(ui, "ARPEGGIATOR", |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                toggle(ui, ed, P::ARP_ON, "Arp on");
                toggle(ui, ed, 161, "Hold");
                toggle(ui, ed, 159, "Key sync");
                choice(ui, ed, 156, "Mode", &params::ARP_MODES);
                choice(ui, ed, 158, "Clock", &params::ARP_CLOCKS);
            });
            ui.horizontal(|ui| {
                let mut bpm = ed.get(157) as u16 + 20;
                ui.label("Rate");
                ui.add(egui::Slider::new(&mut bpm, 20..=275).suffix(" BPM")).about(157);
                ed.set(157, (bpm - 20) as u8);
                let mut gate = ed.get(160);
                ui.label("Gate");
                let response = ui.add(egui::Slider::new(&mut gate, 0..=255)).about(160);
                if !modulate::holding_right(ui) {
                    ed.set(160, gate);
                }
                modulate::slider(ui, ed, &response, 160, ed.get(160), (0, 255, 255));
                swing(ui, ed, 163);
                let mut octaves = ed.get(164) + 1;
                ui.label("Octaves");
                ui.add(egui::Slider::new(&mut octaves, 1..=6)).about(164);
                ed.set(164, octaves - 1);
            });
            let mut selected = ed.get(162);
            ui.horizontal(|ui| {
                ui.label("Pattern");
                egui::ComboBox::from_id_salt("arp-pattern")
                    .height(420.0)
                    .selected_text(pattern_name(selected))
                    .show_ui(ui, |ui| {
                        for n in 0..=64 {
                            ui.selectable_value(&mut selected, n, pattern_name(n));
                        }
                    }).response.help(crate::help::parameter(162).unwrap_or_default());
            });
            ed.set(162, selected);
        });

        group(ui, "PATTERN EDITOR", |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label("User slot");
                egui::ComboBox::from_id_salt("user-slot")
                    .height(420.0)
                    .selected_text(format!("User-{}", *user_slot + 1))
                    .show_ui(ui, |ui| {
                        for n in 0..PATTERNS as u8 {
                            ui.selectable_value(user_slot, n, format!("User-{}", n + 1));
                        }
                    }).response.help("Which of the synth's 32 user patterns to load or save.");
                if ui.button("Load").help("Read this user pattern into the editor.").clicked() {
                    action = Some(PatternAction::Load(*user_slot));
                }
                if ui.button("Save").help("Overwrite this user pattern on the synth, after asking.").clicked() {
                    action = Some(PatternAction::Save(*user_slot));
                }
                if ui.button("Reload current").help("Read the pattern the current preset is using again.").clicked() {
                    action = Some(PatternAction::Reload);
                }
            });
            let Some(pattern) = pattern else {
                ui.label(RichText::new("Waiting for the pattern from the synth…").weak());
                return;
            };
            let width = ui.available_width().max(640.0);
            let (strip, length) = ruler(ui, width, pattern.len(), 1);
            // Like the bars, the new length is sent once the drag ends.
            let id = ui.scope_id().with("length-changed");
            if length != pattern.len() {
                pattern.set_len(length);
                ui.data_mut(|d| d.insert_temp(id, true));
            }
            if !ui.input(|i| i.pointer.primary_down()) && ui.data_mut(|d| d.remove_temp::<bool>(id)).unwrap_or(false) {
                action = Some(PatternAction::Edited);
            }
            for (title, gate) in [("Velocity", false), ("Gate", true)] {
                ui.label(RichText::new(title).small().weak());
                if bars(ui, pattern, gate) {
                    action = Some(PatternAction::Edited);
                }
            }
            end_bracket(ui, strip, pattern.len(), ui.min_rect().bottom());
        });
    });
    action
}

/// One row of 32 drawable bars. Returns true once a drawing stroke ends.
fn bars(ui: &mut Ui, pattern: &mut Pattern, gate: bool) -> bool {
    let width = ui.available_width().max(640.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 120.0), Sense::click_and_drag());
    let step_width = rect.width() / STEPS as f32;
    let mut drawn = false;
    if let Some(pos) = response.interact_pointer_pos().filter(|_| ui.input(|i| i.pointer.primary_down())) {
        let step = (((pos.x - rect.left()) / step_width).max(0.0) as usize).min(STEPS - 1);
        let value = (((rect.bottom() - pos.y) / rect.height()).clamp(0.0, 1.0) * 127.0).round() as u8;
        let old = if gate { pattern.gate(step) } else { pattern.velocity(step) };
        if old != value {
            if gate {
                pattern.set_gate(step, value);
            } else {
                pattern.set_velocity(step, value);
            }
            drawn = true;
        }
    }
    let response = response.help(if gate {
        "Gate of each pattern step: how long the note sounds. Drag to draw."
    } else {
        "Velocity of each pattern step: how hard the note plays. Drag to draw."
    });
    // Send once per stroke rather than on every step crossed.
    let id = response.id;
    if drawn {
        ui.data_mut(|d| d.insert_temp(id, true));
    }
    let finished = !ui.input(|i| i.pointer.primary_down())
        && ui.data_mut(|d| d.remove_temp::<bool>(id)).unwrap_or(false);

    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, pal().track);
    for i in 0..STEPS {
        let value = if gate { pattern.gate(i) } else { pattern.velocity(i) };
        let x = rect.left() + i as f32 * step_width;
        let top = rect.bottom() - value as f32 / 127.0 * rect.height();
        let color = if i >= pattern.len() {
            pal().dim
        } else if gate {
            Color32::from_rgb(90, 160, 240)
        } else {
            pal().accent
        };
        painter.rect_filled(Rect::from_min_max(Pos2::new(x + 2.0, top), Pos2::new(x + step_width - 2.0, rect.bottom())), 2.0, color);
        painter.text(Pos2::new(x + step_width * 0.5, rect.top() + 2.0), Align2::CENTER_TOP, value.to_string(), FontId::monospace(9.0), pal().weak);
    }
    finished
}
