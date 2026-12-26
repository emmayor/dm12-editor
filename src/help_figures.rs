//! The drawings of the Help page, painted in the theme's colors.

use crate::fonts;
use crate::fx_rack::{self, Routing};
use crate::piano;
use crate::theme::pal;
use eframe::egui::{self, Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};
use std::f32::consts::TAU;

/// Each figure's name in the topic files, and its height.
const FIGURES: &[(&str, f32)] = &[
    ("window", 230.0),
    ("dataflow", 190.0),
    ("savepath", 180.0),
    ("faders", 140.0),
    ("matrix", 90.0),
    ("routing", 130.0),
    ("controllers", 110.0),
    ("path", 248.0),
    ("waves", 200.0),
    ("pwm", 110.0),
    ("sync-low", 170.0),
    ("sync-high", 170.0),
    ("sync-half", 170.0),
    ("tonemod", 110.0),
    ("filter", 210.0),
    ("hpfwaves", 300.0),
    ("boost", 140.0),
    ("panspread", 190.0),
    ("envelope", 180.0),
    ("curves", 130.0),
    ("lfoshapes", 170.0),
    ("lfodelay", 120.0),
    ("phasespread", 190.0),
    ("unison", 170.0),
    ("porta", 150.0),
    ("routings", 440.0),
    ("fxmodes", 204.0),
    ("arpmodes", 300.0),
    ("swing", 100.0),
    ("sequencer", 160.0),
    ("chord", 150.0),
    ("tails", 130.0),
    ("panel", 250.0),
    ("rear", 150.0),
    ("midiflow", 170.0),
    ("display", 250.0),
    ("timing", 190.0),
    ("split", 100.0),
];

#[cfg(test)]
pub const NAMES: Names = Names;
#[cfg(test)]
pub struct Names;
#[cfg(test)]
impl Names {
    pub fn contains(&self, name: &&str) -> bool {
        FIGURES.iter().any(|f| f.0 == *name)
    }
}

pub fn draw(ui: &mut Ui, name: &str, width: f32) {
    let Some(&(_, height)) = FIGURES.iter().find(|f| f.0 == name) else { return };
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 8.0, pal().card);
    painter.rect_stroke(rect, 8.0, Stroke::new(1.0, pal().border), StrokeKind::Inside);
    let c = Canvas { p: &painter, r: rect.shrink(12.0) };
    match name {
        "window" => window(&c),
        "dataflow" => dataflow(&c),
        "savepath" => savepath(&c),
        "faders" => faders(&c),
        "matrix" => matrix(&c),
        "routing" => one_routing(&c, c.r, 1),
        "controllers" => controllers(&c),
        "path" => path(&c),
        "waves" => waves(&c),
        "pwm" => pwm(&c),
        "sync-low" => sync(&c, 0.75, false),
        "sync-high" => sync(&c, 1.6, true),
        "sync-half" => sync(&c, 0.4, false),
        "tonemod" => tone_mod(&c),
        "panel" => panel(&c),
        "rear" => rear(&c),
        "midiflow" => midi_flow(&c),
        "display" => display(&c),
        "timing" => timing(&c),
        "split" => split(&c),
        "filter" => filter(&c),
        "hpfwaves" => hpf_waves(&c),
        "boost" => boost(&c),
        "panspread" => pan_spread(&c),
        "envelope" => envelope(&c),
        "curves" => curves(&c),
        "lfoshapes" => lfo_shapes(&c),
        "lfodelay" => lfo_delay(&c),
        "phasespread" => phase_spread(&c),
        "unison" => unison(&c),
        "porta" => porta(&c),
        "routings" => routings(&c),
        "fxmodes" => fx_modes(&c),
        "arpmodes" => arp_modes(&c),
        "swing" => swing(&c),
        "sequencer" => sequencer(&c),
        "chord" => chord(&c),
        "tails" => tails(&c),
        _ => {}
    }
}

/// The painter and the room inside the figure's frame.
struct Canvas<'a> {
    p: &'a Painter,
    r: Rect,
}

impl Canvas<'_> {
    /// A point by its distance from the top left corner.
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.r.min + egui::vec2(x, y)
    }

    fn label(&self, pos: Pos2, align: Align2, text: &str, color: Color32) {
        self.p.text(pos, align, text, FontId::proportional(11.5), color);
    }

    fn title(&self, pos: Pos2, align: Align2, text: &str) {
        self.p.text(pos, align, text, FontId::new(12.5, fonts::title()), pal().accent);
    }

    fn block(&self, rect: Rect, text: &str, filled: bool) {
        let p = pal();
        let (fill, ink) = if filled { (p.accent, p.on_accent) } else { (p.track, p.text) };
        self.p.rect_filled(rect, 5.0, fill);
        self.p.rect_stroke(rect, 5.0, Stroke::new(1.0, p.weak), StrokeKind::Inside);
        self.p.text(rect.center(), Align2::CENTER_CENTER, text, FontId::proportional(12.0), ink);
    }

    fn line(&self, points: Vec<Pos2>, color: Color32, width: f32) {
        self.p.add(Shape::line(points, Stroke::new(width, color)));
    }

    fn head(&self, from: Pos2, to: Pos2, color: Color32) {
        let along = (to - from).normalized();
        let side = egui::vec2(-along.y, along.x);
        let back = to - along * 7.0;
        self.p.add(Shape::convex_polygon(vec![to, back + side * 3.5, back - side * 3.5], color, Stroke::NONE));
    }

    fn arrow(&self, from: Pos2, to: Pos2, color: Color32) {
        self.p.line_segment([from, to], Stroke::new(1.3, color));
        self.head(from, to, color);
    }

    fn dashed(&self, from: Pos2, to: Pos2, color: Color32) {
        self.p.extend(Shape::dashed_line(&[from, to], Stroke::new(1.0, color), 4.0, 3.0));
        self.head(from, to, color);
    }

    /// A curve of `f` over 0..1, its values from -1 to 1 filling `area`.
    fn plot(&self, area: Rect, color: Color32, f: impl Fn(f32) -> f32) {
        let steps = (area.width() as usize).max(2);
        let points = (0..=steps)
            .map(|i| {
                let x = i as f32 / steps as f32;
                Pos2::new(area.left() + x * area.width(), area.center().y - f(x) * area.height() * 0.5)
            })
            .collect();
        self.line(points, color, 1.6);
    }

    fn axis(&self, area: Rect) {
        self.p.line_segment([area.left_center(), area.right_center()], Stroke::new(1.0, pal().dim));
    }

    /// Splits the figure into rows, each with a name on the left; returns the rest of each.
    fn rows(&self, names: &[&str], label: f32) -> Vec<Rect> {
        let h = self.r.height() / names.len() as f32;
        names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let row = Rect::from_min_size(self.at(0.0, i as f32 * h), egui::vec2(self.r.width(), h));
                self.label(row.left_center(), Align2::LEFT_CENTER, name, pal().text);
                Rect::from_min_max(Pos2::new(row.left() + label, row.top() + 7.0), Pos2::new(row.right(), row.bottom() - 7.0))
            })
            .collect()
    }
}

