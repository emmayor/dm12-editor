//! The modulation matrix as a patch board. Sources and destinations are dragged out of the two
//! toolboxes, arranged freely and wired together, with a depth knob on each wire. It edits the
//! same bytes as the matrix listed under it, so the two always agree.
//!
//! Block positions are only kept while a preset is loaded; each preset is laid out afresh.

use crate::help::Help;
use crate::modulate;
use crate::params::{self, P};
use crate::theme::pal;
use crate::widgets::Ed;
use eframe::egui::{self, Align2, Color32, FontId, Id, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui};
use std::collections::{BTreeMap, BTreeSet};

/// One color per routing, shared by the board and the matrix.
pub const COLORS: [(u8, u8, u8); 8] = [
    (220, 90, 90), (230, 150, 70), (200, 180, 40), (100, 185, 70),
    (50, 175, 120), (80, 150, 230), (130, 110, 230), (200, 100, 200),
];

const ROUTINGS: usize = 8;
const SOURCE_WIDTH: f32 = 140.0;
const DESTINATION_WIDTH: f32 = 180.0;
/// A block on the board.
const NODE: egui::Vec2 = egui::Vec2::new(150.0, 32.0);
/// Room each depth knob needs, top to bottom.
const KNOB_SPACE: f32 = 72.0;
const GROUPS: [(&str, &[(u8, u8)]); 17] = [
    ("LFO 1", &[(1, 4)]),
    ("LFO 2", &[(5, 8)]),
    ("Oscillators", &[(9, 15), (61, 62), (130, 132)]),
    ("Filter", &[(17, 20), (63, 63)]),
    ("All envelopes", &[(21, 31)]),
    ("Envelope 1", &[(32, 39)]),
    ("Envelope 2", &[(40, 47)]),
    ("Envelope 3", &[(48, 55)]),
    ("Amplifier", &[(56, 60)]),
    ("Voices and drift", &[(16, 16), (64, 67)]),
    ("Arp and sequencer", &[(68, 69)]),
    ("Matrix depths", &[(70, 77)]),
    ("FX 1", &[(78, 89), (126, 126)]),
    ("FX 2", &[(90, 101), (127, 127)]),
    ("FX 3", &[(102, 113), (128, 128)]),
    ("FX 4", &[(114, 125), (129, 129)]),
    ("Other", &[]),
];

/// A source or a destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum End {
    Source(u8),
    Destination(u8),
}

/// What is being dragged with the mouse.
#[derive(Clone, Copy)]
enum Drag {
    /// A block out of a toolbox.
    Block(End),
    /// A wire out of a block's dot.
    Wire(End),
}
#[derive(Clone, Copy)]
struct Routing {
    slot: usize,
    source: u8,
    destination: u8,
    depth: i16,
}

fn routing(ed: &Ed, slot: usize) -> Routing {
    let base = P::MOD_MATRIX + slot * 3;
    let (source, destination) = (ed.get(base), ed.get(base + 1));
    Routing { slot, source, destination, depth: ed.get(base + 2) as i16 - 128 }
}

/// The routings that have either end set.
fn used(ed: &Ed) -> Vec<Routing> {
    (0..ROUTINGS).map(|slot| routing(ed, slot)).filter(|r| r.source != 0 || r.destination != 0).collect()
}

/// Makes a routing, completing a half-set one if it matches. Returns false when all are in use.
pub fn connect(ed: &mut Ed, source: u8, destination: u8) -> bool {
    let all: Vec<Routing> = (0..ROUTINGS).map(|slot| routing(ed, slot)).collect();
    if all.iter().any(|r| r.source == source && r.destination == destination) {
        return true;
    }
    let half = all.iter().find(|r| {
        (r.source == source && r.destination == 0) || (r.source == 0 && r.destination == destination)
    });
    let free = all.iter().find(|r| r.source == 0 && r.destination == 0);
    let Some((slot, fresh)) = half.map(|r| (r.slot, false)).or(free.map(|r| (r.slot, true))) else {
        return false;
    };
    let base = P::MOD_MATRIX + slot * 3;
    // A new routing starts silent; the depth goes first so nothing jumps.
    if fresh {
        ed.set(base + 2, 128);
    }
    ed.set(base, source);
    ed.set(base + 1, destination);
    true
}

/// Gives a routing another number, exchanging places with whatever had it. "Mod N Depth"
/// destinations keep their number, so this chooses which routing they act on.
fn move_to_slot(ed: &mut Ed, from: usize, to: usize) {
    let base = |slot: usize| P::MOD_MATRIX + slot * 3;
    let was: [u8; 3] = std::array::from_fn(|i| ed.get(base(from) + i));
    let mut other: [u8; 3] = std::array::from_fn(|i| ed.get(base(to) + i));
    // An empty place can hold a leftover depth; don't carry it back.
    if other[..2] == [0, 0] {
        other[2] = 128;
    }
    for i in 0..3 {
        ed.set(base(to) + i, was[i]);
        ed.set(base(from) + i, other[i]);
    }
}

pub fn disconnect(ed: &mut Ed, slot: usize) {
    let base = P::MOD_MATRIX + slot * 3;
    ed.set(base + 2, 128);
    ed.set(base, 0);
    ed.set(base + 1, 0);
}

/// Where each block sits, as fractions of the room on the board.
#[derive(Clone, Default)]
struct Board {
    /// The preset this arrangement belongs to.
    preset: (Option<usize>, String),
    blocks: BTreeMap<End, egui::Vec2>,
    /// The ends that were wired when the page was last drawn. One that has lost its wires since
    /// was rerouted elsewhere, on the synth for instance, and its block goes with them.
    wired: BTreeSet<End>,
}

/// The sources and destinations that routings use.
fn ends_of(routings: &[Routing]) -> BTreeSet<End> {
    routings
        .iter()
        .flat_map(|r| [(r.source != 0).then_some(End::Source(r.source)), (r.destination != 0).then_some(End::Destination(r.destination))])
        .flatten()
        .collect()
}

