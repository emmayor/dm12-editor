//! The effects as a signal chain running top to bottom, each drawn as a faceplate in the colors
//! of the Behringer app's (manual section 9.2).

use crate::help::Help;
use crate::modulate;
use crate::fx::{Param, EFFECTS, NOTES};
use crate::fx_page;
use crate::params::P;
use crate::protocol::Program;
use crate::theme::pal;
use crate::widgets::Ed;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};

/// Effect numbers (1 to 4). Stages run in series; a stage's lanes run in parallel.
type Stages = &'static [&'static [&'static [usize]]];

pub enum Routing {
    Forward(Stages),
    /// The main chain, whose last effect has a feedback loop through `back`.
    Feedback { main: &'static [usize], back: &'static [usize] },
}

pub fn routing(n: u8) -> Routing {
    use Routing::{Feedback, Forward};
    match n {
        1 => Forward(&[&[&[1], &[2]], &[&[3, 4]]]),
        2 => Forward(&[&[&[1, 2], &[3, 4]]]),
        3 => Forward(&[&[&[1], &[2], &[3], &[4]]]),
        4 => Forward(&[&[&[1], &[2], &[3]], &[&[4]]]),
        5 => Forward(&[&[&[1, 2]], &[&[3], &[4]]]),
        6 => Forward(&[&[&[1]], &[&[2], &[3], &[4]]]),
        7 => Forward(&[&[&[1, 2, 3], &[4]]]),
        8 => Feedback { main: &[3, 4], back: &[1, 2] },
        9 => Feedback { main: &[4], back: &[1, 2, 3] },
        _ => Forward(&[&[&[1, 2, 3, 4]]]),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Control {
    Knob,
    Fader,
    Digits,
}

struct Face {
    body: Color32,
    ink: Color32,
    knob: Color32,
    accent: Color32,
    /// Background and text of the name display, on units that have one.
    screen: Option<(Color32, Color32)>,
    control: Control,
}

impl Face {
    fn cell(&self) -> Vec2 {
        match self.control {
            Control::Knob => egui::vec2(72.0, 80.0),
            Control::Fader => egui::vec2(72.0, 132.0),
            Control::Digits => egui::vec2(108.0, 52.0),
        }
    }
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

fn face(kind: u8) -> Face {
    let white = rgb(245, 245, 245);
    let dark = rgb(30, 30, 30);
    let silver = rgb(190, 192, 196);
    let black = rgb(24, 24, 26);
    let rack = |screen| Face { body: black, ink: white, knob: rgb(75, 75, 80), accent: rgb(60, 185, 235), screen, control: Control::Knob };
    let stomp = |body| Face { body, ink: white, knob: rgb(45, 45, 48), accent: rgb(255, 235, 160), screen: None, control: Control::Knob };
    let blue_lcd = Some((rgb(20, 90, 200), rgb(150, 220, 255)));
    let green_lcd = Some((rgb(70, 200, 110), rgb(10, 60, 30)));
    match kind {
        // Hall, Rich Plate, Ambience, Chamber, Room: cream faders
        1 | 3 | 4 | 26 | 27 => Face {
            body: rgb(226, 214, 188),
            ink: dark,
            knob: rgb(190, 172, 135),
            accent: rgb(160, 30, 30),
            screen: Some((rgb(15, 20, 25), rgb(80, 220, 230))),
            control: Control::Fader,
        },
        // Plate and the chorus/delay/flanger + reverb units
        2 | 23 | 24 | 25 => rack(blue_lcd),
        // Gated and reverse
        5 | 6 => Face { accent: rgb(110, 230, 140), ..rack(green_lcd) },
        // Rack amp
        7 => Face { body: rgb(42, 42, 44), accent: rgb(110, 230, 100), ..rack(None) },
        // Mood filter
        8 => Face { body: rgb(30, 45, 55), knob: silver, accent: rgb(50, 190, 230), ..rack(None) },
        9 => stomp(rgb(40, 130, 45)),
        10 => stomp(rgb(35, 135, 165)),
        11 => stomp(rgb(160, 45, 170)),
        // Mod delay reverb and delay
        12 | 13 => Face { accent: rgb(120, 230, 90), ..rack(Some((rgb(105, 215, 40), rgb(20, 60, 0)))) },
        // Tap delays
        14 | 15 => Face { body: rgb(48, 48, 50), knob: rgb(55, 110, 100), accent: rgb(120, 220, 195), ..rack(None) },
        // Rotary speaker
        16 => Face { body: rgb(95, 38, 26), knob: rgb(30, 28, 28), accent: rgb(255, 165, 50), ..rack(None) },
        // Chorus-D
        17 => Face { body: rgb(20, 20, 20), knob: silver, accent: rgb(215, 180, 110), ..rack(None) },
        // Enhancer
        18 => Face { body: rgb(222, 192, 112), ink: dark, knob: black, accent: rgb(120, 40, 10), screen: None, control: Control::Knob },
        // Edison
        19 => Face { body: rgb(205, 206, 210), ink: dark, knob: black, accent: rgb(30, 120, 40), screen: None, control: Control::Knob },
        // Auto pan
        20 => stomp(rgb(30, 140, 105)),
        // Tel-Ray
        21 => Face { body: rgb(180, 226, 226), ink: dark, knob: black, accent: rgb(20, 90, 100), screen: None, control: Control::Knob },
        // TC DeepVerb
        22 => Face { body: rgb(88, 104, 138), knob: rgb(65, 70, 85), accent: rgb(195, 220, 255), ..rack(None) },
        // Vintage room
        28 => Face { body: rgb(30, 34, 68), ink: white, knob: silver, accent: rgb(255, 70, 60), screen: None, control: Control::Digits },
        // Dual pitch
        29 => Face { accent: rgb(225, 225, 225), ..rack(None) },
        // Midas EQ
        30 => Face { body: rgb(38, 103, 136), knob: black, accent: rgb(170, 225, 250), ..rack(None) },
        // Fair compressor
        31 => Face { body: rgb(48, 54, 70), knob: black, accent: rgb(235, 190, 90), ..rack(None) },
        // Multiband distortion
        32 => Face { body: rgb(110, 176, 156), ink: dark, knob: silver, accent: rgb(10, 50, 45), screen: None, control: Control::Knob },
        // Noise gate
        33 => Face { body: rgb(172, 42, 36), knob: rgb(40, 80, 165), accent: rgb(255, 225, 215), ..rack(None) },
        // Decimator delay
        34 => Face { body: rgb(22, 50, 68), accent: rgb(110, 185, 255), ..rack(None) },
        // Vintage pitch
        35 => Face { body: rgb(188, 34, 30), knob: silver, accent: rgb(255, 235, 200), ..rack(None) },
        _ => Face { body: rgb(60, 60, 62), ..rack(None) },
    }
}

const TITLE: f32 = 34.0;
const SCREEN: f32 = 30.0;
const GAP: f32 = 18.0;
const LANE_GAP: f32 = 14.0;
const MIN_LANE: f32 = 296.0;
/// Extra height under each row of an effect with synced controls, for their SYNC buttons.
const SYNC_STRIP: f32 = 16.0;

fn sync_strip(kind: u8) -> f32 {
    let synced = EFFECTS.get(kind as usize).is_some_and(|e| e.params.iter().any(|s| Param::parse(s).sync));
    if synced { SYNC_STRIP } else { 0.0 }
}

fn kind_of(ed: &Ed, number: usize) -> u8 {
    ed.get(P::FX_TYPE[number - 1])
}

/// As many as fit, then evened out so that no control is left alone on the last row.
fn columns(face: &Face, count: usize, width: f32) -> usize {
    let fit = (((width - 16.0) / face.cell().x) as usize).max(1);
    count.max(1).div_ceil(count.max(1).div_ceil(fit))
}

fn unit_size(kind: u8, max_width: f32) -> Vec2 {
    let face = face(kind);
    let count = EFFECTS.get(kind as usize).map_or(0, |e| e.params.len());
    if count == 0 {
        return egui::vec2(max_width.min(440.0), TITLE + 4.0);
    }
    let cols = columns(&face, count, max_width);
    let width = (cols as f32 * face.cell().x + 16.0).max(440.0).min(max_width);
    let screen = if face.screen.is_some() { SCREEN } else { 0.0 };
    let height = TITLE + screen + count.div_ceil(cols) as f32 * (face.cell().y + sync_strip(kind)) + 10.0;
    egui::vec2(width, height)
}

/// An effect's place in the graph: stages run top to bottom, lanes left to right, and `depth`
/// counts down a lane.
#[derive(Clone, Copy, Debug)]
struct Place {
    stage: usize,
    lane: usize,
    depth: usize,
    x: f32,
}

struct Unit {
    /// Effect slot, counted from 0.
    slot: usize,
    rect: Rect,
    /// Controls per row. Kept from the layout: working it out again from the rect can round
    /// differently and leave the controls not fitting.
    columns: usize,
    place: Place,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

/// The slot next to `places[from]` on screen.
fn neighbor(places: &[(usize, Place)], from: usize, direction: Direction) -> Option<usize> {
    use Direction::{Down, Left, Right, Up};
    let (_, me) = places[from];
    let others = || places.iter().filter(move |(slot, _)| *slot != places[from].0);
    match direction {
        Left | Right => {
            let lane = if direction == Left { me.lane.checked_sub(1)? } else { me.lane + 1 };
            others()
                .filter(|(_, p)| p.stage == me.stage && p.lane == lane)
                .min_by_key(|(_, p)| p.depth.abs_diff(me.depth))
                .map(|(slot, _)| *slot)
        }
        Up | Down => {
            let step = if direction == Up { me.depth.checked_sub(1) } else { Some(me.depth + 1) };
            let same_lane = step.and_then(|depth| {
                others().find(|(_, p)| p.stage == me.stage && p.lane == me.lane && p.depth == depth)
            });
            if let Some((slot, _)) = same_lane {
                return Some(*slot);
            }
            let stage = if direction == Up { me.stage.checked_sub(1)? } else { me.stage + 1 };
            // In the next stage, take the lane most nearly above or below, and its closest end.
            others()
                .filter(|(_, p)| p.stage == stage)
                .min_by(|(_, a), (_, b)| {
                    let near = |p: &Place| if direction == Up { usize::MAX - p.depth } else { p.depth };
                    (a.x - me.x).abs().total_cmp(&(b.x - me.x).abs()).then(near(a).cmp(&near(b)))
                })
                .map(|(slot, _)| *slot)
        }
    }
}

#[derive(Default)]
struct Layout {
    /// Positions are relative to the chain's top left corner.
    units: Vec<Unit>,
    wires: Vec<(Vec<Pos2>, bool)>,
    labels: Vec<(Pos2, &'static str)>,
}

impl Layout {
    fn wire(&mut self, points: &[Pos2], arrow: bool) {
        self.wires.push((points.to_vec(), arrow));
    }

    fn unit(&mut self, ed: &Ed, number: usize, place: Place, top: f32, max_width: f32) -> Rect {
        let kind = kind_of(ed, number);
        let size = unit_size(kind, max_width);
        let rect = Rect::from_min_size(Pos2::new(place.x - size.x * 0.5, top), size);
        let count = EFFECTS.get(kind as usize).map_or(0, |e| e.params.len());
        let columns = columns(&face(kind), count, max_width);
        self.units.push(Unit { slot: number - 1, rect, columns, place });
        rect
    }

    /// Effects one under the other. Returns the bottom of the last one.
    fn series(&mut self, ed: &Ed, chain: &[usize], place: Place, top: f32, width: f32) -> f32 {
        let x = place.x;
        let mut bottom = top;
        for (i, &number) in chain.iter().enumerate() {
            let y = if i == 0 { top } else { bottom + GAP };
            if i > 0 {
                self.wire(&[Pos2::new(x, bottom), Pos2::new(x, y)], true);
            }
            bottom = self.unit(ed, number, Place { depth: i, ..place }, y, width).bottom();
        }
        bottom
    }
}

fn height_of(ed: &Ed, chain: &[usize], width: f32) -> f32 {
    let units: f32 = chain.iter().map(|&n| unit_size(kind_of(ed, n), width).y).sum();
    units + GAP * chain.len().saturating_sub(1) as f32
}

/// Returns the layout and its height.
fn arrange(ed: &Ed, routed: &Routing, width: f32) -> (Layout, f32) {
    let mut layout = Layout::default();
    let middle = width * 0.5;
    let mut y = 26.0;
    let end_x;
    match routed {
        Routing::Forward(stages) => {
            for (s, stage) in stages.iter().enumerate() {
                let lanes = stage.len() as f32;
                let lane = (width - LANE_GAP * (lanes - 1.0)) / lanes;
                let split = y + 12.0;
                let top = split + GAP;
                let mut bottoms = Vec::new();
                for (i, chain) in stage.iter().enumerate() {
                    let x = i as f32 * (lane + LANE_GAP) + lane * 0.5;
                    layout.wire(&[Pos2::new(middle, y), Pos2::new(middle, split), Pos2::new(x, split), Pos2::new(x, top)], true);
                    let place = Place { stage: s, lane: i, depth: 0, x };
                    bottoms.push((x, layout.series(ed, chain, place, top, lane)));
                }
                let join = bottoms.iter().map(|b| b.1).fold(0.0, f32::max) + 12.0;
                for (x, bottom) in bottoms {
                    layout.wire(&[Pos2::new(x, bottom), Pos2::new(x, join), Pos2::new(middle, join)], false);
                }
                y = join;
            }
            end_x = middle;
        }
        Routing::Feedback { main, back } => {
            let lane = (width - 40.0) * 0.5;
            let (x, back_x) = (lane * 0.5, width - lane * 0.5);
            let (last, first) = main.split_last().expect("a chain has effects");
            if !first.is_empty() {
                layout.wire(&[Pos2::new(x, y), Pos2::new(x, y + GAP)], true);
                y = layout.series(ed, first, Place { stage: 0, lane: 0, depth: 0, x }, y + GAP, lane);
            }
            let merge = y + 22.0;
            let region = merge + 22.0;
            let height = unit_size(kind_of(ed, *last), lane).y;
            let back_height = height_of(ed, back, lane);
            let tall = height.max(back_height);
            let top = region + (tall - height) * 0.5;
            layout.wire(&[Pos2::new(x, y), Pos2::new(x, top)], true);
            let bottom = layout.unit(ed, *last, Place { stage: 1, lane: 0, depth: 0, x }, top, lane).bottom();
            // The loop is drawn flowing upwards, so its first effect is at the bottom.
            let reversed: Vec<usize> = back.iter().rev().copied().collect();
            let back_top = region + (tall - back_height) * 0.5;
            let before = layout.units.len();
            let mut at = back_top;
            for (depth, &number) in reversed.iter().enumerate() {
                let place = Place { stage: 1, lane: 1, depth, x: back_x };
                at = layout.unit(ed, number, place, at, lane).bottom() + GAP;
            }
            for pair in layout.units[before..].windows(2).map(|w| (w[0].rect.bottom(), w[1].rect.top())).collect::<Vec<_>>() {
                layout.wire(&[Pos2::new(back_x, pair.1), Pos2::new(back_x, pair.0)], true);
            }
            let tap = region + tall + 22.0;
            layout.wire(&[Pos2::new(x, bottom), Pos2::new(x, tap), Pos2::new(back_x, tap), Pos2::new(back_x, at - GAP)], true);
            layout.wire(&[Pos2::new(back_x, back_top), Pos2::new(back_x, merge), Pos2::new(x, merge)], true);
            layout.labels.push((Pos2::new(width * 0.5, merge - 8.0), "feedback"));
            y = tap;
            end_x = x;
        }
    }
    layout.wire(&[Pos2::new(end_x, y), Pos2::new(end_x, y + 20.0)], true);
    layout.labels.push((Pos2::new(end_x, y + 30.0), "OUTPUT"));
    let input_x = match routed {
        Routing::Forward(_) => middle,
        Routing::Feedback { .. } => end_x,
    };
    layout.labels.push((Pos2::new(input_x, 8.0), "SYNTH VOICES"));
    if let Routing::Feedback { main, .. } = routed {
        if main.len() == 1 {
            layout.wire(&[Pos2::new(end_x, 16.0), Pos2::new(end_x, 26.0)], false);
        }
    }
    (layout, y + 42.0)
}

/// Exchanges the effects in two slots (counted from 0): type, parameters and level. Modulation
/// routings aimed at either one follow it.
pub fn swap_slots(program: &mut Program, a: usize, b: usize) {
    let mut swap = |x: usize, y: usize| {
        let (at_x, at_y) = (program.get(x), program.get(y));
        program.set(x, at_y);
        program.set(y, at_x);
    };
    // The type and its 12 parameters are stored together.
    for i in 0..13 {
        swap(P::FX_TYPE[a] + i, P::FX_TYPE[b] + i);
    }
    swap(P::FX_GAIN + a, P::FX_GAIN + b);
    // Destinations 78 to 125 are the slots' parameters, 126 to 129 their levels.
    let moved = |d: u8| {
        let other = |slot: usize| if slot == a { b } else if slot == b { a } else { slot };
        match d {
            78..=125 => (78 + other((d - 78) as usize / 12) * 12) as u8 + (d - 78) % 12,
            126..=129 => (126 + other((d - 126) as usize)) as u8,
            _ => d,
        }
    };
    for routing in 0..8 {
        let destination = P::MOD_MATRIX + routing * 3 + 1;
        program.set(destination, moved(program.get(destination)));
    }
}

/// The slot being dragged.
struct Dragged(usize);

/// Seconds a faceplate takes to slide to its new place.
const SLIDE: f64 = 0.3;

/// Faceplates on their way after a swap.
#[derive(Clone)]
struct Slide {
    start: f64,
    /// For each slot that moves: where its new effect was, in chain coordinates.
    from: Vec<(usize, Pos2)>,
}

fn slide_id() -> egui::Id {
    egui::Id::unique("fx-slide")
}

/// Returns the two slots to exchange, after an arrow click or a drag from one to another.
pub fn chain(ui: &mut Ui, ed: &mut Ed) -> Option<(usize, usize)> {
    let routed = routing(ed.get(P::FX_ROUTING));
    let lanes = match &routed {
        Routing::Forward(stages) => stages.iter().map(|s| s.len()).max().unwrap_or(1),
        Routing::Feedback { .. } => 2,
    };
    let width = (ui.available_width() - ui.spacing().scroll.allocated_width())
        .max(lanes as f32 * (MIN_LANE + LANE_GAP));
    let (layout, height) = arrange(ed, &routed, width);
    let (area, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    let offset = area.min.to_vec2();
    let p = pal();
    let painter = ui.painter();
    let stroke = Stroke::new(1.6, p.weak);
    for (points, arrow) in &layout.wires {
        let points: Vec<Pos2> = points.iter().map(|&q| q + offset).collect();
        if let [.., from, to] = points[..] {
            let direction = (to - from).normalized();
            if *arrow && direction != Vec2::ZERO {
                let base = to - direction * 8.0;
                let side = direction.rot90() * 5.0;
                painter.add(Shape::convex_polygon(vec![to, base + side, base - side], p.weak, Stroke::NONE));
            }
        }
        painter.add(Shape::line(points, stroke));
    }
    for (at, text) in &layout.labels {
        painter.text(*at + offset, Align2::CENTER_CENTER, *text, FontId::proportional(12.0), p.weak);
    }
    let places: Vec<(usize, Place)> = layout.units.iter().map(|u| (u.slot, u.place)).collect();
    let now = ui.input(|i| i.time);
    let slide = ui.data(|d| d.get_temp::<Slide>(slide_id())).filter(|s| now - s.start < SLIDE);
    let from = |slot: usize| slide.as_ref()?.from.iter().find(|(s, _)| *s == slot).map(|(_, at)| *at);
    // Moving faceplates are drawn last, so they pass over the others.
    let mut order: Vec<usize> = (0..layout.units.len()).collect();
    order.sort_by_key(|&i| from(layout.units[i].slot).is_some());

    let mut arrow = None;
    for i in order {
        let drawn = &layout.units[i];
        let moves = [Direction::Up, Direction::Down, Direction::Left, Direction::Right]
            .map(|d| (d, neighbor(&places, i, d)));
        let mut rect = drawn.rect.translate(offset);
        if let (Some(slide), Some(from)) = (&slide, from(drawn.slot)) {
            let left = 1.0 - ((now - slide.start) / SLIDE) as f32;
            // Fast at first, settling gently.
            rect = rect.translate((from - drawn.rect.center_top()) * left.clamp(0.0, 1.0).powi(3));
            ui.ctx().request_repaint();
        }
        arrow = unit(ui, ed, drawn.slot, rect, drawn.columns, &moves).or(arrow);
    }
    let rects: Vec<(usize, Rect)> = layout.units.iter().map(|u| (u.slot, u.rect.translate(offset))).collect();
    let dropped = drop_target(ui, ed, &rects);

    let at = |slot: usize| layout.units.iter().find(|u| u.slot == slot).map(|u| u.rect.center_top());
    if let Some((a, b)) = arrow.or(dropped) {
        // Both effects travel to each other's places.
        let from = [(a, at(b)), (b, at(a))].into_iter().filter_map(|(slot, at)| Some((slot, at?))).collect();
        ui.data_mut(|d| d.insert_temp(slide_id(), Slide { start: now, from }));
        ui.ctx().request_repaint();
    }
    arrow.or(dropped)
}
/// While a faceplate is being dragged: marks the one under the pointer and swaps on release.
fn drop_target(ui: &mut Ui, ed: &Ed, units: &[(usize, Rect)]) -> Option<(usize, usize)> {
    let dragged = egui::DragAndDrop::payload::<Dragged>(ui.ctx())?.0;
    let pointer = ui.ctx().pointer_interact_pos()?;
    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    // Scroll when held near the top or bottom edge.
    let view = ui.clip_rect();
    if pointer.y < view.top() + 40.0 {
        ui.scroll_with_delta(egui::vec2(0.0, 12.0));
    } else if pointer.y > view.bottom() - 40.0 {
        ui.scroll_with_delta(egui::vec2(0.0, -12.0));
    }
    ui.ctx().request_repaint();

    let target = units.iter().find(|(slot, rect)| *slot != dragged && rect.contains(pointer));
    let p = pal();
    if let Some((_, rect)) = target {
        ui.painter().rect_stroke(*rect, 8.0, Stroke::new(3.0, p.warn), StrokeKind::Outside);
    }
    // A small stand-in for the faceplate travels with the pointer.
    let kind = ed.get(P::FX_TYPE[dragged]);
    let face = face(kind);
    let name = EFFECTS.get(kind as usize).map_or("?", |e| e.name);
    let hint = match target {
        Some((slot, _)) => format!("Swap with FX {}", slot + 1),
        None => "Drop on another effect".to_string(),
    };
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("fx-ghost")));
    let ghost = Rect::from_min_size(pointer + egui::vec2(12.0, 10.0), egui::vec2(220.0, 110.0));
    painter.rect(ghost, 8.0, face.body.gamma_multiply(0.85), Stroke::new(2.5, p.warn), StrokeKind::Inside);
    let title = format!("FX {}  {name}", dragged + 1);
    painter.text(ghost.center() - egui::vec2(0.0, 12.0), Align2::CENTER_CENTER, title, FontId::proportional(15.0), face.ink);
    painter.text(ghost.center() + egui::vec2(0.0, 16.0), Align2::CENTER_CENTER, hint, FontId::proportional(12.0), face.ink);
    if ui.input(|i| i.pointer.any_released()) {
        egui::DragAndDrop::clear_payload(ui.ctx());
        return target.map(|(slot, _)| (dragged, *slot));
    }
    None
}

fn grip_id(slot: usize) -> egui::Id {
    egui::Id::unique(("fx-grip", slot))
}

/// Six dots to drag a faceplate by.
fn grip(ui: &mut Ui, slot: usize, ink: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 20.0), Sense::hover());
    let response = ui.interact(rect, grip_id(slot), Sense::drag());
    if response.drag_started() {
        egui::DragAndDrop::set_payload(ui.ctx(), Dragged(slot));
    }
    let strength = if response.hovered() || response.dragged() { 1.0 } else { 0.65 };
    for column in [-3.0, 3.0] {
        for row in [-5.0, 0.0, 5.0] {
            ui.painter().circle_filled(rect.center() + egui::vec2(column, row), 1.7, ink.gamma_multiply(strength));
        }
    }
    response.on_hover_cursor(egui::CursorIcon::Grab).help("Drag onto another effect to swap them.");
}

fn unit(
    ui: &mut Ui,
    ed: &mut Ed,
    slot: usize,
    rect: Rect,
    cols: usize,
    moves: &[(Direction, Option<usize>)],
) -> Option<(usize, usize)> {
    let mut swap = None;
    let type_offset = P::FX_TYPE[slot];
    let mut kind = ed.get(type_offset);
    let ed_kind_before = kind;
    let face = face(kind);
    let bypassed = ed.get(P::FX_MODE) == 2;
    let painter = ui.painter();
    painter.rect(rect, 8.0, face.body, Stroke::new(1.0, pal().border), StrokeKind::Inside);
    for corner in [rect.left_top(), rect.right_top(), rect.left_bottom(), rect.right_bottom()] {
        let toward = rect.center() - corner;
        let inward = egui::vec2(toward.x.signum(), toward.y.signum()) * 6.0;
        painter.circle(corner + inward, 2.5, Color32::from_gray(150), Stroke::new(1.0, Color32::from_gray(60)));
    }

    let bar = Rect::from_min_size(rect.min + egui::vec2(12.0, 6.0), egui::vec2(rect.width() - 24.0, 22.0));
    let mut header = ui.new_child(egui::UiBuilder::new().id_salt(("unit", slot)).max_rect(bar));
    header.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        grip(ui, slot, face.ink);
        ui.label(RichText::new(format!("FX {}", slot + 1)).family(crate::fonts::title()).strong().color(face.ink));
        ui.spacing_mut().button_padding.x = 2.0;
        // Only the directions in which there is a neighbor.
        for &(direction, other) in moves {
            let Some(other) = other else { continue };
            let arrow = match direction {
                Direction::Up => "\u{2b06}",
                Direction::Down => "\u{2b07}",
                Direction::Left => "\u{2b05}",
                Direction::Right => "\u{27a1}",
            };
            let hint = format!("Swap with FX {}", other + 1);
            if ui.add(egui::Button::new(arrow).small()).help(hint).clicked() {
                swap = Some((slot, other));
            }
        }
        egui::ComboBox::from_id_salt(("fx", slot))
            .width((rect.width() - 220.0).clamp(80.0, 140.0))
            .height(520.0)
            .truncate()
            .selected_text(EFFECTS.get(kind as usize).map_or("?", |e| e.name))
            .show_ui(ui, |ui| {
                for (i, effect) in EFFECTS.iter().enumerate() {
                    ui.selectable_value(&mut kind, i as u8, effect.name);
                }
            }).response.help(crate::help::effect(EFFECTS.get(kind as usize).map_or("", |e| e.name)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let mut level = ed.get(P::FX_GAIN + slot);
            let response = ui.add(egui::DragValue::new(&mut level).range(0..=150)).about(P::FX_GAIN + slot);
            if !modulate::holding_right(ui) {
                ed.set(P::FX_GAIN + slot, level);
            }
            modulate::boxed(ui, ed, &response, P::FX_GAIN + slot);
            ui.label(RichText::new("Level").small().color(face.ink));
        });
    });
    ed.set(type_offset, kind);

    // A newly picked effect is laid out on the next frame.
    if kind != ed_kind_before {
        ui.ctx().request_repaint();
        return swap;
    }
    let Some(effect) = EFFECTS.get(kind as usize).filter(|e| !e.params.is_empty()) else { return swap };
    let mut top = rect.top() + TITLE;
    if let Some((background, ink)) = face.screen {
        let width = (rect.width() - 80.0).min(300.0);
        let screen = Rect::from_min_size(Pos2::new(rect.center().x - width * 0.5, top), egui::vec2(width, SCREEN - 6.0));
        ui.painter().rect_filled(screen, 3.0, background);
        let name = if bypassed { "BYPASSED".to_string() } else { effect.name.to_uppercase() };
        ui.painter().text(screen.center(), Align2::CENTER_CENTER, name, FontId::monospace(14.0), ink);
        top += SCREEN;
    }
    let cell = face.cell();
    let row = cell.y + sync_strip(kind);
    let left = rect.center().x - cols as f32 * cell.x * 0.5;
    for (i, spec) in effect.params.iter().enumerate() {
        let at = Pos2::new(left + (i % cols) as f32 * cell.x, top + (i / cols) as f32 * row);
        control(ui, ed, Rect::from_min_size(at, cell), &face, spec, type_offset + 1 + i);
    }
    swap
}

/// Dragging up or down changes a value; Shift for fine steps.
fn drag(ui: &mut Ui, rect: Rect, offset: usize, value: u8, max: u8) -> (u8, bool, egui::Response) {
    let id = ui.scope_id().with(("fx-drag", offset));
    let response = ui.interact(rect, id, Sense::click_and_drag());
    if response.drag_started() {
        ui.data_mut(|d| d.insert_temp(id, value as f32));
    }
    let mut new = value;
    if response.dragged_by(egui::PointerButton::Primary) {
        let fine = if ui.input(|i| i.modifiers.shift) { 0.2 } else { 1.0 };
        let step = -response.drag_delta().y * max as f32 / 130.0 * fine;
        let exact = (ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(value as f32) + step).clamp(0.0, max as f32);
        ui.data_mut(|d| d.insert_temp(id, exact));
        new = exact.round() as u8;
    }
    let hot = response.hovered() || response.dragged();
    (new, hot, response)
}

fn control(ui: &mut Ui, ed: &mut Ed, cell: Rect, face: &Face, spec: &'static str, offset: usize) {
    let param = Param::parse(spec);
    let before = ed.get(offset).min(param.max);
    let mut value = before;
    let small = FontId::proportional(11.0);
    let digits = face.control == Control::Digits && param.options.is_empty();
    let label_y = if digits { cell.bottom() - 8.0 } else { cell.top() + 8.0 };
    ui.painter().text(Pos2::new(cell.center().x, label_y), Align2::CENTER_CENTER, param.label, small.clone(), face.ink);

    // The button sits in the strip under the control.
    let one_knob = fx_page::one_knob(ui);
    if param.sync && !one_knob {
        let button = Rect::from_center_size(Pos2::new(cell.center().x, cell.bottom() + 6.0), egui::vec2(42.0, 13.0));
        let id = ui.scope_id().with(("fx-sync", offset));
        if ui.interact(button, id, Sense::click()).help("SYNC: switch between note lengths that follow the tempo and a free time.").clicked() {
            value = fx_page::switch_sync(ui, &param, offset, value);
        }
        let synced = (value as usize) < NOTES.len();
        let painter = ui.painter();
        let fill = if synced { face.accent } else { Color32::from_gray(30) };
        painter.rect(button, 3.0, fill, Stroke::new(1.0, Color32::from_gray(110)), StrokeKind::Inside);
        let bright = synced && face.accent.r() as u16 + face.accent.g() as u16 > 280;
        let ink = if bright { Color32::BLACK } else { Color32::WHITE };
        painter.text(button.center(), Align2::CENTER_CENTER, "SYNC", FontId::proportional(10.0), ink);
    }
    // Whatever is drawn on top of this adds itself, so that a right click works anywhere on it.
    let mut over = ui.interact(cell, ui.scope_id().with(("fx-over", offset)), Sense::click());
    let (low, high) = param.range(value, one_knob);
    let span = (high - low).max(1) as f32;

    match param.options.len() {
        // A switch with a lamp.
        2 => {
            let button = Rect::from_center_size(cell.center(), egui::vec2(cell.width() - 10.0, 26.0));
            let id = ui.scope_id().with(("fx-switch", offset));
            let response = ui.interact(button, id, Sense::click());
            over |= response.clone();
            if response.clicked() {
                value ^= 1;
            }
            let painter = ui.painter();
            painter.rect(button, 4.0, Color32::from_gray(30), Stroke::new(1.0, Color32::from_gray(110)), StrokeKind::Inside);
            let lamp = if value == 1 { face.accent } else { Color32::from_gray(70) };
            painter.circle_filled(button.left_center() + egui::vec2(9.0, 0.0), 4.0, lamp);
            painter.text(button.center() + egui::vec2(6.0, 0.0), Align2::CENTER_CENTER, param.format(value), small, Color32::WHITE);
        }
        // A row of buttons, one under the other.
        3 | 4 => {
            let height = 14.0_f32.min((cell.height() - 18.0) / param.options.len() as f32);
            for (k, name) in param.options.iter().enumerate() {
                let button = Rect::from_min_size(
                    Pos2::new(cell.left() + 6.0, cell.top() + 17.0 + k as f32 * height),
                    egui::vec2(cell.width() - 12.0, height - 1.0),
                );
                let id = ui.scope_id().with(("fx-button", offset, k));
                let response = ui.interact(button, id, Sense::click());
                over |= response.clone();
                if response.clicked() {
                    value = k as u8;
                }
                let on = value as usize == k;
                let painter = ui.painter();
                painter.rect_filled(button, 2.0, if on { face.accent } else { Color32::from_gray(30) });
                let text = if on && face.accent.r() as u16 + face.accent.g() as u16 > 280 { Color32::BLACK } else { Color32::WHITE };
                painter.text(button.center(), Align2::CENTER_CENTER, *name, FontId::proportional(10.5), text);
            }
        }
        0 => match face.control {
            Control::Knob => {
                let (new, hot, response) = drag(ui, cell, offset, value - low, high - low);
                over |= response;
                value = low + new;
                let painter = ui.painter();
                let center = Pos2::new(cell.center().x, cell.top() + 40.0);
                let angle = |t: f32| Vec2::angled((135.0 + 270.0 * t).to_radians());
                for k in 0..=10 {
                    painter.circle_filled(center + angle(k as f32 / 10.0) * 22.0, 1.0, face.ink.gamma_multiply(0.7));
                }
                let rim = if hot { face.accent } else { Color32::from_gray(15) };
                painter.circle(center, 17.0, face.knob, Stroke::new(2.0, rim));
                let t = (value - low) as f32 / span;
                let pointer = if face.knob.r() > 140 { Color32::BLACK } else { Color32::WHITE };
                painter.line_segment([center + angle(t) * 5.0, center + angle(t) * 16.0], Stroke::new(2.5, pointer));
                painter.text(Pos2::new(cell.center().x, cell.bottom() - 9.0), Align2::CENTER_CENTER, param.format(value), FontId::monospace(11.0), face.ink);
            }
            Control::Fader => {
                let (new, hot, response) = drag(ui, cell, offset, value - low, high - low);
                over |= response;
                value = low + new;
                let painter = ui.painter();
                let track = Rect::from_min_max(
                    Pos2::new(cell.center().x - 2.0, cell.top() + 22.0),
                    Pos2::new(cell.center().x + 2.0, cell.bottom() - 22.0),
                );
                for k in 0..=8 {
                    let y = track.top() + k as f32 * track.height() / 8.0;
                    painter.hline(cell.center().x - 22.0..=cell.center().x - 9.0, y, Stroke::new(1.0, face.ink.gamma_multiply(0.6)));
                    painter.hline(cell.center().x + 9.0..=cell.center().x + 22.0, y, Stroke::new(1.0, face.ink.gamma_multiply(0.6)));
                }
                painter.rect_filled(track, 2.0, Color32::from_gray(20));
                let y = track.bottom() - (value - low) as f32 / span * track.height();
                let cap = Rect::from_center_size(Pos2::new(cell.center().x, y), egui::vec2(28.0, 12.0));
                let edge = if hot { face.accent } else { Color32::from_gray(60) };
                painter.rect(cap, 2.0, face.knob, Stroke::new(1.5, edge), StrokeKind::Inside);
                painter.hline(cap.x_range(), y, Stroke::new(1.0, Color32::from_gray(40)));
                painter.text(Pos2::new(cell.center().x, cell.bottom() - 9.0), Align2::CENTER_CENTER, param.format(value), FontId::monospace(11.0), face.accent);
            }
            Control::Digits => {
                let (new, hot, response) = drag(ui, cell, offset, value - low, high - low);
                over |= response;
                value = low + new;
                let painter = ui.painter();
                let window = Rect::from_min_size(cell.min + egui::vec2(6.0, 6.0), egui::vec2(cell.width() - 12.0, 28.0));
                let edge = if hot { face.accent } else { Color32::from_gray(90) };
                painter.rect(window, 2.0, Color32::from_rgb(20, 4, 4), Stroke::new(1.0, edge), StrokeKind::Inside);
                painter.text(window.center(), Align2::CENTER_CENTER, param.format(value), FontId::monospace(15.0), face.accent);
            }
        },
        // A longer list.
        _ => {
            let area = Rect::from_center_size(cell.center(), egui::vec2(cell.width() - 6.0, 22.0));
            let mut child = ui.new_child(egui::UiBuilder::new().id_salt(("fx-list", offset)).max_rect(area));
            let list = egui::ComboBox::from_id_salt(("fx-option", offset))
                .width(area.width())
                .height(420.0)
                .truncate()
                .selected_text(param.format(value))
                .show_ui(&mut child, |ui| {
                    for (k, name) in param.options.iter().enumerate() {
                        ui.selectable_value(&mut value, k as u8, *name);
                    }
                });
            over |= list.response;
        }
    }
    if value != before {
        ed.set(offset, value);
    }

    let over = over.help(crate::help::fx_control(param.label));

    // Knobs and faders show how far they are moved; the rest are only outlined.
    let routes = modulate::menu(ed, &over, offset);
    if routes.is_empty() {
        return;
    }
    let range = (low, high, param.max);
    let painter = ui.painter();
    match (param.options.len(), face.control) {
        (0, Control::Knob) => {
            modulate::around(painter, Pos2::new(cell.center().x, cell.top() + 40.0), 21.0, value, range, &routes);
        }
        (0, Control::Fader) => {
            let track = Rect::from_min_max(
                Pos2::new(cell.center().x - 2.0, cell.top() + 22.0),
                Pos2::new(cell.center().x + 2.0, cell.bottom() - 22.0),
            );
            modulate::border(painter, cell.shrink(1.0), &routes);
            modulate::upright(painter, track, 17.0, value, range, &routes);
        }
        (0, Control::Digits) => {
            let window = Rect::from_min_size(cell.min + egui::vec2(6.0, 6.0), egui::vec2(cell.width() - 12.0, 28.0));
            modulate::border(painter, window.expand(2.0), &routes);
        }
        _ => modulate::border(painter, cell.shrink(2.0), &routes),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draws the chain in an off-screen window and returns all the text on it.
    fn texts(program: &mut Program, width: f32) -> Vec<String> {
        fn walk(shape: &Shape, out: &mut Vec<String>) {
            match shape {
                Shape::Text(t) => out.push(t.galley.text().to_string()),
                Shape::Vec(list) => list.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(width, 2000.0))),
            ..Default::default()
        };
        let mut changes = Vec::new();
        let output = ctx.run_ui(input, |ui| {
            chain(ui, &mut Ed { p: program, changes: &mut changes });
        });
        let mut out = Vec::new();
        output.shapes.iter().for_each(|s| walk(&s.shape, &mut out));
        out
    }

    fn places(n: u8) -> Vec<(usize, Place)> {
        let mut program = Program::init();
        program.set(P::FX_ROUTING, n);
        let mut changes = Vec::new();
        let ed = Ed { p: &mut program, changes: &mut changes };
        arrange(&ed, &routing(n), 1600.0).0.units.iter().map(|u| (u.slot, u.place)).collect()
    }

    /// The effect number reached from effect `number`, both counted from 1.
    fn next(routing: u8, number: usize, direction: Direction) -> Option<usize> {
        let places = places(routing);
        let from = places.iter().position(|(slot, _)| *slot == number - 1).unwrap();
        neighbor(&places, from, direction).map(|slot| slot + 1)
    }

    #[test]
    fn arrows_follow_positions_on_screen() {
        use Direction::{Down, Left, Right, Up};
        // Three lanes above effect 4.
        assert_eq!(next(4, 2, Left), Some(1));
        assert_eq!(next(4, 2, Right), Some(3));
        assert_eq!(next(4, 2, Down), Some(4));
        assert_eq!(next(4, 4, Up), Some(2));
        assert_eq!(next(4, 1, Left), None);
        assert_eq!(next(4, 1, Up), None);
        // Feedback: 3 above 4, with the loop (2 drawn above 1) to the right of 4.
        assert_eq!(next(8, 3, Down), Some(4));
        assert_eq!(next(8, 4, Right), Some(2));
        assert_eq!(next(8, 2, Left), Some(4));
        assert_eq!(next(8, 2, Down), Some(1));
        assert_eq!(next(8, 1, Up), Some(2));
        assert_eq!(next(8, 2, Up), Some(3));
        assert_eq!(next(8, 3, Up), None);
    }

    /// The chain in an off-screen window, one frame at a time.
    struct Window {
        ctx: egui::Context,
        program: Program,
    }

    impl Window {
        fn new(routing: u8) -> Self {
            let mut program = Program::init();
            program.set(P::FX_ROUTING, routing);
            let mut window = Window { ctx: egui::Context::default(), program };
            window.frame(Vec::new());
            window
        }

        fn frame(&mut self, events: Vec<egui::Event>) -> (Option<(usize, usize)>, egui::FullOutput) {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1400.0, 800.0))),
                events,
                ..Default::default()
            };
            let mut changes = Vec::new();
            let mut swap = None;
            let program = &mut self.program;
            let output = self.ctx.run_ui(input, |ui| {
                swap = chain(ui, &mut Ed { p: program, changes: &mut changes });
            });
            (swap, output)
        }

        fn click(&mut self, pos: Pos2, pressed: bool) -> Option<(usize, usize)> {
            let button = egui::PointerButton::Primary;
            self.frame(vec![egui::Event::PointerButton { pos, button, pressed, modifiers: Default::default() }]).0
        }

        fn move_to(&mut self, pos: Pos2) -> Option<(usize, usize)> {
            self.frame(vec![egui::Event::PointerMoved(pos)]).0
        }

        fn grips(&self) -> [Pos2; 4] {
            std::array::from_fn(|slot| self.ctx.read_response(grip_id(slot)).expect("grip").rect.center())
        }
    }

    #[test]
    fn dragging_a_grip_swaps_and_slides_both_effects() {
        let mut window = Window::new(3);
        let home = window.grips();
        let (from, to) = (home[0], home[2]);
        assert_eq!(window.move_to(from), None);
        assert_eq!(window.click(from, true), None);
        assert_eq!(window.move_to(from + egui::vec2(40.0, 10.0)), None);
        assert_eq!(window.move_to(to), None);
        assert_eq!(window.click(to, false), Some((0, 2)));

        // Positions are read one frame behind.
        window.frame(Vec::new());
        window.frame(Vec::new());
        let sliding = window.grips();
        assert!(sliding[0].x > home[0].x + 100.0, "slot 1 starts over by slot 3");
        assert!(sliding[2].x < home[2].x - 100.0, "slot 3 starts over by slot 1");
        assert_eq!(sliding[1], home[1]);
        for _ in 0..30 {
            window.frame(Vec::new());
        }
        assert_eq!(window.grips(), home);
    }

    #[test]
    fn an_arrow_slides_both_effects() {
        let mut window = Window::new(3);
        let home = window.grips();
        // The leftmost right arrow belongs to the first effect.
        let (_, output) = window.frame(Vec::new());
        let arrow = output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == "\u{27a1}" => Some(t.pos + t.galley.size() * 0.5),
                _ => None,
            })
            .min_by(|a, b| a.x.total_cmp(&b.x))
            .expect("arrow");
        window.move_to(arrow);
        window.click(arrow, true);
        assert_eq!(window.click(arrow, false), Some((0, 1)));

        // Positions are read one frame behind.
        window.frame(Vec::new());
        window.frame(Vec::new());
        let sliding = window.grips();
        assert!(sliding[0].x > home[0].x + 100.0 && sliding[1].x < home[1].x - 100.0);
        assert_eq!(sliding[2..], home[2..]);
    }

    #[test]
    fn the_sync_button_switches_between_time_and_notes() {
        let mut window = Window::new(0);
        window.program.set(P::FX_TYPE[0], 13);
        window.program.set(P::FX_TYPE[0] + 2, 120);
        window.frame(Vec::new());
        let (_, output) = window.frame(Vec::new());
        let button = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == "SYNC" => Some(t.pos + t.galley.size() * 0.5),
                _ => None,
            })
            .expect("button");
        window.move_to(button);
        for expected in [7, 120] {
            window.click(button, true);
            window.click(button, false);
            assert_eq!(window.program.get(P::FX_TYPE[0] + 2), expected);
        }
    }

    #[test]
    fn every_control_is_drawn_at_any_width() {
        // Hall Reverb and 3-Tap Delay, the two seen or found to lose controls.
        for kind in [1u8, 14] {
            // Three lanes and then one, as in routing 5.
            let mut program = Program::init();
            program.set(P::FX_ROUTING, 4);
            program.set(P::FX_TYPE[0], kind);
            let label = Param::parse(EFFECTS[kind as usize].params.last().unwrap()).label;
            for width in (900..1950).step_by(1) {
                let shown = texts(&mut program, width as f32);
                assert!(shown.iter().any(|t| t == label), "{} at width {width}", EFFECTS[kind as usize].name);
            }
        }
    }

    #[test]
    fn swapping_slots_moves_effects_and_their_modulation() {
        let mut program = Program::init();
        for (slot, kind) in [1u8, 13, 10, 31].into_iter().enumerate() {
            program.set(P::FX_TYPE[slot], kind);
            program.set(P::FX_TYPE[slot] + 12, kind + 100);
            program.set(P::FX_GAIN + slot, slot as u8 + 50);
        }
        // FX1 parameter 3, FX2 level, FX3 parameter 1, and VCF frequency.
        for (routing, destination) in [80u8, 127, 102, 17].into_iter().enumerate() {
            program.set(P::MOD_MATRIX + routing * 3 + 1, destination);
        }
        let before = program.clone();

        swap_slots(&mut program, 0, 1);
        assert_eq!([program.get(P::FX_TYPE[0]), program.get(P::FX_TYPE[1])], [13, 1]);
        assert_eq!([program.get(P::FX_TYPE[0] + 12), program.get(P::FX_TYPE[1] + 12)], [113, 101]);
        assert_eq!([program.get(P::FX_GAIN), program.get(P::FX_GAIN + 1)], [51, 50]);
        let destinations: Vec<u8> = (0..4).map(|r| program.get(P::MOD_MATRIX + r * 3 + 1)).collect();
        assert_eq!(destinations, [92, 126, 102, 17]);

        swap_slots(&mut program, 0, 1);
        assert!(program == before);
    }

    #[test]
    fn every_routing_uses_each_slot_once() {
        for n in 0..10 {
            let mut used: Vec<usize> = match routing(n) {
                Routing::Forward(stages) => stages.iter().flat_map(|s| s.iter()).flat_map(|c| c.iter()).copied().collect(),
                Routing::Feedback { main, back } => main.iter().chain(back).copied().collect(),
            };
            used.sort();
            assert_eq!(used, [1, 2, 3, 4], "routing {n}");
        }
    }
}