fn size(w: f32, h: f32) -> Vec2 {
    egui::vec2(w, h)
}

fn window(c: &Canvas) {
    let p = pal();
    let w = c.r.width();
    let side = 150.0;
    let body = w - side - 10.0;
    for (y, h, text, note) in [
        (0.0, 26.0, "Tabs        connection status and voice lights", "choose a page"),
        (30.0, 26.0, "Current preset: arrows, name, category, Save", "on every page"),
        (60.0, 90.0, "The page itself", "changes with the tab"),
        (154.0, 30.0, "Keyboard with pitch and mod wheels", "play from anywhere"),
        (188.0, 18.0, "Status        help for what you point at", "read this!"),
    ] {
        let rect = Rect::from_min_size(c.at(0.0, y), size(body, h));
        c.block(rect, text, false);
        c.label(Pos2::new(rect.right() + 10.0, rect.center().y), Align2::LEFT_CENTER, note, p.weak);
    }
}

fn dataflow(c: &Canvas) {
    let p = pal();
    let w = c.r.width();
    let app = Rect::from_min_size(c.at(0.0, 0.0), size(150.0, c.r.height()));
    let synth = Rect::from_min_size(c.at(w - 150.0, 0.0), size(150.0, c.r.height()));
    c.block(app, "", false);
    c.block(synth, "", false);
    c.title(app.center_top() + egui::vec2(0.0, 6.0), Align2::CENTER_TOP, "THIS APP");
    c.title(synth.center_top() + egui::vec2(0.0, 6.0), Align2::CENTER_TOP, "DEEPMIND");
    for (i, (text, to_synth)) in [
        ("one parameter (NRPN)", true),
        ("whole sound (edit buffer)", true),
        ("write a slot (program dump)", true),
        ("knobs you turn (NRPN)", false),
        ("presets and settings (SysEx)", false),
    ]
    .into_iter()
    .enumerate()
    {
        let y = app.top() + 40.0 + i as f32 * 27.0;
        let (mut a, mut b) = (Pos2::new(app.right() + 6.0, y), Pos2::new(synth.left() - 6.0, y));
        if !to_synth {
            std::mem::swap(&mut a, &mut b);
        }
        let color = if to_synth { p.accent } else { p.weak };
        c.arrow(a, b, color);
        c.label(Pos2::new((a.x + b.x) * 0.5, y - 2.0), Align2::CENTER_BOTTOM, text, p.text);
    }
    c.label(app.center(), Align2::CENTER_CENTER, "preset copy", p.weak);
    c.label(synth.center(), Align2::CENTER_CENTER, "1024 stored", p.weak);
}

fn savepath(c: &Canvas) {
    let p = pal();
    let w = c.r.width();
    let box_w = 160.0;
    let stored = Rect::from_min_size(c.at(0.0, 55.0), size(box_w, 44.0));
    let edit = Rect::from_min_size(c.at(w - box_w, 55.0), size(box_w, 44.0));
    let kept = Rect::from_min_size(c.at(0.0, 122.0), size(box_w, 34.0));
    c.block(stored, "Stored preset", false);
    c.block(edit, "Edit buffer (heard)", true);
    c.block(kept, "\"Replaced presets\"", false);
    let (l, r) = (stored.right() + 6.0, edit.left() - 6.0);
    let mid = (l + r) * 0.5;
    c.arrow(Pos2::new(l, 62.0 + c.r.top()), Pos2::new(r, 62.0 + c.r.top()), p.accent);
    c.label(Pos2::new(mid, c.r.top() + 60.0), Align2::CENTER_BOTTOM, "click a preset, Revert", p.text);
    c.arrow(Pos2::new(r, c.r.top() + 92.0), Pos2::new(l, c.r.top() + 92.0), p.accent);
    c.label(Pos2::new(mid, c.r.top() + 90.0), Align2::CENTER_BOTTOM, "Save, Save To", p.text);
    c.arrow(stored.center_bottom(), kept.center_top(), p.weak);
    c.label(Pos2::new(kept.right() + 8.0, kept.center().y), Align2::LEFT_CENTER, "the old version is kept here first", p.weak);
    c.label(Pos2::new(edit.center().x, c.r.top() + 30.0), Align2::CENTER_CENTER, "your changes land here", p.weak);
    c.arrow(Pos2::new(edit.center().x, c.r.top() + 38.0), edit.center_top(), p.weak);
}

fn faders(c: &Canvas) {
    let p = pal();
    for (x, plate, name) in [(60.0, true, "on the synth"), (220.0, false, "menu only")] {
        let slot = Rect::from_min_size(c.at(x, 4.0), size(6.0, 92.0));
        if plate {
            c.p.rect_filled(slot.expand2(egui::vec2(19.0, 6.0)), 6.0, p.plate);
        }
        c.p.rect_filled(slot, 3.0, if plate { p.plate_track } else { p.track });
        let y = slot.bottom() - slot.height() * 0.6;
        c.p.rect_filled(Rect::from_min_max(Pos2::new(slot.left(), y), slot.max), 3.0, p.accent.gamma_multiply(0.55));
        c.p.rect_filled(Rect::from_center_size(Pos2::new(slot.center().x, y), size(24.0, 9.0)), 3.0, p.knob);
        c.label(c.at(x + 3.0, 108.0), Align2::CENTER_CENTER, name, p.text);
    }
    c.label(c.at(330.0, 30.0), Align2::LEFT_CENTER, "drag: change", p.weak);
    c.label(c.at(330.0, 50.0), Align2::LEFT_CENTER, "Shift + drag: fine", p.weak);
    c.label(c.at(330.0, 70.0), Align2::LEFT_CENTER, "right-click: modulate", p.weak);
}

fn matrix(c: &Canvas) {
    let p = pal();
    let y = c.r.center().y;
    let w = c.r.width();
    let source = Rect::from_center_size(Pos2::new(c.r.left() + 70.0, y), size(120.0, 34.0));
    let target = Rect::from_center_size(Pos2::new(c.r.right() - 70.0, y), size(120.0, 34.0));
    let knob = Pos2::new(c.r.left() + w * 0.5, y);
    c.block(source, "Source: LFO 1", false);
    c.block(target, "Dest: VCF Freq", false);
    c.arrow(source.right_center(), target.left_center(), p.accent);
    c.p.circle(knob, 15.0, p.card, Stroke::new(2.0, p.accent));
    c.p.line_segment([knob, knob + egui::vec2(8.0, -10.0)], Stroke::new(2.0, p.accent));
    c.label(knob + egui::vec2(0.0, 20.0), Align2::CENTER_TOP, "depth +/-", p.weak);
    c.label(knob - egui::vec2(0.0, 20.0), Align2::CENTER_BOTTOM, "bus 1 of 8", p.weak);
}