/// Sources in a column on the left and destinations on the right, ordered so that the wires
/// cross as little as a few sorting passes can manage.
fn auto_layout(routings: &[Routing]) -> BTreeMap<End, egui::Vec2> {
    let mut sources = Vec::new();
    let mut destinations = Vec::new();
    for r in routings {
        if r.source != 0 && !sources.contains(&r.source) {
            sources.push(r.source);
        }
        if r.destination != 0 && !destinations.contains(&r.destination) {
            destinations.push(r.destination);
        }
    }
    // Each side moves towards the average height of what it is wired to.
    let order = |side: &mut Vec<u8>, other: &[u8], ends: &dyn Fn(&Routing) -> (u8, u8)| {
        let weight = |n: u8| {
            let places: Vec<usize> = routings
                .iter()
                .filter(|r| ends(r).0 == n)
                .filter_map(|r| other.iter().position(|o| *o == ends(r).1))
                .collect();
            places.iter().sum::<usize>() as f32 / places.len().max(1) as f32
        };
        side.sort_by(|a, b| weight(*a).total_cmp(&weight(*b)));
    };
    for _ in 0..4 {
        order(&mut destinations, &sources, &|r| (r.destination, r.source));
        order(&mut sources, &destinations, &|r| (r.source, r.destination));
    }

    let mut blocks = BTreeMap::new();
    let mut column = |ends: Vec<End>, x: f32| {
        let n = ends.len() as f32;
        let step = (1.0 / (n - 1.0).max(1.0)).min(0.16);
        for (i, end) in ends.into_iter().enumerate() {
            blocks.insert(end, egui::vec2(x, 0.5 + (i as f32 - (n - 1.0) * 0.5) * step));
        }
    };
    column(sources.into_iter().map(End::Source).collect(), 0.08);
    column(destinations.into_iter().map(End::Destination).collect(), 0.92);
    blocks
}

/// A spot in the column of `end` that no other block is using.
fn free_spot(blocks: &BTreeMap<End, egui::Vec2>, end: End) -> egui::Vec2 {
    let x = if matches!(end, End::Source(_)) { 0.08 } else { 0.92 };
    (0..13)
        .map(|i| egui::vec2(x, 0.04 + i as f32 * 0.08))
        .find(|at| blocks.values().all(|b| (b.x - at.x).abs() > 0.2 || (b.y - at.y).abs() > 0.07))
        .unwrap_or(egui::vec2(x, 0.5))
}

/// Blocks on the board have every routing's ends, and a new preset starts tidy. Blocks whose
/// wires were taken away from outside the page are removed; ones unwired here stay.
fn sync(board: &mut Board, preset: (Option<usize>, String), routings: &[Routing]) {
    if board.preset != preset {
        *board = Board { preset, blocks: auto_layout(routings), wired: BTreeSet::new() };
    }
    let wired = ends_of(routings);
    for end in board.wired.difference(&wired) {
        board.blocks.remove(end);
    }
    for &end in &wired {
        if !board.blocks.contains_key(&end) {
            let at = free_spot(&board.blocks, end);
            board.blocks.insert(end, at);
        }
    }
    board.wired = wired;
}

fn block_rect(canvas: Rect, at: egui::Vec2) -> Rect {
    Rect::from_min_size(canvas.min + (canvas.size() - NODE) * at, NODE)
}

/// The fraction that puts a block's middle at `center`, as far as the board allows.
fn fraction(canvas: Rect, center: Pos2) -> egui::Vec2 {
    let at = (center - NODE * 0.5 - canvas.min) / (canvas.size() - NODE);
    egui::vec2(at.x.clamp(0.0, 1.0), at.y.clamp(0.0, 1.0))
}

/// The dot a block's wires leave from.
fn dot(end: End, rect: Rect) -> Pos2 {
    match end {
        End::Source(_) => rect.right_center(),
        End::Destination(_) => rect.left_center(),
    }
}

fn tool_id(end: End) -> Id {
    Id::unique(("mod-tool", end))
}

fn node_id(end: End) -> Id {
    Id::unique(("mod-node", end))
}

fn dot_id(end: End) -> Id {
    Id::unique(("mod-dot", end))
}

fn remove_id(end: End) -> Id {
    Id::unique(("mod-remove", end))
}

fn knob_id(slot: usize) -> Id {
    Id::unique(("mod-knob", slot))
}

fn group_id(group: usize) -> Id {
    Id::unique(("mod-group", group))
}

fn source_name(n: u8) -> &'static str {
    params::MOD_SOURCES.get(n as usize).copied().unwrap_or("?")
}

fn name_of(ed: &Ed, end: End) -> String {
    match end {
        End::Source(n) => source_name(n).to_string(),
        End::Destination(n) => params::destination_name(n, P::FX_TYPE.map(|offset| ed.get(offset))),
    }
}

/// An entry in a toolbox, to be dragged onto the board.
fn tool(ui: &mut Ui, end: End, text: &str, colors: &[Color32], placed: bool) {
    let p = pal();
    let width = ui.available_width() - 4.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 20.0), Sense::hover());
    let response = ui.interact(rect, tool_id(end), Sense::drag());
    if response.drag_started() {
        egui::DragAndDrop::set_payload(ui.ctx(), Drag::Block(end));
    }
    let painter = ui.painter();
    let fill = if response.hovered() { p.hover } else { p.card };
    painter.rect(rect, 4.0, fill, Stroke::new(1.0, p.border), StrokeKind::Inside);
    // Entries already on the board are dimmed.
    let ink = if placed { p.weak } else { p.text };
    painter.text(rect.left_center() + egui::vec2(8.0, 0.0), Align2::LEFT_CENTER, text, FontId::proportional(12.0), ink);
    for (i, color) in colors.iter().enumerate() {
        painter.circle_filled(Pos2::new(rect.right() - 7.0 - i as f32 * 8.0, rect.center().y), 3.0, *color);
    }
    let kind = match end {
        End::Source(_) => "source",
        End::Destination(_) => "destination",
    };
    response.on_hover_cursor(egui::CursorIcon::Grab).help(format!("{text}: drag onto the board to use it as a {kind}."));
}
/// The wire colors of the routings that match.
fn colors_of(routings: &[Routing], matches: impl Fn(&Routing) -> bool) -> Vec<Color32> {
    let color = |r: &Routing| {
        let (red, green, blue) = COLORS[r.slot];
        Color32::from_rgb(red, green, blue)
    };
    routings.iter().filter(|r| matches(r)).map(color).collect()
}

