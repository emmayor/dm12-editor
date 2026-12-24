//! Controls bound to bytes of the edit buffer.

use crate::fx::NOTES;
use crate::help::Help;
use crate::modulate;
use crate::protocol::Program;
use crate::theme::pal;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui};

/// Padding a card puts around its content, both sides together.
const CARD_PAD: f32 = 20.0;
/// The size parameters are named in.
const LABEL_SIZE: f32 = 11.5;
/// Parameter buttons are all this wide, so that rows of them line up in columns. It is the most
/// that lets three share the narrowest boxes.
const BUTTON_WIDTH: f32 = 66.0;
/// The usual width of a drop-down list.
pub const LIST_WIDTH: f32 = 104.0;
const LIST_HEIGHT: f32 = 20.0;
const FADER_SIZE: egui::Vec2 = egui::Vec2::new(44.0, 138.0);
/// The settings with a fader of their own on the front panel: both LFOs' rate and delay, the
/// oscillator and noise faders, the filter, VCA level, high pass and unison detune.
const HARDWARE_FADERS: [usize; 19] = [0, 1, 7, 8, 21, 25, 26, 27, 28, 29, 33, 39, 40, 41, 42, 45, 49, 80, 87];

/// The program being edited, plus the offsets changed during this frame.
pub struct Ed<'a> {
    pub p: &'a mut Program,
    pub changes: &'a mut Vec<usize>,
}

impl Ed<'_> {
    pub fn get(&self, offset: usize) -> u8 {
        self.p.get(offset)
    }

    pub fn set(&mut self, offset: usize, value: u8) {
        if self.p.get(offset) != value {
            self.p.set(offset, value);
            self.changes.push(offset);
        }
    }
}

/// How a fader value is written under it.
#[derive(Clone, Copy)]
pub enum Show {
    Raw,
    /// Zero sits at the given byte value.
    Center(u8),
    /// A tempo-synced LFO rate: the fader steps through `fx::NOTES`.
    Notes,
    /// An LFO's phase: the spread between voices in degrees, or Poly or Mono, when the fader
    /// is disabled.
    Degrees,
}

/// The note length a synced LFO rate stands for, taking the range to be shared equally. The
/// manual does not say how the synth divides it.
fn note_step(raw: u8) -> usize {
    raw as usize * NOTES.len() / 256
}

/// The rate to store for a note length: the middle of its share, or the very end of the range.
fn note_raw(step: usize) -> u8 {
    match step {
        0 => 0,
        s if s + 1 >= NOTES.len() => 255,
        s => ((s * 256 + 128) / NOTES.len()) as u8,
    }
}

impl Show {
    fn text(self, v: u8) -> String {
        match self {
            Show::Raw => v.to_string(),
            Show::Center(c) => format!("{:+}", v as i16 - c as i16),
            Show::Notes => NOTES[note_step(v)].to_string(),
            Show::Degrees => match v {
                0 => "Poly".into(),
                1 => "Mono".into(),
                _ => format!("{}\u{b0}", v - 1),
            },
        }
    }
}