/// The four slots wired as `n` (0 to 9) says, inside `area`.
fn one_routing(c: &Canvas, area: Rect, n: u8) {
    let p = pal();
    let (stages, back): (Vec<Vec<&[usize]>>, &[usize]) = match fx_rack::routing(n) {
        Routing::Forward(stages) => (stages.iter().map(|s| s.to_vec()).collect(), &[]),
        Routing::Feedback { main, back } => (vec![vec![main]], back),
    };
    let step = 36.0;
    let widths: Vec<f32> = stages.iter().map(|s| s.iter().map(|l| l.len()).max().unwrap_or(1) as f32 * step).collect();
    let total: f32 = widths.iter().sum::<f32>() + 6.0 * stages.len() as f32;
    let wire = p.weak;
    let stroke = Stroke::new(1.2, wire);
    let mid = area.center().y + if back.is_empty() { 0.0 } else { 14.0 };
    let block = |center: Pos2, number: usize| {
        c.block(Rect::from_center_size(center, size(24.0, 17.0)), &number.to_string(), true);
    };
    let start = area.center().x - total * 0.5;
    let mut x = start;
    c.p.line_segment([Pos2::new(start - 12.0, mid), Pos2::new(start, mid)], stroke);
    for (stage, width) in stages.iter().zip(&widths) {
        for (l, lane) in stage.iter().enumerate() {
            let y = mid + (l as f32 - (stage.len() - 1) as f32 * 0.5) * 20.0;
            c.line(vec![Pos2::new(x, mid), Pos2::new(x + 5.0, y), Pos2::new(x + width, y), Pos2::new(x + width + 6.0, mid)], wire, 1.2);
            for (i, number) in lane.iter().enumerate() {
                block(Pos2::new(x + 21.0 + i as f32 * step, y), *number);
            }
        }
        x += width + 6.0;
    }
    c.arrow(Pos2::new(x, mid), Pos2::new(x + 16.0, mid), wire);
    if !back.is_empty() {
        let y = mid - 30.0;
        c.line(vec![Pos2::new(x + 2.0, mid), Pos2::new(x + 2.0, y), Pos2::new(start - 4.0, y), Pos2::new(start - 4.0, mid)], wire, 1.2);
        for (i, number) in back.iter().enumerate() {
            block(Pos2::new(area.center().x + (i as f32 - (back.len() - 1) as f32 * 0.5) * 30.0, y), *number);
        }
    }
}

fn routings(c: &Canvas) {
    let cell = size(c.r.width() * 0.5, c.r.height() / 5.0);
    for n in 0..10 {
        let corner = c.at((n % 2) as f32 * cell.x, (n / 2) as f32 * cell.y);
        let area = Rect::from_min_size(corner, cell);
        c.title(corner + egui::vec2(2.0, 2.0), Align2::LEFT_TOP, &(n + 1).to_string());
        one_routing(c, area, n as u8);
    }
}

fn controllers(c: &Canvas) {
    let p = pal();
    let w = c.r.width();
    let keys = Rect::from_min_size(c.at(0.0, 4.0), size(130.0, 30.0));
    let pads = Rect::from_min_size(c.at(0.0, 52.0), size(130.0, 30.0));
    let app = Rect::from_min_size(c.at(w * 0.5 - 65.0, 24.0), size(130.0, 38.0));
    let synth = Rect::from_min_size(c.at(w - 130.0, 24.0), size(130.0, 38.0));
    c.block(keys, "MIDI keyboard", false);
    c.block(pads, "Pads or knobs", false);
    c.block(app, "This app", true);
    c.block(synth, "DeepMind", false);
    c.arrow(keys.right_center(), app.left_center() - egui::vec2(0.0, 6.0), p.weak);
    c.arrow(pads.right_center(), app.left_center() + egui::vec2(0.0, 6.0), p.weak);
    c.arrow(app.right_center(), synth.left_center(), p.accent);
    c.label(Pos2::new((app.right() + synth.left()) * 0.5, app.center().y - 4.0), Align2::CENTER_BOTTOM, "synth's channel", p.text);
}

fn path(c: &Canvas) {
    let p = pal();
    let w = c.r.width();
    let bw = (w - 5.0 * 18.0) / 6.0;
    let at = |column: usize, y: f32| Rect::from_min_size(c.at(column as f32 * (bw + 18.0), y), size(bw, 30.0));
    let sources = [at(0, 10.0), at(0, 48.0), at(0, 86.0)];
    let (mix, vcf, vca) = (at(1, 48.0), at(2, 48.0), at(3, 48.0));
    let (hpf, fx) = (at(4, 48.0), at(5, 48.0));
    for (rect, name) in sources.iter().zip(["OSC 1", "OSC 2", "Noise"]) {
        c.block(*rect, name, true);
        c.arrow(rect.right_center(), mix.left_center(), p.text);
    }
    for (rect, name) in [(mix, "Mix"), (vcf, "VCF"), (vca, "VCA"), (hpf, "HPF"), (fx, "FX 1-4")] {
        c.block(rect, name, false);
    }
    for (a, b) in [(mix, vcf), (vcf, vca), (vca, hpf), (hpf, fx)] {
        c.arrow(a.right_center(), b.left_center(), p.text);
    }
    c.label(at(3, 4.0).center(), Align2::CENTER_CENTER, "12 voices", p.weak);
    c.label(at(5, 4.0).center(), Align2::CENTER_CENTER, "shared", p.weak);
    let edge = vca.right() + 9.0;
    c.p.extend(Shape::dashed_line(&[Pos2::new(edge, c.r.top()), Pos2::new(edge, c.r.top() + 120.0)], Stroke::new(1.0, p.dim), 4.0, 4.0));
    for (column, name, target) in [(2, "VCF env", vcf), (3, "VCA env", vca)] {
        let env = at(column, 130.0);
        c.block(env, name, false);
        c.dashed(env.center_top(), target.center_bottom(), p.weak);
    }
    let matrix = Rect::from_min_size(c.at(2.0 * (bw + 18.0), 170.0), size(bw * 2.0 + 18.0, 30.0));
    c.block(matrix, "Modulation matrix", false);
    for (column, name, from_left) in [(1, "LFO 1, 2", true), (4, "MOD env", false)] {
        let source = at(column, 170.0);
        c.block(source, name, false);
        let (from, to) = if from_left { (source.right_center(), matrix.left_center()) } else { (source.left_center(), matrix.right_center()) };
        c.dashed(from, to, p.weak);
    }
    c.label(matrix.center_bottom() + egui::vec2(0.0, 6.0), Align2::CENTER_TOP, "to almost anything", p.weak);
}

/// A rising sawtooth, -1 to 1, at `t` cycles.
fn saw(t: f32) -> f32 {
    t.fract() * 2.0 - 1.0
}

fn pulse(t: f32, width: f32) -> f32 {
    if t.fract() < width {
        1.0
    } else {
        -1.0
    }
}