fn destinations(ui: &mut Ui, ed: &Ed, routings: &[Routing], open: &mut BTreeSet<usize>, board: &Board) {
    let p = pal();
    let fx_types = P::FX_TYPE.map(|offset| ed.get(offset));
    for (g, (title, ranges)) in GROUPS.iter().enumerate() {
        if ranges.is_empty() {
            continue;
        }
        let members: Vec<u8> = ranges.iter().flat_map(|&(a, b)| a..=b).collect();
        let expanded = open.contains(&g);
        let width = ui.available_width() - 4.0;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 20.0), Sense::hover());
        let header = ui.interact(rect, group_id(g), Sense::click()).help("Click to open or close this group of destinations.");
        let color = if header.hovered() { p.text } else { p.accent };
        // Drawn, because the fonts have no small triangles.
        let c = rect.left_center() + egui::vec2(5.0, 0.0);
        let triangle = if expanded { [(-4.0, -2.5), (4.0, -2.5), (0.0, 3.5)] } else { [(-2.5, -4.0), (3.5, 0.0), (-2.5, 4.0)] };
        let points = triangle.map(|(x, y)| c + egui::vec2(x, y)).to_vec();
        ui.painter().add(Shape::convex_polygon(points, color, Stroke::NONE));
        ui.painter().text(rect.left_center() + egui::vec2(15.0, 0.0), Align2::LEFT_CENTER, *title, FontId::proportional(12.5), color);
        if header.clicked() {
            if !open.remove(&g) {
                open.insert(g);
            }
        }
        for d in members {
            // An effect slot only offers what its effect lets be modulated.
            if expanded && params::is_destination(d, fx_types) {
                let end = End::Destination(d);
                let colors = colors_of(routings, |r| r.destination == d);
                tool(ui, end, &params::destination_name(d, fx_types), &colors, board.blocks.contains_key(&end));
            }
        }
    }
}

/// A smooth wire that leaves and arrives horizontally.
fn wire(from: Pos2, to: Pos2) -> Vec<Pos2> {
    let pull = egui::vec2((to.x - from.x) * 0.5, 0.0);
    let points = [from, from + pull, to - pull, to];
    (0..=32)
        .map(|i| {
            let t = i as f32 / 32.0;
            let u = 1.0 - t;
            let weights = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            let sum = points.iter().zip(weights).fold(egui::Vec2::ZERO, |sum, (q, w)| sum + q.to_vec2() * w);
            sum.to_pos2()
        })
        .collect()
}

/// Puts each knob as near as it can to where it would like to be, clear of the other knobs and
/// of the blocks.
fn spread(wanted: &[Pos2], blocks: &[Rect], canvas: Rect) -> Vec<Pos2> {
    let mut order: Vec<usize> = (0..wanted.len()).collect();
    order.sort_by(|&a, &b| wanted[a].y.total_cmp(&wanted[b].y));
    let mut placed: Vec<Pos2> = Vec::new();
    let mut knobs = wanted.to_vec();
    for i in order {
        let x = wanted[i].x.clamp(canvas.left() + 20.0, (canvas.right() - 40.0).max(canvas.left() + 20.0));
        let fits = |at: Pos2| {
            at.y >= canvas.top() + 39.0
                && at.y <= canvas.bottom() - 31.0
                && placed.iter().all(|k| (k.x - at.x).abs() >= 70.0 || (k.y - at.y).abs() >= KNOB_SPACE)
                && blocks.iter().all(|b| !b.expand2(egui::vec2(40.0, 38.0)).contains(at))
        };
        // Up or down first; sideways once that column is full.
        knobs[i] = [0.0, -76.0, 76.0, -152.0, 152.0]
            .into_iter()
            .flat_map(|dx| (0..200).flat_map(move |step| [step as f32 * -6.0, step as f32 * 6.0].map(|dy| (dx, dy))))
            .map(|(dx, dy)| Pos2::new(x + dx, wanted[i].y + dy))
            .find(|at| canvas.x_range().contains(at.x) && fits(*at))
            .unwrap_or(Pos2::new(x, wanted[i].y));
        placed.push(knobs[i]);
    }
    knobs
}
/// The routing's number, and the list to change it.
fn slot_list(ui: &mut Ui, ed: &mut Ed, routing_now: Routing, center: Pos2, color: Color32) {
    let area = Rect::from_center_size(center - egui::vec2(0.0, 28.0), egui::vec2(46.0, 18.0));
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(("mod-slot", routing_now.slot)).max_rect(area));
    child.spacing_mut().button_padding = egui::vec2(4.0, 0.0);
    child.spacing_mut().interact_size.y = 18.0;
    let mut chosen = routing_now.slot;
    let name = |ed: &Ed, end: Option<End>| end.map_or("?".to_string(), |end| name_of(ed, end));
    egui::ComboBox::from_id_salt(("mod-slot-list", routing_now.slot))
        .width(area.width())
        .height(260.0)
        .selected_text(RichText::new((routing_now.slot + 1).to_string()).strong().color(color))
        .show_ui(&mut child, |ui| {
            ui.set_min_width(230.0);
            for slot in 0..ROUTINGS {
                let r = routing(ed, slot);
                let holds = if r.source == 0 && r.destination == 0 {
                    "free".to_string()
                } else {
                    let source = name(ed, (r.source != 0).then_some(End::Source(r.source)));
                    let destination = name(ed, (r.destination != 0).then_some(End::Destination(r.destination)));
                    format!("{source} \u{2192} {destination}")
                };
                ui.selectable_value(&mut chosen, slot, format!("{}   {holds}", slot + 1));
            }
        })
        .response
        .help("Routing number: the one a \"Mod N Depth\" destination acts on.");
    if chosen != routing_now.slot {
        move_to_slot(ed, routing_now.slot, chosen);
        ui.ctx().request_repaint();
    }
}