/// Vertical fader. Drag to change (Shift for fine), double-click for the default value.
pub fn fader(ui: &mut Ui, ed: &mut Ed, offset: usize, label: &str, range: (u8, u8), show: Show) {
    let disabled = matches!(show, Show::Degrees) && ed.get(offset) < 2;
    // A disabled fader still takes the click that opens its modulation menu.
    let sense = if disabled { Sense::click() } else { Sense::click_and_drag() };
    let (rect, response) = ui.allocate_exact_size(FADER_SIZE, sense);
    let response = response.about(offset);
    let (min, max) = (range.0 as f32, range.1 as f32);
    let track = Rect::from_min_max(
        Pos2::new(rect.center().x - 3.0, rect.top() + 6.0),
        Pos2::new(rect.center().x + 3.0, rect.bottom() - 34.0),
    );
    let value = ed.get(offset);

    // The unrounded value is kept while dragging so slow drags still move.
    let id = response.id;
    if response.drag_started() {
        ui.data_mut(|d| d.insert_temp(id, value as f32));
    }
    if response.dragged_by(egui::PointerButton::Primary) {
        let fine = if ui.input(|i| i.modifiers.shift) { 0.2 } else { 1.0 };
        let step = -response.drag_delta().y * (max - min) / track.height() * fine;
        let exact = (ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(value as f32) + step).clamp(min, max);
        ui.data_mut(|d| d.insert_temp(id, exact));
        let new = exact.round() as u8;
        match show {
            // Left as it is until the drag reaches another note length.
            Show::Notes if note_step(new) == note_step(ed.get(offset)) => {}
            Show::Notes => ed.set(offset, note_raw(note_step(new))),
            _ => ed.set(offset, new),
        }
    }
    if response.double_clicked() && !disabled {
        ed.set(offset, Program::init().get(offset).clamp(range.0, range.1));
    }

    let routes = modulate::menu(ed, &response, offset);
    let value = ed.get(offset);
    let t = match show {
        // Even steps, so the knob rests only on note lengths.
        Show::Notes => note_step(value) as f32 / (NOTES.len() - 1) as f32,
        _ => ((value as f32 - min) / (max - min)).clamp(0.0, 1.0),
    };
    let y = track.bottom() - t * track.height();
    let painter = ui.painter();
    let physical = HARDWARE_FADERS.contains(&offset);
    if physical {
        painter.rect_filled(rect.expand2(egui::vec2(0.0, 3.0)), 6.0, pal().plate);
    }
    painter.rect_filled(track, 3.0, if physical { pal().plate_track } else { pal().track });
    if !disabled {
        painter.rect_filled(Rect::from_min_max(Pos2::new(track.left(), y), track.max), 3.0, pal().accent.gamma_multiply(0.55));
    }
    if let Show::Notes = show {
        for step in 0..NOTES.len() {
            let at = track.bottom() - step as f32 / (NOTES.len() - 1) as f32 * track.height();
            painter.hline(track.right() + 2.0..=track.right() + 5.0, at, Stroke::new(1.0, pal().dim));
        }
    }
    let knob = Rect::from_center_size(Pos2::new(track.center().x, y), egui::vec2(24.0, 9.0));
    let hot = response.hovered() || response.dragged();
    let knob_ink = if disabled { pal().dim } else if hot { pal().knob_hot } else { pal().knob };
    painter.rect_filled(knob, 2.0, knob_ink);
    painter.text(
        Pos2::new(rect.center().x, rect.bottom() - 16.0),
        Align2::CENTER_BOTTOM,
        show.text(value),
        FontId::monospace(11.0),
        if disabled { pal().weak.gamma_multiply(0.6) } else { pal().text },
    );
    painter.text(
        Pos2::new(rect.center().x, rect.bottom()),
        Align2::CENTER_BOTTOM,
        label,
        FontId::proportional(LABEL_SIZE),
        if disabled { pal().weak.gamma_multiply(0.6) } else { pal().weak },
    );
    if !routes.is_empty() {
        modulate::border(painter, rect.expand2(egui::vec2(0.0, 3.0)), &routes);
        modulate::upright(painter, track, 15.0, value, (range.0, range.1, range.1), &routes);
    }
}

/// Drop-down list for a byte whose value is an index into `names`.
pub fn choice(ui: &mut Ui, ed: &mut Ed, offset: usize, label: &str, names: &[&str]) {
    drop_down(ui, ed, offset, label, names, None);
}

/// A `choice` which stays the given width whatever it says.
pub fn fixed_choice(ui: &mut Ui, ed: &mut Ed, offset: usize, label: &str, names: &[&str], width: f32) {
    drop_down(ui, ed, offset, label, names, Some(width));
}

fn drop_down(ui: &mut Ui, ed: &mut Ed, offset: usize, label: &str, names: &[&str], fixed: Option<f32>) {
    let mut value = ed.get(offset);
    ui.horizontal(|ui| {
        ui.add_sized([60.0, 18.0], egui::Label::new(egui::RichText::new(label).small().weak()).truncate());
        let mut show = |ui: &mut Ui| {
            let mut list = egui::ComboBox::from_id_salt(("choice", offset))
                .width(fixed.unwrap_or(LIST_WIDTH))
                .height(420.0)
                .selected_text(names.get(value as usize).copied().unwrap_or("?"));
            if fixed.is_some() {
                list = list.truncate();
            }
            list.show_ui(ui, |ui| {
                for (i, name) in names.iter().enumerate() {
                    ui.selectable_value(&mut value, i as u8, *name);
                }
            }).response.help(crate::help::parameter(offset).unwrap_or(label));
        };
        match fixed {
            // The list cuts its text to the room it has, not to its own width, so the room is
            // that.
            Some(width) => {
                ui.allocate_ui_with_layout(egui::vec2(width, LIST_HEIGHT), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.set_max_width(width);
                    show(ui);
                });
            }
            None => show(ui),
        }
    });
    ed.set(offset, value);
}