fn waves(c: &Canvas) {
    let p = pal();
    let rows = c.rows(&["Sawtooth", "Square"], 70.0);
    for (i, area) in rows.into_iter().enumerate() {
        let (wave, harmonics) = area.split_left_right_at_fraction(0.5);
        c.axis(wave);
        c.plot(wave, p.wave, |x| if i == 0 { saw(x * 3.0) } else { pulse(x * 3.0, 0.5) } * 0.85);
        let slot = (harmonics.width() - 20.0) / 10.0;
        for n in 1..=10 {
            let level = if i == 1 && n % 2 == 0 { 0.0 } else { 1.0 / n as f32 };
            let x = harmonics.left() + 20.0 + (n - 1) as f32 * slot;
            let bar = Rect::from_min_max(Pos2::new(x, harmonics.bottom() - 12.0 - level * (harmonics.height() - 14.0)), Pos2::new(x + slot * 0.55, harmonics.bottom() - 12.0));
            c.p.rect_filled(bar, 1.0, p.accent);
            c.label(Pos2::new(bar.center().x, harmonics.bottom()), Align2::CENTER_CENTER, &n.to_string(), p.weak);
        }
    }
}

fn pwm(c: &Canvas) {
    let w = c.r.width() / 3.0;
    for (i, (width, name)) in [(0.5, "50%"), (0.75, "75%"), (0.95, "95%")].into_iter().enumerate() {
        let area = Rect::from_min_size(c.at(i as f32 * w + 6.0, 4.0), size(w - 12.0, c.r.height() - 24.0));
        c.axis(area);
        c.plot(area, pal().wave, |x| pulse(x * 2.0, width) * 0.85);
        c.label(Pos2::new(area.center().x, c.r.bottom() - 6.0), Align2::CENTER_CENTER, name, pal().text);
    }
}

/// Hard sync with OSC 2 at `ratio` times the frequency of OSC 1, which is a saw or a square.
fn sync(c: &Canvas, ratio: f32, saw_master: bool) {
    let p = pal();
    let rows = c.rows(&["OSC 1 master", "OSC 2 sync off", "OSC 2 sync on"], 108.0);
    c.axis(rows[0]);
    c.plot(rows[0], p.weak, |x| if saw_master { saw(x * 3.0) } else { pulse(x * 3.0, 0.5) } * 0.85);
    c.axis(rows[1]);
    c.plot(rows[1], p.wave, |x| pulse(x * 3.0 * ratio, 0.5) * 0.85);
    c.axis(rows[2]);
    // Below half of OSC 1 it never gets to its negative half: nothing comes out.
    c.plot(rows[2], p.accent, |x| if ratio < 0.5 { 0.0 } else { pulse((x * 3.0).fract() * ratio, 0.5) * 0.85 });
    for i in 1..3 {
        let x = rows[0].left() + rows[0].width() * i as f32 / 3.0;
        c.p.extend(Shape::dashed_line(&[Pos2::new(x, c.r.top()), Pos2::new(x, c.r.bottom())], Stroke::new(1.0, p.dim), 3.0, 3.0));
    }
}

fn tone_mod(c: &Canvas) {
    let w = c.r.width() / 3.0;
    for (i, (amount, name)) in [(0.0, "50%"), (0.3, "75%"), (0.6, "100%")].into_iter().enumerate() {
        let area = Rect::from_min_size(c.at(i as f32 * w + 6.0, 4.0), size(w - 12.0, c.r.height() - 24.0));
        c.axis(area);
        c.plot(area, pal().wave, |x| {
            let t = (x * 2.0).fract();
            let half = if t < 0.5 { 0.85 } else { -0.85 };
            // The interruption sits in the middle of each half cycle.
            if ((t * 2.0).fract() - 0.5).abs() < amount * 0.5 {
                -half
            } else {
                half
            }
        });
        c.label(Pos2::new(area.center().x, c.r.bottom() - 6.0), Align2::CENTER_CENTER, name, pal().text);
    }
}

/// The gain in dB of a resonant low-pass at `ratio` times its cut-off.
fn low_pass(ratio: f32, q: f32, poles: u32) -> f32 {
    let two = |q: f32| -10.0 * ((1.0 - ratio * ratio).powi(2) + (ratio / q).powi(2)).log10();
    if poles == 4 {
        two(q) + two(0.707)
    } else {
        two(q)
    }
}

/// A frequency plot from 20 Hz to 20 kHz between `top` and `bottom` dB.
fn response(c: &Canvas, area: Rect, top: f32, bottom: f32, color: Color32, width: f32, db: impl Fn(f32) -> f32) {
    let points = (0..=area.width() as usize)
        .filter_map(|i| {
            let x = i as f32 / area.width();
            let level = db(20.0 * 1000f32.powf(x)).min(top);
            // Where it falls below the plot the line ends, rather than running along the floor.
            (level >= bottom).then(|| Pos2::new(area.left() + i as f32, area.top() + (top - level) / (top - bottom) * area.height()))
        })
        .collect();
    c.line(points, color, width);
}

fn frequency_grid(c: &Canvas, area: Rect, top: f32, bottom: f32) {
    let p = pal();
    for (hz, name) in [(20.0f32, "20 Hz"), (100.0, "100"), (1000.0, "1 kHz"), (10000.0, "10 kHz")] {
        let x = area.left() + (hz / 20.0).log10() / 3.0 * area.width();
        c.p.line_segment([Pos2::new(x, area.top()), Pos2::new(x, area.bottom())], Stroke::new(1.0, p.track));
        c.label(Pos2::new(x, area.bottom() + 8.0), Align2::CENTER_CENTER, name, p.weak);
    }
    let zero = area.top() + top / (top - bottom) * area.height();
    c.p.line_segment([Pos2::new(area.left(), zero), Pos2::new(area.right(), zero)], Stroke::new(1.0, p.dim));
    c.label(Pos2::new(area.left() - 4.0, zero), Align2::RIGHT_CENTER, "0 dB", p.weak);
}

fn filter(c: &Canvas) {
    let p = pal();
    let area = Rect::from_min_max(c.at(34.0, 0.0), c.r.max - egui::vec2(16.0, 18.0));
    frequency_grid(c, area, 24.0, -48.0);
    let at = |hz: f32| hz / 1000.0;
    response(c, area, 24.0, -48.0, p.weak, 1.4, |hz| low_pass(at(hz), 0.707, 2));
    response(c, area, 24.0, -48.0, p.text, 1.6, |hz| low_pass(at(hz), 0.707, 4));
    response(c, area, 24.0, -48.0, p.warn, 2.0, |hz| low_pass(at(hz), 6.0, 4));
    for (i, (name, color)) in [("2 pole", p.weak), ("4 pole", p.text), ("4 pole, resonant", p.warn)].into_iter().enumerate() {
        c.label(Pos2::new(area.right(), area.top() + 6.0 + i as f32 * 15.0), Align2::RIGHT_CENTER, name, color);
    }
}