/// The depth knob of a routing and the button that removes it.
fn knob(ui: &mut Ui, ed: &mut Ed, routing: Routing, center: Pos2) {
    let p = pal();
    let (red, green, blue) = COLORS[routing.slot];
    let color = Color32::from_rgb(red, green, blue);
    let offset = P::MOD_MATRIX + routing.slot * 3 + 2;
    let id = knob_id(routing.slot);
    let response = ui.interact(Rect::from_center_size(center, egui::vec2(34.0, 34.0)), id, Sense::click_and_drag());
    if response.drag_started() {
        ui.data_mut(|d| d.insert_temp(id, ed.get(offset) as f32));
    }
    if response.dragged() {
        let fine = if ui.input(|i| i.modifiers.shift) { 0.2 } else { 1.0 };
        let delta = response.drag_delta();
        let step = (delta.x - delta.y) * 1.2 * fine;
        let exact = (ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(128.0) + step).clamp(0.0, 255.0);
        ui.data_mut(|d| d.insert_temp(id, exact));
        ed.set(offset, exact.round() as u8);
    }
    if response.double_clicked() {
        ed.set(offset, 128);
    }

    let depth = ed.get(offset) as i16 - 128;
    let hot = response.hovered() || response.dragged();
    let painter = ui.painter();
    painter.circle(center, 17.0, p.card, Stroke::new(if hot { 2.5 } else { 1.5 }, color));
    // Zero points up; full depth either way is 135 degrees from there.
    let angle = (depth as f32 / 128.0 * 135.0 - 90.0).to_radians();
    let direction = egui::vec2(angle.cos(), angle.sin());
    painter.line_segment([center + direction * 5.0, center + direction * 15.0], Stroke::new(2.5, p.text));
    painter.text(center + egui::vec2(0.0, 25.0), Align2::CENTER_CENTER, format!("{depth:+}"), FontId::monospace(11.0), p.text);
    response.help("Depth of this routing. Drag (Shift for fine steps), double-click for zero.");

    let close = Rect::from_center_size(center + egui::vec2(28.0, 0.0), egui::vec2(16.0, 16.0));
    if ui.put(close, egui::Button::new("\u{d7}").small()).help("Remove this routing.").clicked() {
        disconnect(ed, routing.slot);
    } else {
        slot_list(ui, ed, routing, center, color);
    }
}

/// Draws a block on the board. Returns true when its cross was clicked.
fn node(ui: &mut Ui, end: End, rect: Rect, name: &str, colors: &[Color32]) -> bool {
    let p = pal();
    let body = ui.interact(rect, node_id(end), Sense::hover());
    let close = Rect::from_center_size(
        match end {
            End::Source(_) => rect.left_center() + egui::vec2(12.0, 0.0),
            End::Destination(_) => rect.right_center() - egui::vec2(12.0, 0.0),
        },
        egui::vec2(16.0, 16.0),
    );
    let cross = ui.interact(close, remove_id(end), Sense::click());
    let painter = ui.painter();
    let border = colors.first().map_or(Stroke::new(1.0, p.weak), |c| Stroke::new(1.8, *c));
    painter.rect(rect, 7.0, if body.hovered() { p.hover } else { p.card }, border, StrokeKind::Inside);
    let kind = match end {
        End::Source(_) => "SOURCE",
        End::Destination(_) => "DESTINATION",
    };
    painter.text(rect.center() - egui::vec2(0.0, 8.0), Align2::CENTER_CENTER, kind, FontId::proportional(10.0), p.weak);
    painter.text(rect.center() + egui::vec2(0.0, 5.0), Align2::CENTER_CENTER, name, FontId::proportional(12.0), p.text);
    let ink = if cross.hovered() { p.warn } else { p.weak };
    painter.text(close.center(), Align2::CENTER_CENTER, "\u{d7}", FontId::proportional(14.0), ink);
    painter.circle(dot(end, rect), 6.0, colors.first().copied().unwrap_or(p.card), Stroke::new(1.5, p.text));
    let clicked = cross.clicked();
    cross.help("Remove this block and its routings.");
    body.help("Drag to move this block. Pull a wire from its dot to connect it.");
    clicked
}