/// The buttons of parameters.
pub fn button(on: bool, text: &str) -> egui::Button<'_> {
    egui::Button::selectable(on, text)
        .frame_when_inactive(true)
        .min_size(egui::vec2(BUTTON_WIDTH, 0.0))
}

/// A row of buttons for a byte with a few named values, listed in the order they are shown.
pub fn buttons(ui: &mut Ui, ed: &mut Ed, offset: usize, label: &str, choices: &[(u8, &str)]) {
    ui.horizontal(|ui| {
        ui.add_sized([60.0, 18.0], egui::Label::new(egui::RichText::new(label).small().weak()));
        for &(value, name) in choices {
            if ui.add(button(ed.get(offset) == value, name)).about(offset).clicked() {
                ed.set(offset, value);
            }
        }
    });
}

/// Lit button for an on/off byte.
pub fn toggle(ui: &mut Ui, ed: &mut Ed, offset: usize, label: &str) {
    let mut on = ed.get(offset) != 0;
    if ui.add(button(on, label)).about(offset).clicked() {
        on = !on;
        ed.set(offset, on as u8);
    }
}

/// A titled box.
pub fn group(ui: &mut Ui, title: &str, content: impl FnOnce(&mut Ui)) {
    let frame = egui::Frame::group(ui.style()).fill(pal().card).corner_radius(10).inner_margin(10);
    frame.show(ui, |ui| {
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(title).family(crate::fonts::title()).strong().color(pal().accent));
            content(ui);
        });
    });
}

/// Draws `content` at the top of a `view` of this size, in the middle from side to side, or from
/// the left where it does not fit. Its width is only known once drawn, so a change shows a frame
/// later.
pub fn centered(ui: &mut Ui, view: egui::Vec2, content: impl FnOnce(&mut Ui)) {
    let id = ui.scope_id().with("centered");
    let last: egui::Vec2 = ui.data(|d| d.get_temp(id)).unwrap_or(view);
    let corner = ui.cursor().min;
    let origin = corner + egui::vec2(((view.x - last.x) * 0.5).max(0.0), 0.0);
    let room = Rect::from_min_size(origin, view.max(last));
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt("centered").max_rect(room));
    content(&mut child);
    let used = child.min_rect();
    ui.allocate_rect(Rect::from_min_max(corner, used.max), Sense::hover());
    if used.size() != last {
        ui.data_mut(|d| d.insert_temp(id, used.size()));
        ui.ctx().request_repaint();
    }
}

/// Splits one row of a grid into boxes. Each gets its content width plus an equal share of what
/// is left, so rows of the same width line up at both edges.
pub fn row(origin: Pos2, width: f32, height: f32, gap: f32, contents: &[f32]) -> Vec<Rect> {
    let n = contents.len() as f32;
    let spare = (width - row_min(gap, contents)).max(0.0) / n;
    let mut x = origin.x;
    contents
        .iter()
        .map(|c| {
            let rect = Rect::from_min_size(Pos2::new(x, origin.y), egui::vec2(c + CARD_PAD + spare, height));
            x = rect.right() + gap;
            rect
        })
        .collect()
}

/// The narrowest width at which a row's contents fit.
pub fn row_min(gap: f32, contents: &[f32]) -> f32 {
    contents.iter().map(|c| c + CARD_PAD).sum::<f32>() + gap * (contents.len() as f32 - 1.0)
}