/// Two cycles of `wave` through a one-pole high-pass set at `cut` times its frequency, at full height.
fn high_passed(cut: f32, wave: impl Fn(f32) -> f32) -> Vec<f32> {
    const CYCLE: usize = 240;
    let keep = (-TAU * cut / CYCLE as f32).exp();
    let (mut last, mut out) = (wave(0.0), 0.0);
    let mut samples = Vec::with_capacity(CYCLE * 2);
    // A few cycles go by first, for the filter to settle.
    for n in 0..CYCLE * 8 {
        let input = wave((n % CYCLE) as f32 / CYCLE as f32);
        out = keep * (out + input - last);
        last = input;
        if n >= CYCLE * 6 {
            samples.push(out);
        }
    }
    let peak = samples.iter().fold(0.01f32, |a, s| a.max(s.abs()));
    samples.iter().map(|s| s / peak).collect()
}

fn hpf_waves(c: &Canvas) {
    let p = pal();
    let row = c.r.height() / 3.0;
    let w = c.r.width();
    for (i, (name, cut, hz)) in [("LOW", 0.08, 60.0), ("MEDIUM", 0.5, 300.0), ("HIGH", 2.0, 1500.0)].into_iter().enumerate() {
        let top = i as f32 * row;
        c.title(c.at(0.0, top + 4.0), Align2::LEFT_TOP, name);
        let graph = Rect::from_min_max(c.at(70.0, top + 6.0), c.at(w * 0.34, top + row - 10.0));
        let pass = move |f: f32| 10.0 * ((f / hz).powi(2) / (1.0 + (f / hz).powi(2))).log10();
        c.p.line_segment([graph.left_bottom(), graph.right_bottom()], Stroke::new(1.0, p.dim));
        response(c, graph, 6.0, -30.0, p.accent, 1.8, pass);
        let x = graph.left() + (hz / 20.0f32).log10() / 3.0 * graph.width();
        c.p.extend(Shape::dashed_line(&[Pos2::new(x, graph.top()), Pos2::new(x, graph.bottom())], Stroke::new(1.0, p.warn), 3.0, 3.0));
        for (k, square) in [false, true].into_iter().enumerate() {
            let left = w * (0.38 + k as f32 * 0.32);
            let area = Rect::from_min_max(c.at(left, top + 8.0), c.at(left + w * 0.28, top + row - 8.0));
            let samples = high_passed(cut, |t| if square { pulse(t, 0.5) } else { saw(t) });
            c.axis(area);
            c.plot(area, p.wave, |x| samples[((x * (samples.len() - 1) as f32) as usize).min(samples.len() - 1)] * 0.95);
        }
    }
    c.label(c.at(w * 0.52, c.r.height()), Align2::CENTER_BOTTOM, "saw", p.weak);
    c.label(c.at(w * 0.84, c.r.height()), Align2::CENTER_BOTTOM, "square", p.weak);
}

fn boost(c: &Canvas) {
    let p = pal();
    let area = Rect::from_min_max(c.at(34.0, 0.0), c.r.max - egui::vec2(16.0, 18.0));
    frequency_grid(c, area, 18.0, -12.0);
    response(c, area, 18.0, -12.0, p.accent, 2.0, |hz| 12.0 * (-((hz / 100.0).log2() / 1.3).powi(2)).exp());
    c.label(Pos2::new(area.right(), area.top() + 8.0), Align2::RIGHT_CENTER, "BOOST: +12 dB around 100 Hz", p.text);
}

fn pan_spread(c: &Canvas) {
    let p = pal();
    let row = c.r.height() / 2.0;
    let slot = (c.r.width() - 90.0) / 12.0;
    for (i, (name, flip)) in [("Spread +", false), ("Spread -", true)].into_iter().enumerate() {
        let top = i as f32 * row;
        c.label(c.at(0.0, top + row * 0.45), Align2::LEFT_CENTER, name, p.text);
        for n in 0..12 {
            let voice = if flip { 12 - n } else { n + 1 };
            // How far from the middle, 0 to 1.
            let side = (n as f32 - 5.5).abs() / 5.5;
            let x = 90.0 + n as f32 * slot;
            let height = (row - 30.0) * (0.45 + 0.55 * side);
            let bar = Rect::from_min_max(c.at(x + 3.0, top + row - 18.0 - height), c.at(x + slot - 3.0, top + row - 18.0));
            c.p.rect_filled(bar, 3.0, p.accent.gamma_multiply(0.35 + 0.65 * side));
            c.label(c.at(x + slot * 0.5, top + row - 9.0), Align2::CENTER_CENTER, &voice.to_string(), p.weak);
        }
    }
    c.label(c.at(90.0, 0.0), Align2::LEFT_TOP, "left", p.weak);
    c.label(c.at(c.r.width(), 0.0), Align2::RIGHT_TOP, "right", p.weak);
}

fn envelope(c: &Canvas) {
    let p = pal();
    let (w, h) = (c.r.width(), c.r.height() - 40.0);
    let at = |x: f32, level: f32| c.at(x * w, 4.0 + (1.0 - level) * h);
    let points = [at(0.0, 0.0), at(0.14, 1.0), at(0.34, 0.55), at(0.72, 0.55), at(1.0, 0.0)];
    c.line(points.to_vec(), p.accent, 2.2);
    for point in &points[1..4] {
        c.p.circle_filled(*point, 3.5, p.accent);
    }
    for (x, name) in [(0.0, ""), (0.14, "Attack"), (0.34, "Decay"), (0.72, "Sustain"), (1.0, "Release")] {
        c.p.extend(Shape::dashed_line(&[at(x, 0.0), at(x, 1.0)], Stroke::new(1.0, p.dim), 3.0, 4.0));
        let before = match name {
            "Attack" => 0.07,
            "Decay" => 0.24,
            "Sustain" => 0.53,
            _ => 0.86,
        };
        if !name.is_empty() {
            c.label(c.at(before * w, h + 14.0), Align2::CENTER_CENTER, name, p.text);
        }
    }
    let y = c.r.bottom() - 4.0;
    c.line(vec![Pos2::new(c.r.left(), y), Pos2::new(c.r.left() + 0.72 * w, y)], p.warn, 3.0);
    c.label(Pos2::new(c.r.left() + 0.36 * w, y - 4.0), Align2::CENTER_BOTTOM, "key held down", p.warn);
}

fn curves(c: &Canvas) {
    let p = pal();
    let area = Rect::from_min_max(c.at(0.0, 2.0), c.at(c.r.width() * 0.55, c.r.height() - 2.0));
    for (power, name, color) in [(0.35, "fast first", p.warn), (1.0, "straight", p.weak), (2.8, "slow first", p.accent)] {
        c.plot(area, color, |x| x.powf(power) * 2.0 - 1.0);
        let row = match name {
            "fast first" => 0.2,
            "straight" => 0.5,
            _ => 0.8,
        };
        c.label(Pos2::new(area.right() + 24.0, area.top() + area.height() * row), Align2::LEFT_CENTER, name, color);
    }
}