/// Draws every routing and its knob.
fn wires(ui: &mut Ui, routings: &[Routing], rects: &BTreeMap<End, Rect>, canvas: Rect) -> Vec<(Routing, Pos2)> {
    let p = pal();
    let port = |end: End| rects.get(&end).map(|r| dot(end, *r));
    let ends: Vec<(Option<Pos2>, Option<Pos2>)> =
        routings.iter().map(|r| (port(End::Source(r.source)), port(End::Destination(r.destination)))).collect();
    let wanted: Vec<Pos2> = ends
        .iter()
        .map(|ends| match *ends {
            (Some(a), Some(b)) => a + (b - a) * 0.5,
            (Some(a), None) => a + egui::vec2(120.0, 0.0),
            (None, Some(b)) => b - egui::vec2(120.0, 0.0),
            (None, None) => canvas.center(),
        })
        .collect();
    let blocks: Vec<Rect> = rects.values().copied().collect();
    let knobs = spread(&wanted, &blocks, canvas);

    for ((routing, (source, destination)), at) in routings.iter().zip(&ends).zip(&knobs) {
        let (red, green, blue) = COLORS[routing.slot];
        let color = Color32::from_rgb(red, green, blue);
        // The weight of an edge is its depth; negative depths are dashed.
        let weight = routing.depth.unsigned_abs() as f32 / 128.0;
        let stroke = Stroke::new(1.2 + weight * 7.0, color.gamma_multiply(0.55 + weight * 0.45));
        let painter = ui.painter();
        let draw = |points: Vec<Pos2>| {
            if routing.depth < 0 {
                painter.extend(Shape::dashed_line(&points, stroke, 9.0, 5.0));
            } else {
                painter.add(Shape::line(points, stroke));
            }
        };
        match source {
            Some(from) => draw(wire(*from, *at - egui::vec2(17.0, 0.0))),
            None => {
                painter.text(*at - egui::vec2(24.0, 0.0), Align2::RIGHT_CENTER, "no source", FontId::proportional(12.0), p.weak);
            }
        }
        match destination {
            Some(to) => draw(wire(*at + egui::vec2(36.0, 0.0), *to)),
            None => {
                painter.text(*at + egui::vec2(42.0, 0.0), Align2::LEFT_CENTER, "no destination", FontId::proportional(12.0), p.weak);
            }
        }
    }
    routings.iter().copied().zip(knobs).collect()
}

/// A toolbox down one side.
fn toolbox(ui: &mut Ui, rect: Rect, title: &str, content: impl FnOnce(&mut Ui)) {
    let p = pal();
    ui.painter().rect(rect, 8.0, p.card, Stroke::new(1.0, p.border), StrokeKind::Inside);
    let inner = rect.shrink2(egui::vec2(6.0, 8.0));
    let mut column = ui.new_child(egui::UiBuilder::new().id_salt(title).max_rect(inner));
    column.label(RichText::new(title).family(crate::fonts::title()).strong().color(p.accent));
    egui::ScrollArea::vertical().id_salt(title).auto_shrink(false).show(&mut column, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        content(ui);
    });
}

/// Height of the matrix under the board: four rows.
const MATRIX_HEIGHT: f32 = 4.0 * MATRIX_ROW + 12.0;
const MATRIX_ROW: f32 = 23.0;

/// A list of exactly this width, cutting off a name that is too long for it.
fn cell(ui: &mut Ui, width: f32, content: impl FnOnce(&mut Ui)) {
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(egui::vec2(width, 20.0), layout, content);
}

/// The eight routings as a list, in two columns of four.
fn matrix(ui: &mut Ui, rect: Rect, ed: &mut Ed) {
    let p = pal();
    ui.painter().rect(rect, 8.0, p.card, Stroke::new(1.0, p.border), StrokeKind::Inside);
    let fx_types = P::FX_TYPE.map(|offset| ed.get(offset));
    let destinations: Vec<String> = (0..=params::MOD_DESTINATION_MAX).map(|d| params::destination_name(d, fx_types)).collect();
    let inner = rect.shrink2(egui::vec2(8.0, 6.0));
    let column = (inner.width() - 16.0) * 0.5;
    ui.painter().vline(inner.center().x, inner.y_range(), Stroke::new(1.0, p.border));
    for slot in 0..ROUTINGS {
        let base = P::MOD_MATRIX + slot * 3;
        let (r, g, b) = COLORS[slot];
        let at = inner.min + egui::vec2((slot / 4) as f32 * (column + 16.0), (slot % 4) as f32 * MATRIX_ROW);
        let area = Rect::from_min_size(at, egui::vec2(column, MATRIX_ROW));
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        let ui = &mut ui.new_child(egui::UiBuilder::new().id_salt(("row", slot)).max_rect(area).layout(layout));
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.spacing_mut().interact_size.y = 20.0;
        ui.spacing_mut().button_padding.y = 1.0;

        ui.colored_label(Color32::from_rgb(r, g, b), RichText::new((slot + 1).to_string()).strong());
        let mut source = ed.get(base);
        // Without room for sliders the two lists share what the number leaves.
        let free = column - 90.0;
        let tight = column < 360.0;
        let width = if tight { free * 0.46 } else { column * 0.27 }.clamp(64.0, 120.0);
        cell(ui, width, |ui| {
            egui::ComboBox::from_id_salt(("source", slot))
                .width(width)
                .height(420.0)
                .truncate()
                .selected_text(params::MOD_SOURCES[source.min(24) as usize])
                .show_ui(ui, |ui| {
                    for (i, name) in params::MOD_SOURCES.iter().enumerate() {
                        ui.selectable_value(&mut source, i as u8, *name);
                    }
                })
                .response
                .help(crate::help::parameter(base).unwrap_or_default());
        });
        ed.set(base, source);
        ui.label("\u{2192}");
        let mut destination = ed.get(base + 1);
        let width = if tight { free * 0.54 } else { column * 0.3 }.clamp(76.0, 150.0);
        cell(ui, width, |ui| {
            egui::ComboBox::from_id_salt(("destination", slot))
                .width(width)
                .height(420.0)
                .truncate()
                .selected_text(params::destination_name(destination, fx_types))
                .show_ui(ui, |ui| {
                    for (i, name) in destinations.iter().enumerate() {
                        if !params::is_destination(i as u8, fx_types) && i as u8 != destination {
                            continue;
                        }
                        ui.selectable_value(&mut destination, i as u8, name);
                    }
                })
                .response
                .help(crate::help::parameter(base + 1).unwrap_or_default());
        });
        ed.set(base + 1, destination);

        // A slider where there is room for one, otherwise just the number.
        let mut depth = ed.get(base + 2) as i16 - 128;
        if ui.available_width() >= 110.0 {
            ui.spacing_mut().slider_width = ui.available_width() - 56.0;
            let response = ui.add(egui::Slider::new(&mut depth, -128..=127)).about(base + 2);
            if !modulate::holding_right(ui) {
                ed.set(base + 2, (depth + 128) as u8);
            }
            modulate::slider(ui, ed, &response, base + 2, ed.get(base + 2), (0, 255, 255));
        } else {
            let response = ui.add(egui::DragValue::new(&mut depth).range(-128..=127)).about(base + 2);
            if !modulate::holding_right(ui) {
                ed.set(base + 2, (depth + 128) as u8);
            }
            modulate::boxed(ui, ed, &response, base + 2);
        }
    }
}