/// A titled, rounded box filling `rect` exactly, with `width` of content centred in it.
pub fn card(ui: &mut Ui, rect: Rect, title: &str, width: f32, content: impl FnOnce(&mut Ui)) {
    let p = pal();
    ui.painter().rect(rect, 10.0, p.card, Stroke::new(1.0, p.border), StrokeKind::Inside);
    ui.painter().text(rect.min + egui::vec2(12.0, 8.0), Align2::LEFT_TOP, title, FontId::new(13.0, crate::fonts::title()), p.accent);
    let width = width.min(rect.width() - 12.0);
    let inner = Rect::from_min_max(
        Pos2::new(rect.center().x - width * 0.5, rect.top() + 30.0),
        Pos2::new(rect.center().x + width * 0.5, rect.bottom() - 6.0),
    );
    content(&mut ui.new_child(egui::UiBuilder::new().id_salt(title).max_rect(inner)));
}

/// Levels of the random waveforms, four to a cycle.
const RANDOM: [f32; 16] =
    [0.3, 0.9, -0.6, 0.1, -0.9, 0.7, -0.2, 0.5, -0.4, 0.8, 0.0, -0.7, 0.6, -0.1, -0.8, 0.4];

/// The level of a waveform, `t` cycles in. `shape` follows `params::LFO_SHAPES`.
fn wave(shape: u8, t: f32) -> f32 {
    let phase = t.rem_euclid(1.0);
    let step = (t * 4.0).floor() as i64;
    let random = |n: i64| RANDOM[n.rem_euclid(RANDOM.len() as i64) as usize];
    match shape {
        0 => (phase * std::f32::consts::TAU).sin(),
        1 => 1.0 - 4.0 * ((phase + 0.25).fract() - 0.5).abs(),
        2 => if phase < 0.5 { 1.0 } else { -1.0 },
        3 => 2.0 * phase - 1.0,
        4 => 1.0 - 2.0 * phase,
        5 => random(step),
        // Glides from one random level to the next.
        _ => random(step - 1) + (random(step) - random(step - 1)) * (t * 4.0).rem_euclid(1.0),
    }
}

/// What the LFO settings look like.
#[derive(Clone, Copy)]
pub struct Lfo {
    pub shape: u8,
    pub rate: u8,
    pub delay: u8,
    pub slew: u8,
    /// 0 is Poly, 1 Mono, and above that a spread of this many degrees plus one.
    pub phase: u8,
}

/// The preview's points, left to right. It is a sketch, not to the synth's time scale.
fn lfo_points(lfo: Lfo) -> Vec<f32> {
    const N: usize = 360;
    let cycles = 2f32.powf(lfo.rate as f32 / 255.0 * 3.0);
    let shift = lfo.phase.saturating_sub(1) as f32 / 360.0;
    let delay = lfo.delay as f32 / 255.0 * 0.6;
    let raw: Vec<f32> = (0..=N)
        .map(|i| {
            let x = i as f32 / N as f32;
            if lfo.delay > 0 && x < delay {
                return 0.0;
            }
            // Fades in over a short stretch after the delay.
            let fade = if lfo.delay == 0 { 1.0 } else { ((x - delay) / 0.08).min(1.0) };
            wave(lfo.shape, (x - delay) * cycles - shift) * fade
        })
        .collect();
    if lfo.slew == 0 {
        return raw;
    }
    // Slew: each point only moves part of the way to where the wave is.
    let follow = 1.0 / (1.0 + lfo.slew as f32 / 255.0 * N as f32 * 0.09);
    let mut level = raw[0];
    raw.iter()
        .map(|&v| {
            level += (v - level) * follow;
            level
        })
        .collect()
}

/// Waveform preview, filling the width.
pub fn lfo_graph(ui: &mut Ui, lfo: Lfo, name: &str) {
    let (rect, preview) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 58.0), Sense::hover());
    preview.help("A sketch of the LFO: shape, rate, delay, slew and phase. Not to the synth's time scale.");
    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, pal().track);
    let inner = rect.shrink2(egui::vec2(5.0, 7.0));
    painter.hline(inner.x_range(), inner.center().y, Stroke::new(1.0, pal().dim));
    let points = lfo_points(lfo);
    let last = (points.len() - 1) as f32;
    let line: Vec<Pos2> = points
        .iter()
        .enumerate()
        .map(|(i, v)| Pos2::new(inner.left() + i as f32 / last * inner.width(), inner.center().y - v * inner.height() * 0.5))
        .collect();
    painter.line(line, Stroke::new(1.8, pal().wave));
    painter.text(rect.right_bottom() - egui::vec2(4.0, 1.0), Align2::RIGHT_BOTTOM, name, FontId::proportional(11.0), pal().weak);
}