/// A random-looking but steady value from -1 to 1 for step `n`.
fn random(n: usize) -> f32 {
    [0.3, -0.7, 0.9, -0.2, 0.6, -0.9, 0.1, 0.75, -0.45][n % 9]
}

fn lfo_shapes(c: &Canvas) {
    let p = pal();
    let cell = size(c.r.width() / 4.0, c.r.height() / 2.0);
    for (i, name) in crate::params::LFO_SHAPES.iter().enumerate() {
        let corner = c.at((i % 4) as f32 * cell.x, (i / 4) as f32 * cell.y);
        let area = Rect::from_min_size(corner + egui::vec2(8.0, 6.0), size(cell.x - 16.0, cell.y - 28.0));
        c.axis(area);
        c.plot(area, p.wave, |x| {
            let t = x * 2.0;
            let v = match i {
                0 => (t * TAU).sin(),
                1 => 1.0 - 4.0 * ((t + 0.25).fract() - 0.5).abs(),
                2 => pulse(t, 0.5),
                3 => saw(t),
                4 => -saw(t),
                5 => random((x * 6.0) as usize),
                _ => {
                    let step = x * 6.0;
                    let n = step as usize;
                    let ease = (1.0 - (step.fract() * std::f32::consts::PI).cos()) * 0.5;
                    random(n) + (random(n + 1) - random(n)) * ease
                }
            };
            v * 0.85
        });
        c.label(Pos2::new(area.center().x, area.bottom() + 12.0), Align2::CENTER_CENTER, name, p.text);
    }
}

fn lfo_delay(c: &Canvas) {
    let p = pal();
    let area = Rect::from_min_max(c.at(0.0, 0.0), c.r.max - egui::vec2(0.0, 18.0));
    let (silent, full) = (0.24, 0.6);
    c.axis(area);
    c.plot(area, p.wave, |x| ((x - silent) / (full - silent)).clamp(0.0, 1.0) * (x * TAU * 14.0).sin() * 0.9);
    for x in [0.0, silent, full] {
        let x = area.left() + x * area.width();
        c.p.line_segment([Pos2::new(x, area.top()), Pos2::new(x, c.r.bottom())], Stroke::new(1.0, p.dim));
    }
    let y = c.r.bottom() - 7.0;
    for (x, name) in [(0.12, "silent (40%)"), (0.42, "fade in (60%)"), (0.8, "full")] {
        c.label(Pos2::new(area.left() + x * area.width(), y), Align2::CENTER_CENTER, name, p.text);
    }
}

fn phase_spread(c: &Canvas) {
    let rows = c.rows(&["Voice 1", "Voice 2", "Voice 3", "Voice 4"], 70.0);
    for (i, area) in rows.into_iter().enumerate() {
        c.axis(area);
        c.plot(area, pal().wave, |x| (x * TAU * 2.0 - i as f32 * TAU * 0.25).sin());
    }
}

fn unison(c: &Canvas) {
    let p = pal();
    let rows = c.rows(&["Unison 2", "Unison 3", "Unison 4", "Unison 6"], 80.0);
    for (voices, area) in [2, 3, 4, 6].into_iter().zip(rows) {
        c.axis(area);
        let x = area.center().x;
        c.p.line_segment([Pos2::new(x, area.top()), Pos2::new(x, area.bottom())], Stroke::new(1.0, p.weak));
        for i in 0..voices {
            let t = i as f32 / (voices - 1) as f32 - 0.5;
            c.p.circle_filled(Pos2::new(x + t * (area.width() - 80.0), area.center().y), 6.0, p.accent);
        }
        c.label(area.left_top(), Align2::LEFT_TOP, "flat", p.weak);
        c.label(area.right_top(), Align2::RIGHT_TOP, "sharp", p.weak);
    }
}

fn porta(c: &Canvas) {
    let p = pal();
    let area = Rect::from_min_max(c.at(0.0, 8.0), c.r.max - egui::vec2(120.0, 8.0));
    let glide = |x: f32, exp: bool| {
        let t = ((x - 0.2) / 0.5).clamp(0.0, 1.0);
        let done = if exp { (1.0 - (-5.0 * t).exp()) / (1.0 - (-5.0f32).exp()) } else { t };
        done * 1.6 - 0.8
    };
    c.plot(area, p.text, |x| glide(x, false));
    c.plot(area, p.warn, |x| glide(x, true));
    c.label(Pos2::new(area.right() + 10.0, area.top() + area.height() * 0.1), Align2::LEFT_CENTER, "new note", p.weak);
    c.label(Pos2::new(area.right() + 10.0, area.bottom() - area.height() * 0.1), Align2::LEFT_CENTER, "previous note", p.weak);
    c.label(Pos2::new(area.center().x + 30.0, area.center().y + 16.0), Align2::LEFT_CENTER, "linear", p.text);
    c.label(Pos2::new(area.left() + area.width() * 0.22, area.top() + 14.0), Align2::LEFT_CENTER, "exponential", p.warn);
}

fn fx_modes(c: &Canvas) {
    let p = pal();
    let w = c.r.width().min(520.0);
    let at = |x: f32, y: f32| c.at(x * w, y);
    for (y, name) in [(14.0, "Insert"), (96.0, "Send"), (166.0, "Bypass")] {
        c.title(at(0.0, y), Align2::LEFT_CENTER, name);
        c.label(at(0.16, y), Align2::CENTER_CENTER, "synth", p.text);
        c.label(at(0.9, y), Align2::CENTER_CENTER, "output", p.text);
    }
    let fx = |x: f32, y: f32| Rect::from_center_size(at(x, y), size(90.0, 26.0));
    let insert = fx(0.53, 14.0);
    c.block(insert, "effects", true);
    c.arrow(at(0.22, 14.0), insert.left_center(), p.text);
    c.arrow(insert.right_center(), at(0.83, 14.0), p.text);
    let send = fx(0.53, 62.0);
    c.block(send, "effects", true);
    c.arrow(at(0.22, 96.0), at(0.83, 96.0), p.text);
    c.arrow(at(0.28, 96.0), send.left_center(), p.text);
    c.arrow(send.right_center(), at(0.78, 96.0), p.text);
    c.label(at(0.53, 108.0), Align2::CENTER_CENTER, "dry", p.weak);
    let off = fx(0.53, 140.0);
    c.block(off, "effects", false);
    c.arrow(at(0.22, 166.0), at(0.83, 166.0), p.text);
}