/// `preset` is the library slot being edited, if any.
pub fn show(ui: &mut Ui, ed: &mut Ed, preset: Option<usize>) {
    let p = pal();
    let routings = used(ed);
    let groups_id = Id::unique("mod-open-groups");
    let board_id = Id::unique("mod-board");
    let mut open: BTreeSet<usize> = ui.data(|d| d.get_temp(groups_id)).unwrap_or_default();
    let mut board: Board = ui.data(|d| d.get_temp(board_id)).unwrap_or_else(|| Board {
        // Matches no preset, so the first one gets laid out.
        preset: (Some(usize::MAX), String::new()),
        blocks: BTreeMap::new(),
        wired: BTreeSet::new(),
    });
    sync(&mut board, (preset, ed.p.name()), &routings);

    ui.horizontal(|ui| {
        let free = ROUTINGS - routings.len();
        for slot in 0..ROUTINGS {
            let (mark, _) = ui.allocate_exact_size(egui::vec2(12.0, 16.0), Sense::hover());
            if routings.iter().any(|r| r.slot == slot) {
                let (red, green, blue) = COLORS[slot];
                ui.painter().circle_filled(mark.center(), 5.0, Color32::from_rgb(red, green, blue));
            } else {
                ui.painter().circle_stroke(mark.center(), 5.0, Stroke::new(1.0, p.weak));
            }
        }
        if free == 0 {
            ui.label(RichText::new("All 8 routings are in use. Remove one to add another.").color(p.warn));
        } else {
            ui.label(format!("{free} of {ROUTINGS} routings available"));
            ui.label(RichText::new("Drag blocks onto the board, then wire their dots together.").weak());
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Tidy up").help("Arrange the routed blocks again.").clicked() {
                board.blocks = auto_layout(&routings);
            }
        });
    });
    ui.add_space(4.0);

    let area = ui.available_rect_before_wrap();
    ui.allocate_rect(area, Sense::hover());

    let left = Rect::from_min_size(area.min, egui::vec2(SOURCE_WIDTH, area.height()));
    let right = Rect::from_min_max(Pos2::new(area.right() - DESTINATION_WIDTH, area.top()), area.max);
    let under = area.bottom() - MATRIX_HEIGHT;
    let canvas = Rect::from_min_max(Pos2::new(left.right() + 8.0, area.top()), Pos2::new(right.left() - 8.0, under - 8.0));
    let list = Rect::from_min_max(Pos2::new(canvas.left(), under), Pos2::new(canvas.right(), area.bottom()));
    let inside = canvas.shrink(12.0);

    toolbox(ui, left, "SOURCES", |ui| {
        for n in 1..params::MOD_SOURCES.len() as u8 {
            let end = End::Source(n);
            let colors = colors_of(&routings, |r| r.source == n);
            tool(ui, end, source_name(n), &colors, board.blocks.contains_key(&end));
        }
    });
    toolbox(ui, right, "DESTINATIONS", |ui| {
        ui.horizontal(|ui| {
            if ui.small_button("Expand all").help("Open every group of destinations.").clicked() {
                open = (0..GROUPS.len()).collect();
            }
            if ui.small_button("Collapse all").help("Close every group of destinations.").clicked() {
                open.clear();
            }
        });
        destinations(ui, ed, &routings, &mut open, &board);
    });

    ui.painter().rect_stroke(canvas, 8.0, Stroke::new(1.0, p.border), StrokeKind::Inside);
    let mut y = canvas.top() + 24.0;
    while y < canvas.bottom() {
        let mut x = canvas.left() + 24.0;
        while x < canvas.right() {
            ui.painter().circle_filled(Pos2::new(x, y), 1.0, p.border);
            x += 24.0;
        }
        y += 24.0;
    }
    if board.blocks.is_empty() {
        let hint = "Drag a source and a destination here, then wire their dots together.";
        ui.painter().text(canvas.center(), Align2::CENTER_CENTER, hint, FontId::proportional(13.0), p.weak);
    }

    // Moving blocks and pulling wires, before anything is drawn at the new places. The dot is
    // registered after the body so that it wins where they overlap.
    for (end, at) in board.blocks.iter_mut() {
        let body = ui.interact(block_rect(inside, *at), node_id(*end), Sense::drag());
        if body.dragged() {
            *at = fraction(inside, block_rect(inside, *at).center() + body.drag_delta());
        }
        let port = Rect::from_center_size(dot(*end, block_rect(inside, *at)), egui::vec2(20.0, 20.0));
        let pull = ui.interact(port, dot_id(*end), Sense::drag());
        if pull.drag_started() {
            egui::DragAndDrop::set_payload(ui.ctx(), Drag::Wire(*end));
        }
        pull.on_hover_cursor(egui::CursorIcon::Crosshair).help("Drag from this dot to another block's to route one to the other.");
    }
    let rects: BTreeMap<End, Rect> = board.blocks.iter().map(|(end, at)| (*end, block_rect(inside, *at))).collect();

    let knobs = wires(ui, &routings, &rects, canvas);
    let mut removed = None;
    for (end, rect) in &rects {
        let colors = colors_of(&routings, |r| match *end {
            End::Source(n) => r.source == n,
            End::Destination(n) => r.destination == n,
        });
        if node(ui, *end, *rect, &name_of(ed, *end), &colors) {
            removed = Some(*end);
        }
    }
    for (routing, at) in knobs {
        knob(ui, ed, routing, at);
    }
    if let Some(end) = removed {
        for r in &routings {
            if end == End::Source(r.source) || end == End::Destination(r.destination) {
                disconnect(ed, r.slot);
            }
        }
        board.blocks.remove(&end);
        ui.ctx().request_repaint();
    }

    dragging(ui, ed, &mut board, &rects, canvas, inside);
    matrix(ui, list, ed);
    // Including what was changed just now, so that unwiring here leaves the blocks.
    board.wired = ends_of(&used(ed));
    ui.data_mut(|d| {
        d.insert_temp(groups_id, open);
        d.insert_temp(board_id, board);
    });
}