/// A small picture of one waveform.
fn wave_icon(painter: &egui::Painter, rect: Rect, shape: u8, ink: Color32) {
    // Two cycles would not fit, so the random ones show their first few steps.
    let cycles = if shape >= 5 { 1.5 } else { 1.0 };
    let points: Vec<Pos2> = (0..=48)
        .map(|i| {
            let x = i as f32 / 48.0;
            let v = wave(shape, x.min(0.999) * cycles);
            Pos2::new(rect.left() + x * rect.width(), rect.center().y - v * rect.height() * 0.5)
        })
        .collect();
    painter.line(points, Stroke::new(1.3, ink));
}

/// A vertical slider that stops at each waveform, with their pictures beside it.
pub fn shape_slider(ui: &mut Ui, ed: &mut Ed, offset: usize, names: &[&str]) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(36.0, FADER_SIZE.y), Sense::hover());
    let response = ui.interact(rect, egui::Id::unique(("shape", offset)), Sense::click_and_drag());
    let top = rect.top() + 8.0;
    let spacing = (rect.height() - 30.0) / (names.len() - 1) as f32;
    let stop = |i: usize| top + i as f32 * spacing;
    if let Some(at) = response.interact_pointer_pos().filter(|_| !modulate::holding_right(ui)) {
        let nearest = ((at.y - top) / spacing).round().clamp(0.0, (names.len() - 1) as f32);
        ed.set(offset, nearest as u8);
    }
    let routes = modulate::menu(ed, &response, offset);
    let value = (ed.get(offset) as usize).min(names.len() - 1);
    let p = pal();
    let painter = ui.painter();
    let x = rect.left() + 6.0;
    painter.rect_filled(Rect::from_min_max(Pos2::new(x - 2.0, stop(0)), Pos2::new(x + 2.0, stop(names.len() - 1))), 2.0, p.track);
    for i in 0..names.len() {
        painter.circle_filled(Pos2::new(x, stop(i)), 2.0, p.dim);
        let icon = Rect::from_center_size(Pos2::new(rect.left() + 25.0, stop(i)), egui::vec2(18.0, 9.0));
        wave_icon(painter, icon, i as u8, if i == value { p.text } else { p.weak.gamma_multiply(0.6) });
    }
    let knob = Rect::from_center_size(Pos2::new(x, stop(value)), egui::vec2(12.0, 9.0));
    painter.rect_filled(knob, 2.0, if response.hovered() { p.knob_hot } else { p.knob });
    painter.text(Pos2::new(rect.center().x, rect.bottom()), Align2::CENTER_BOTTOM, "Shape", FontId::proportional(11.5), p.weak);
    modulate::border(painter, rect.expand2(egui::vec2(1.0, 3.0)), &routes);
    response.about(offset).on_hover_text(names[value]);
}

/// Lit button showing a waveform, for an oscillator's on/off byte.
pub fn wave_toggle(ui: &mut Ui, ed: &mut Ed, offset: usize, shape: u8, name: &str) {
    let on = ed.get(offset) != 0;
    let response = ui.add(button(on, "").min_size(egui::vec2(BUTTON_WIDTH, 22.0)));
    let ink = if on { ui.visuals().selection.stroke.color } else { pal().text };
    let icon = Rect::from_center_size(response.rect.center(), egui::vec2(22.0, 10.0));
    match shape {
        // A sawtooth and a pulse, two cycles of each.
        3 | 2 => {
            let path: &[(f32, f32)] = if shape == 3 {
                &[(0.0, 1.0), (0.5, 0.0), (0.5, 1.0), (1.0, 0.0), (1.0, 1.0)]
            } else {
                &[(0.0, 1.0), (0.0, 0.0), (0.25, 0.0), (0.25, 1.0), (0.5, 1.0), (0.5, 0.0), (0.75, 0.0), (0.75, 1.0), (1.0, 1.0)]
            };
            let points = path.iter().map(|&(x, y)| icon.min + egui::vec2(x * icon.width(), y * icon.height())).collect();
            ui.painter().add(egui::Shape::line(points, Stroke::new(1.6, ink)));
        }
        _ => wave_icon(ui.painter(), icon, shape, ink),
    }
    if response.on_hover_text(name).about(offset).clicked() {
        ed.set(offset, !on as u8);
    }
}