fn arp_modes(c: &Canvas) {
    // The pitches played, step by step, counted within the four held notes.
    let modes: [(&str, &[u8]); 6] = [
        ("Up", &[0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3]),
        ("Down", &[3, 2, 1, 0, 3, 2, 1, 0, 3, 2, 1, 0]),
        ("Up & Down", &[0, 1, 2, 3, 2, 1, 0, 1, 2, 3, 2, 1]),
        ("Up Alt", &[0, 3, 1, 2, 0, 3, 1, 2, 0, 3, 1, 2]),
        ("Down Alt", &[3, 0, 2, 1, 3, 0, 2, 1, 3, 0, 2, 1]),
        ("Chord", &[]),
    ];
    let names: Vec<&str> = modes.iter().map(|m| m.0).collect();
    for ((_, steps), area) in modes.iter().zip(c.rows(&names, 90.0)) {
        c.p.rect_filled(area, 3.0, pal().track);
        for step in 0..12 {
            let x = area.left() + (step as f32 + 0.5) * area.width() / 12.0;
            let dot = |note: u8| {
                let y = area.bottom() - 4.0 - note as f32 / 3.0 * (area.height() - 8.0);
                c.p.circle_filled(Pos2::new(x, y), 3.5, pal().accent);
            };
            match steps.get(step) {
                Some(&note) => dot(note),
                None => (0..4).for_each(dot),
            }
        }
    }
}

fn swing(c: &Canvas) {
    let rows = c.rows(&["50%", "66%"], 50.0);
    for (share, area) in [0.5, 0.66].into_iter().zip(rows) {
        c.axis(area);
        let pair = area.width() / 4.0;
        for i in 0..4 {
            for (offset, height) in [(0.0, 1.0), (share, 0.6)] {
                let x = area.left() + (i as f32 + offset) * pair + 3.0;
                let note = Rect::from_min_max(Pos2::new(x, area.bottom() - area.height() * height), Pos2::new(x + 8.0, area.bottom()));
                c.p.rect_filled(note, 2.0, pal().accent);
            }
        }
    }
}

fn sequencer(c: &Canvas) {
    let p = pal();
    let steps = [0.9, 0.3, -0.5, 0.6, -0.9, 0.0, 0.4, -0.3, 0.9, 0.3, -0.5, 0.6, -0.9, 0.0, 0.4, -0.3];
    let area = c.r;
    c.axis(area);
    let slot = area.width() / steps.len() as f32;
    let level = |v: f32| area.center().y - v * area.height() * 0.46;
    let mut slewed = Vec::new();
    let mut last = 0.0;
    for (i, v) in steps.into_iter().enumerate() {
        let x = area.left() + i as f32 * slot;
        let bar = Rect::from_two_pos(Pos2::new(x + 3.0, area.center().y), Pos2::new(x + slot - 3.0, level(v)));
        c.p.rect_filled(bar, 2.0, p.accent.gamma_multiply(0.45));
        for k in 0..10 {
            last += (v - last) * 0.3;
            slewed.push(Pos2::new(x + slot * k as f32 / 10.0, level(last)));
        }
    }
    c.line(slewed, p.warn, 1.6);
    c.label(area.right_top(), Align2::RIGHT_TOP, "with slew", p.warn);
}

fn tails(c: &Canvas) {
    let p = pal();
    let w = c.r.width() / 3.0;
    for (i, name) in ["normal", "gated", "reverse"].into_iter().enumerate() {
        let area = Rect::from_min_size(c.at(i as f32 * w + 8.0, 0.0), size(w - 16.0, c.r.height() - 20.0));
        c.p.line_segment([area.left_bottom(), area.right_bottom()], Stroke::new(1.0, p.dim));
        // The reflections, as bars under the tail's envelope.
        for n in 0..28 {
            let x = n as f32 / 27.0;
            let level = match i {
                0 => (-3.2 * x).exp(),
                1 if x < 0.55 => 0.85 - 0.3 * x,
                1 => 0.0,
                _ if x < 0.85 => (-3.2 * (0.85 - x)).exp(),
                _ => 0.0,
            };
            let at = area.left() + x * area.width();
            let top = area.bottom() - level * area.height() * (0.85 + 0.15 * random(n));
            c.p.line_segment([Pos2::new(at, area.bottom()), Pos2::new(at, top)], Stroke::new(2.0, p.accent));
        }
        c.label(Pos2::new(area.center().x, c.r.bottom() - 6.0), Align2::CENTER_CENTER, name, p.text);
    }
}

fn chord(c: &Canvas) {
    let p = pal();
    let keyboard = |x: f32, held: &[usize], caption: &str| {
        let white = 16.0;
        let offset = [0, 0, 1, 1, 2, 3, 3, 4, 4, 5, 5, 6];
        let black = [1, 3, 6, 8, 10];
        let key = |n: usize| (n / 12) * 7 + offset[n % 12];
        for sharp in [false, true] {
            for n in 0..24 {
                if black.contains(&(n % 12)) != sharp {
                    continue;
                }
                let left = x + key(n) as f32 * white;
                let rect = if sharp {
                    Rect::from_min_size(c.at(left + white * 0.68, 4.0), size(white * 0.64, 58.0))
                } else {
                    Rect::from_min_size(c.at(left, 4.0), size(white, 96.0))
                };
                let fill = if held.contains(&n) {
                    p.warn
                } else if sharp {
                    Color32::from_gray(30)
                } else {
                    Color32::from_gray(225)
                };
                c.p.rect_filled(rect, 2.0, fill);
                c.p.rect_stroke(rect, 2.0, Stroke::new(1.0, Color32::from_gray(90)), StrokeKind::Inside);
            }
        }
        c.label(c.at(x + 7.0 * white, 114.0), Align2::CENTER_CENTER, caption, p.text);
    };
    keyboard(0.0, &[0, 4, 7], "stored: C major");
    keyboard(c.r.width() - 224.0, &[5, 9, 12], "press F: F major");
    let y = c.r.top() + 50.0;
    c.arrow(Pos2::new(c.r.left() + 236.0, y), Pos2::new(c.r.right() - 236.0, y), p.accent);
}

fn panel(c: &Canvas) {
    let p = pal();
    let w = c.r.width();
    let row = |y: f32, h: f32, parts: &[(&str, f32, bool)]| {
        let total: f32 = parts.iter().map(|part| part.1).sum();
        let mut x = 0.0;
        for &(name, share, filled) in parts {
            let width = w * share / total;
            c.block(Rect::from_min_size(c.at(x + 2.0, y), size(width - 4.0, h)), name, filled);
            x += width;
        }
    };
    row(0.0, 66.0, &[("ARP / SEQ", 3.0, false), ("DISPLAY", 4.0, true), ("MENUS and DATA ENTRY", 3.0, false)]);
    c.label(c.at(w * 0.5, 80.0), Align2::CENTER_CENTER, "12 voice LEDs at the top right", p.weak);
    row(94.0, 60.0, &[("LFO 1", 1.0, false), ("LFO 2", 1.0, false), ("OSC 1 and 2", 3.0, false), ("POLY", 1.0, false), ("VCF", 2.0, false)]);
    row(162.0, 60.0, &[("PORTAMENTO, VOLUME", 2.0, false), ("VCA", 1.0, false), ("HPF", 1.0, false), ("ENVELOPES: A D S R, VCA VCF MOD, CURVES", 4.0, false)]);
}