/// While something is being dragged: shows it at the pointer, and places or connects on release.
fn dragging(ui: &mut Ui, ed: &mut Ed, board: &mut Board, rects: &BTreeMap<End, Rect>, canvas: Rect, inside: Rect) {
    let Some(drag) = egui::DragAndDrop::payload::<Drag>(ui.ctx()).map(|d| *d) else { return };
    let Some(pointer) = ui.ctx().pointer_interact_pos() else { return };
    let p = pal();
    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    ui.ctx().request_repaint();
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::unique("mod-ghost")));
    // The block of the other kind under the pointer.
    let target = match drag {
        Drag::Wire(end) => rects
            .iter()
            .find(|(other, rect)| {
                matches!(end, End::Source(_)) != matches!(other, End::Source(_)) && rect.expand(8.0).contains(pointer)
            })
            .map(|(other, rect)| (*other, *rect)),
        Drag::Block(_) => None,
    };
    match drag {
        Drag::Wire(end) => {
            if let Some(rect) = rects.get(&end) {
                let from = dot(end, *rect);
                painter.add(Shape::line(wire(from, pointer), Stroke::new(2.5, p.warn)));
            }
            if let Some((_, rect)) = target {
                painter.rect_stroke(rect, 7.0, Stroke::new(3.0, p.warn), StrokeKind::Outside);
            }
        }
        Drag::Block(end) => {
            let ghost = Rect::from_center_size(pointer, NODE);
            painter.rect(ghost, 7.0, p.card.gamma_multiply(0.92), Stroke::new(2.0, p.warn), StrokeKind::Inside);
            painter.text(ghost.center(), Align2::CENTER_CENTER, name_of(ed, end), FontId::proportional(12.0), p.text);
        }
    }

    if ui.input(|i| i.pointer.any_released()) {
        egui::DragAndDrop::clear_payload(ui.ctx());
        match drag {
            Drag::Block(end) => {
                if canvas.contains(pointer) {
                    board.blocks.insert(end, fraction(inside, pointer));
                }
            }
            Drag::Wire(end) => match (end, target) {
                (End::Source(source), Some((End::Destination(destination), _)))
                | (End::Destination(destination), Some((End::Source(source), _))) => {
                    connect(ed, source, destination);
                }
                _ => {}
            },
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::Program;
    use egui::{Event, PointerButton};

    #[test]
    fn every_destination_is_listed_once() {
        let mut all: Vec<u8> = GROUPS.iter().flat_map(|(_, r)| r.iter()).flat_map(|&(a, b)| a..=b).collect();
        all.sort();
        assert_eq!(all, (1..=params::MOD_DESTINATION_MAX).collect::<Vec<_>>());
    }

    #[test]
    fn connecting_uses_free_routings_and_stops_at_eight() {
        let mut program = Program::init();
        let mut changes = Vec::new();
        let mut ed = Ed { p: &mut program, changes: &mut changes };
        // A half-set routing, as the Synth page can leave behind.
        ed.set(P::MOD_MATRIX + 3, 6);
        ed.set(P::MOD_MATRIX + 5, 200);
        assert!(connect(&mut ed, 6, 17));
        assert_eq!((routing(&ed, 1).destination, routing(&ed, 1).depth), (17, 72));
        for d in 1..=7 {
            assert!(connect(&mut ed, 2, d));
        }
        assert_eq!(used(&ed).len(), 8);
        assert!(!connect(&mut ed, 3, 17));
        assert!(connect(&mut ed, 6, 17), "an existing routing is not doubled");
        disconnect(&mut ed, 1);
        assert_eq!(used(&ed).len(), 7);
    }

    #[test]
    fn a_routing_can_be_given_another_number_from_its_list() {
        let mut program = Program::init();
        for (i, byte) in [6, 17, 200, 2, 1, 90].into_iter().enumerate() {
            program.set(P::MOD_MATRIX + i, byte);
        }
        let mut window = Window { ctx: egui::Context::default(), program };
        let slot = |window: &Window, n: usize| -> [u8; 3] { std::array::from_fn(|i| window.program.get(P::MOD_MATRIX + n * 3 + i)) };
        let pick = |window: &mut Window, from: usize, entry: &str| {
            // The number sits above the knob.
            let number = window.at(knob_id(from)) - egui::vec2(0.0, 28.0);
            window.click(number);
            window.frame(Vec::new());
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1200.0, 800.0))),
                ..Default::default()
            };
            let mut changes = Vec::new();
            let program = &mut window.program;
            let output = window.ctx.run_ui(input, |ui| show(ui, &mut Ed { p: program, changes: &mut changes }, None));
            let at = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.text().starts_with(entry) => Some(t.pos + t.galley.size() * 0.5),
                    _ => None,
                })
                .expect("entry");
            window.click(at);
        };
        // Onto a free number, then onto one in use.
        pick(&mut window, 0, "5   free");
        assert_eq!((slot(&window, 0), slot(&window, 4)), ([0, 0, 128], [6, 17, 200]));
        pick(&mut window, 4, "2   ");
        assert_eq!((slot(&window, 1), slot(&window, 4)), ([6, 17, 200], [2, 1, 90]));
    }

    #[test]
    fn knobs_do_not_overlap_each_other_or_the_blocks() {
        let canvas = Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 760.0));
        let block = Rect::from_min_size(Pos2::new(330.0, 300.0), NODE);
        let knobs = spread(&[Pos2::new(400.0, 316.0); 8], &[block], canvas);
        for (i, a) in knobs.iter().enumerate() {
            assert!(canvas.contains(*a) && !block.contains(*a));
            for b in &knobs[i + 1..] {
                assert!((a.y - b.y).abs() >= KNOB_SPACE, "{knobs:?}");
            }
        }
    }

    #[test]
    fn a_preset_is_laid_out_in_two_untangled_columns() {
        let r = |slot, source, destination| Routing { slot, source, destination, depth: 0 };
        // Listed so that taking them in order would cross the wires.
        let routings = [r(0, 6, 17), r(1, 2, 18), r(2, 6, 1), r(3, 2, 9), r(4, 12, 0)];
        let blocks = auto_layout(&routings);
        assert_eq!(blocks.len(), 7);
        let y = |end| blocks[&end].y;
        for d in [17, 1] {
            for other in [18, 9] {
                assert_eq!(y(End::Source(6)) < y(End::Source(2)), y(End::Destination(d)) < y(End::Destination(other)));
            }
        }
        for (a, at) in &blocks {
            for (b, other) in &blocks {
                assert!(a == b || (at.x - other.x).abs() > 0.5 || (at.y - other.y).abs() > 0.1);
            }
        }
    }

    #[test]
    fn rerouting_on_the_synth_leaves_no_unused_blocks() {
        let mut window = Window { ctx: egui::Context::default(), program: Program::init() };
        let set = |window: &mut Window, source, destination| {
            window.program.set(P::MOD_MATRIX, source);
            window.program.set(P::MOD_MATRIX + 1, destination);
            window.frame(Vec::new());
            window.frame(Vec::new());
        };
        let shown = |window: &Window, end| window.ctx.read_response(node_id(end)).is_some();
        set(&mut window, 6, 17);
        set(&mut window, 2, 17);
        assert!(shown(&window, End::Source(2)) && !shown(&window, End::Source(6)));
        set(&mut window, 2, 18);
        assert!(shown(&window, End::Destination(18)) && !shown(&window, End::Destination(17)));
        set(&mut window, 0, 0);
        assert!(!shown(&window, End::Source(2)) && !shown(&window, End::Destination(18)));
    }

    struct Window {
        ctx: egui::Context,
        program: Program,
    }

    impl Window {
        fn frame(&mut self, events: Vec<Event>) {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1200.0, 800.0))),
                events,
                ..Default::default()
            };
            let mut changes = Vec::new();
            let program = &mut self.program;
            let _ = self.ctx.run_ui(input, |ui| show(ui, &mut Ed { p: program, changes: &mut changes }, None));
        }

        fn at(&mut self, id: Id) -> Pos2 {
            // Positions are read one frame behind.
            self.frame(Vec::new());
            self.frame(Vec::new());
            self.ctx.read_response(id).expect("on screen").rect.center()
        }

        fn button(&mut self, pos: Pos2, pressed: bool) {
            let button = PointerButton::Primary;
            self.frame(vec![Event::PointerButton { pos, button, pressed, modifiers: Default::default() }]);
        }

        fn drag(&mut self, from: Pos2, to: Pos2) {
            self.frame(vec![Event::PointerMoved(from)]);
            self.button(from, true);
            self.frame(vec![Event::PointerMoved(from + (to - from) * 0.5)]);
            self.frame(vec![Event::PointerMoved(to)]);
            self.button(to, false);
        }

        fn click(&mut self, at: Pos2) {
            self.frame(vec![Event::PointerMoved(at)]);
            self.button(at, true);
            self.button(at, false);
        }

        fn matrix(&self) -> [u8; 3] {
            std::array::from_fn(|i| self.program.get(P::MOD_MATRIX + i))
        }
    }

    #[test]
    fn blocks_can_be_placed_wired_moved_and_removed_with_the_mouse() {
        let mut window = Window { ctx: egui::Context::default(), program: Program::init() };
        window.frame(Vec::new());
        let (source, destination) = (End::Source(6), End::Destination(17));

        // LFO 1 and VCF Freq out of the toolboxes, the latter from a closed section.
        let tool = window.at(tool_id(source));
        window.drag(tool, Pos2::new(350.0, 300.0));
        let header = window.at(group_id(3));
        window.click(header);
        let tool = window.at(tool_id(destination));
        window.drag(tool, Pos2::new(800.0, 450.0));
        assert_eq!(window.matrix(), [0, 0, 128]);

        let (from, to) = (window.at(dot_id(source)), window.at(node_id(destination)));
        window.drag(from, to);
        assert_eq!(window.matrix(), [6, 17, 128]);

        let knob = window.at(knob_id(0));
        window.drag(knob, knob - egui::vec2(0.0, 50.0));
        assert!(window.matrix()[2] > 150, "depth {}", window.matrix()[2]);

        let before = window.at(node_id(source));
        window.drag(before, before + egui::vec2(60.0, -80.0));
        let after = window.at(node_id(source));
        assert!((after - before - egui::vec2(60.0, -80.0)).length() < 30.0, "{before:?} {after:?}");

        let cross = window.at(knob_id(0)) + egui::vec2(28.0, 0.0);
        window.click(cross);
        assert_eq!(window.matrix(), [0, 0, 128]);

        // Removing a wired block takes its routing with it.
        let (from, to) = (window.at(dot_id(destination)), window.at(node_id(source)));
        window.drag(from, to);
        assert_eq!(window.matrix()[..2], [6, 17]);
        let cross = window.at(remove_id(source));
        window.click(cross);
        assert_eq!(window.matrix(), [0, 0, 128]);
        window.frame(Vec::new());
        window.frame(Vec::new());
        assert!(window.ctx.read_response(node_id(source)).is_none());
    }
}