/// A column of lamps, one per choice, the last one at the top.
pub fn dots(ui: &mut Ui, ed: &mut Ed, offset: usize, names: &[&str]) {
    let value = ed.get(offset) as usize;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for (i, name) in names.iter().enumerate().rev() {
            let (rect, response) = ui.allocate_exact_size(egui::vec2(34.0, 19.0), Sense::click());
            let p = pal();
            let painter = ui.painter();
            if response.hovered() {
                painter.rect_filled(rect, 4.0, p.hover);
            }
            let lit = i == value;
            painter.circle_filled(rect.left_center() + egui::vec2(8.0, 0.0), 4.5, if lit { p.accent } else { p.dim });
            let ink = if lit { p.text } else { p.weak };
            painter.text(rect.left_center() + egui::vec2(17.0, 0.0), Align2::LEFT_CENTER, *name, FontId::proportional(12.0), ink);
            if response.about(offset).clicked() {
                ed.set(offset, i as u8);
            }
        }
    });
}
/// Maps progress through a segment according to its curve byte; 128 is linear.
fn curve(t: f32, byte: u8) -> f32 {
    t.clamp(0.0, 1.0).powf(8f32.powf((byte as f32 - 128.0) / 128.0))
}

/// Draggable ADSR graph. `adsr` is the offset of Attack; `curves` the offset of the attack curve.
/// Square handles set times and level; round handles bend the segments.
pub fn envelope(ui: &mut Ui, ed: &mut Ed, adsr: usize, curves: usize, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(300.0, 106.0), Sense::hover());
    let area = rect.shrink(8.0);
    // Clipped, because sharp corners in the outline can otherwise spike far outside.
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.rect_filled(rect, 4.0, pal().track);

    // Attack, decay and release each get up to 30% of the width; sustain takes a fixed 10%.
    let span = area.width() * 0.3;
    let level = |v: f32| area.bottom() - v * area.height();
    let byte = |ed: &Ed, o: usize| ed.get(o) as f32 / 255.0;
    let (a, d, s, r) = (byte(ed, adsr), byte(ed, adsr + 1), byte(ed, adsr + 2), byte(ed, adsr + 3));
    let (ca, cd, cs, cr) = (ed.get(curves), ed.get(curves + 1), ed.get(curves + 2), ed.get(curves + 3));

    let x0 = area.left();
    let x1 = x0 + 2.0 + a * span;
    let x2 = x1 + 2.0 + d * span;
    let x3 = x2 + area.width() * 0.1;
    let x4 = x3 + 2.0 + r * span;
    let end = (s + (cs as f32 - 128.0) / 255.0).clamp(0.0, 1.0);
    let segments = [
        (x0, x1, 0.0, 1.0, ca),
        (x1, x2, 1.0, s, cd),
        (x2, x3, s, end, 128),
        (x3, x4, end, 0.0, cr),
    ];
    let mut line = Vec::new();
    for (from_x, to_x, from, to, c) in segments {
        for i in 0..=30 {
            let t = i as f32 / 30.0;
            line.push(Pos2::new(from_x + (to_x - from_x) * t, level(from + (to - from) * curve(t, c))));
        }
    }
    // One mesh for the fill, so there are no seams between the slices.
    let mut fill = egui::Mesh::default();
    for (i, p) in line.iter().enumerate() {
        fill.colored_vertex(*p, color.gamma_multiply(0.3));
        fill.colored_vertex(Pos2::new(p.x, area.bottom()), color.gamma_multiply(0.3));
        if i > 0 {
            let n = i as u32 * 2;
            fill.add_triangle(n - 2, n - 1, n);
            fill.add_triangle(n - 1, n + 1, n);
        }
    }
    painter.add(fill);
    line.dedup_by(|a, b| a.distance(*b) < 0.75);
    painter.line(line, Stroke::new(1.8, color));

    let mid = |from: f32, to: f32, c: u8| from + (to - from) * curve(0.5, c);
    // (handle id, position, offset, horizontal drag, value change per full travel, round)
    let handles = [
        (0, Pos2::new(x1, level(1.0)), adsr, true, 255.0 / span, false),
        (1, Pos2::new(x2, level(s)), adsr + 1, true, 255.0 / span, false),
        (2, Pos2::new((x2 + x3) * 0.5, level((s + end) * 0.5)), adsr + 2, false, 255.0 / area.height(), false),
        (3, Pos2::new(x4, level(0.0)), adsr + 3, true, 255.0 / span, false),
        (4, Pos2::new((x0 + x1) * 0.5, level(mid(0.0, 1.0, ca))), curves, false, -2.5, true),
        (5, Pos2::new((x1 + x2) * 0.5, level(mid(1.0, s, cd))), curves + 1, false, 2.5, true),
        (6, Pos2::new(x3, level(end)), curves + 2, false, 2.0, true),
        (7, Pos2::new((x3 + x4) * 0.5, level(mid(end, 0.0, cr))), curves + 3, false, 2.5, true),
    ];
    for (n, pos, offset, horizontal, scale, round) in handles {
        let id = ui.scope_id().with(("env", adsr, n));
        let response = ui
            .interact(Rect::from_center_size(pos, egui::vec2(14.0, 14.0)), id, Sense::click_and_drag())
            .about(offset);
        if response.drag_started() {
            ui.data_mut(|data| data.insert_temp(id, ed.get(offset) as f32));
        }
        if response.dragged_by(egui::PointerButton::Primary) {
            let delta = response.drag_delta();
            let step = if horizontal { delta.x } else { -delta.y } * scale;
            let exact = (ui.data(|data| data.get_temp::<f32>(id)).unwrap_or(0.0) + step).clamp(0.0, 255.0);
            ui.data_mut(|data| data.insert_temp(id, exact));
            ed.set(offset, exact.round() as u8);
        }
        let hot = response.hovered() || response.dragged();
        let fill = if hot { pal().knob_hot } else { pal().knob };
        if round {
            ui.painter().circle_filled(pos, 4.0, fill);
        } else {
            ui.painter().rect_filled(Rect::from_center_size(pos, egui::vec2(8.0, 8.0)), 1.0, fill);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: Lfo = Lfo { shape: 0, rate: 85, delay: 0, slew: 0, phase: 0 };

    /// How often the line goes up through the middle.
    fn cycles(points: &[f32]) -> usize {
        points.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count()
    }

    #[test]
    fn the_preview_follows_rate_delay_slew_and_phase() {
        let plain = lfo_points(PLAIN);
        assert!(cycles(&lfo_points(Lfo { rate: 255, ..PLAIN })) > cycles(&plain) * 2);
        let delayed = lfo_points(Lfo { delay: 255, ..PLAIN });
        assert!(delayed[..200].iter().all(|v| *v == 0.0) && delayed[250..].iter().any(|v| v.abs() > 0.5));
        let square = Lfo { shape: 2, ..PLAIN };
        let jump = |p: Vec<f32>| p.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(jump(lfo_points(Lfo { slew: 200, ..square })) < jump(lfo_points(square)) * 0.2);
        // Mono does not move the wave; a 180 degree spread turns it upside down.
        assert_eq!(lfo_points(Lfo { phase: 1, ..PLAIN }), plain);
        let turned = lfo_points(Lfo { phase: 181, ..PLAIN });
        assert!(plain.iter().zip(&turned).all(|(a, b)| (a + b).abs() < 1e-3));
    }
}
#[cfg(test)]
mod note_tests {
    use super::{note_raw, note_step};
    use crate::fx::NOTES;

    #[test]
    fn every_note_length_can_be_stored() {
        for step in 0..NOTES.len() {
            assert_eq!(note_step(note_raw(step)), step);
        }
        assert_eq!((NOTES[note_step(0)], NOTES[note_step(128)], NOTES[note_step(255)]), ("4 bars", "1/8", "1/64"));
    }
}