fn rear(c: &Canvas) {
    let p = pal();
    let names = ["POWER", "MAINS", "OUT L", "OUT R", "PHONES", "SUSTAIN", "PEDAL", "MIDI IN", "OUT", "THRU", "USB"];
    let slot = c.r.width() / names.len() as f32;
    let y = c.r.top() + 60.0;
    c.p.rect_filled(Rect::from_min_max(c.at(0.0, 30.0), c.at(c.r.width(), 92.0)), 6.0, p.plate);
    for (i, name) in names.iter().enumerate() {
        let centre = Pos2::new(c.r.left() + slot * (i as f32 + 0.5), y);
        let ring = Stroke::new(2.0, p.accent);
        match i {
            0 | 1 | 10 => {
                let s = if i == 10 { size(16.0, 14.0) } else { size(24.0, 18.0) };
                c.p.rect(Rect::from_center_size(centre, s), 3.0, p.track, ring, StrokeKind::Inside);
            }
            7..=9 => {
                c.p.circle(centre, 15.0, p.track, ring);
                for k in 0..5 {
                    let angle = TAU * (0.0 + k as f32 / 8.0);
                    c.p.circle_filled(centre + egui::vec2(angle.cos(), angle.sin()) * 8.0, 1.8, p.text);
                }
            }
            _ => {
                c.p.circle(centre, 11.0, p.track, ring);
                c.p.circle_filled(centre, 4.0, p.text);
            }
        }
        c.label(Pos2::new(centre.x, c.r.top() + 108.0), Align2::CENTER_CENTER, name, p.text);
    }
    c.label(c.at(0.0, 0.0), Align2::LEFT_TOP, "Rear panel (schematic)", p.weak);
}

fn midi_flow(c: &Canvas) {
    let p = pal();
    let w = c.r.width();
    let y = |i: usize| 4.0 + i as f32 * 52.0;
    let inputs = ["MIDI IN", "USB in", "Wi-Fi in"];
    let outputs = ["MIDI OUT / THRU", "USB out", "Wi-Fi out"];
    let synth = Rect::from_min_size(c.at(w * 0.5 - 60.0, 4.0), size(120.0, c.r.height() - 8.0));
    c.block(synth, "DeepMind", true);
    for i in 0..3 {
        let from = Rect::from_min_size(c.at(0.0, y(i)), size(110.0, 34.0));
        let to = Rect::from_min_size(c.at(w - 130.0, y(i)), size(130.0, 34.0));
        c.block(from, inputs[i], false);
        c.block(to, outputs[i], false);
        c.arrow(from.right_center(), Pos2::new(synth.left(), from.center().y), p.accent);
        c.arrow(Pos2::new(synth.right(), to.center().y), to.left_center(), p.accent);
    }
    c.label(Pos2::new(synth.center().x, synth.bottom() - 16.0), Align2::CENTER_CENTER, "with thru switches", p.on_accent);
}

fn display(c: &Canvas) {
    let p = pal();
    let w = c.r.width().min(560.0);
    let left = (c.r.width() - w) * 0.5;
    let at = |x: f32, y: f32| c.at(left + x * w, y);
    c.p.rect(Rect::from_min_max(at(0.0, 0.0), at(1.0, c.r.height())), 6.0, p.plate, Stroke::new(1.0, p.weak), StrokeKind::Inside);
    let part = |x0: f32, y0: f32, x1: f32, y1: f32, number: &str, text: &str| {
        let rect = Rect::from_min_max(at(x0, y0), at(x1, y1)).shrink(2.0);
        c.p.rect_stroke(rect, 4.0, Stroke::new(1.0, p.dim), StrokeKind::Inside);
        c.label(rect.center(), Align2::CENTER_CENTER, text, p.text);
        c.title(rect.left_top() + egui::vec2(4.0, 2.0), Align2::LEFT_TOP, number);
    };
    part(0.01, 4.0, 0.10, 40.0, "1", "A");
    part(0.10, 4.0, 0.20, 40.0, "2", "1");
    part(0.20, 4.0, 0.76, 40.0, "3", "Default Program");
    part(0.76, 4.0, 0.99, 40.0, "4", "NONE");
    part(0.01, 40.0, 0.99, 72.0, "5", "SEQ   INT   BPM:120.0");
    part(0.01, 72.0, 0.45, 110.0, "6", "POLY UNI  [fader]");
    part(0.45, 72.0, 0.72, 110.0, "7", "255");
    part(0.72, 72.0, 0.99, 110.0, "8", "20");
    part(0.01, 110.0, 0.99, 142.0, "9", "DETUNE +/-50.0cents");
    part(0.01, 142.0, 0.50, c.r.height() - 4.0, "10", "parameter drawing");
    let h = (c.r.height() - 4.0 - 142.0) / 3.0;
    for (i, (number, name)) in [("11", "VCA envelope"), ("12", "VCF envelope"), ("13", "MOD envelope")].into_iter().enumerate() {
        let y = 142.0 + i as f32 * h;
        part(0.50, y, 0.99, y + h, number, name);
    }
}

fn timing(c: &Canvas) {
    let p = pal();
    let rows = c.rows(&["1/2", "1/4", "3/16", "1/6", "1/8", "1/12", "1/16"], 46.0);
    let lengths = [0.5, 0.25, 0.1875, 1.0 / 6.0, 0.125, 1.0 / 12.0, 0.0625];
    for (area, length) in rows.into_iter().zip(lengths) {
        let mut x = 0.0f32;
        let mut n = 0;
        while x < 0.999 {
            let end = (x + length).min(1.0);
            let cell = Rect::from_min_max(
                Pos2::new(area.left() + x * area.width() + 1.0, area.top() - 3.0),
                Pos2::new(area.left() + end * area.width() - 1.0, area.bottom() + 3.0),
            );
            c.p.rect_filled(cell, 2.0, if n % 2 == 0 { p.accent } else { p.accent.gamma_multiply(0.45) });
            x = end;
            n += 1;
        }
    }
}

/// Two units sharing a keyboard, the split at middle C.
fn split(c: &Canvas) {
    let p = pal();
    let board = Rect::from_min_max(c.at(0.0, 18.0), c.r.max);
    let keys = piano::keys(board, 36, 28);
    for dark in [false, true] {
        for &(note, key) in keys.iter().filter(|k| matches!(k.0 % 12, 1 | 3 | 6 | 8 | 10) == dark) {
            let unit = if note < 60 { piano::PLAYED } else { piano::SYNTH };
            c.p.rect_filled(key, 2.0, if dark { unit.gamma_multiply(0.55) } else { unit });
            c.p.rect_stroke(key, 2.0, Stroke::new(1.0, Color32::from_gray(60)), StrokeKind::Inside);
        }
    }
    c.label(c.at(c.r.width() * 0.25, 7.0), Align2::CENTER_CENTER, "unit 1", p.text);
    c.label(c.at(c.r.width() * 0.75, 7.0), Align2::CENTER_CENTER, "unit 2, from middle C", p.text);
}
