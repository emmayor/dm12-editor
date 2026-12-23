//! Modulation on the controls themselves: a right-click menu that routes a source to a control,
//! and outlines in the routing's color showing how far it moves it.

use crate::help::Help;
use crate::mod_page::{connect, disconnect, COLORS};
use crate::params::{self, P};
use crate::widgets::Ed;
use eframe::egui::{self, Color32, Painter, Popup, PopupCloseBehavior, Pos2, Rect, Response, Stroke, StrokeKind, Ui, Vec2};

/// Sources that swing to both sides of the control: pitch bend, the LFOs, note number and the
/// control sequencer. The others only push it one way.
const BIPOLAR: [u8; 5] = [1, 6, 7, 11, 13];

/// Controls that are destinations, by offset, with the synth's name for each. The effects and the
/// routing depths are worked out in `destination_of`.
const PANEL: &[(usize, &str)] = &[
    (0, "LFO1 Rate"), (1, "LFO1 Delay"), (2, "LFO1 Shape"), (6, "LFO1 Slew"),
    (7, "LFO2 Rate"), (8, "LFO2 Delay"), (9, "LFO2 Shape"), (13, "LFO2 Slew"),
    (21, "OSC1 PM Depth"), (25, "PWM Depth"), (26, "OSC2 Level"), (27, "OSC2 Pitch"),
    (28, "Tone Mod Depth"), (29, "OSC2 PM Depth"), (33, "Noise Level"), (34, "Porta Time"),
    (39, "VCF Freq"), (40, "HPF Freq"), (41, "VCF Res"), (42, "VCF Env"), (45, "VCF LFO"),
    (53, "Env1 Attack"), (54, "Env1 Decay"), (55, "Env1 Sustain"), (56, "Env1 Release"),
    (57, "Env1 Att Curve"), (58, "Env1 Dec Curve"), (59, "Env1 Sus Curve"), (60, "Env1 Rel Curve"),
    (62, "Env2 Attack"), (63, "Env2 Decay"), (64, "Env2 Sustain"), (65, "Env2 Release"),
    (66, "Env2 Att Curve"), (67, "Env2 Dec Curve"), (68, "Env2 Sus Curve"), (69, "Env2 Rel Curve"),
    (71, "Env3 Attack"), (72, "Env3 Decay"), (73, "Env3 Sustain"), (74, "Env3 Release"),
    (75, "Env3 Att Curve"), (76, "Env3 Dec Curve"), (77, "Env3 Sus Curve"), (78, "Env3 Rel Curve"),
    (80, "VCA All"), (81, "VCA Env Depth"), (83, "Pan Spread"), (87, "Unison Detune"),
    (88, "OSC Drift"), (89, "Param Drift"), (90, "Drift Rate"), (P::SEQ_SLEW, "Seq Slew"),
    (160, "Arp Gate"),
];

/// The modulation destination that moves the control at `offset`, if the synth has one.
pub fn destination_of(offset: usize) -> Option<u8> {
    let named = |name: &str| {
        (0..=params::MOD_DESTINATION_MAX).find(|&d| params::destination_name(d, [0; 4]) == name)
    };
    for (slot, &kind) in P::FX_TYPE.iter().enumerate() {
        if (kind + 1..=kind + 12).contains(&offset) {
            return Some((78 + slot * 12 + offset - kind - 1) as u8);
        }
    }
    if (P::FX_GAIN..P::FX_GAIN + 4).contains(&offset) {
        return Some((126 + offset - P::FX_GAIN) as u8);
    }
    let depth = offset.checked_sub(P::MOD_MATRIX + 2).filter(|d| d % 3 == 0 && d / 3 < 8);
    if let Some(d) = depth {
        return named(&format!("Mod {} Depth", d / 3 + 1));
    }
    PANEL.iter().find(|(o, _)| *o == offset).and_then(|(_, name)| named(name))
}

/// One routing that moves a control.
#[derive(Clone, Copy)]
pub struct Route {
    slot: usize,
    source: u8,
    /// -128 to 127.
    depth: i16,
}

impl Route {
    fn color(self) -> Color32 {
        let (r, g, b) = COLORS[self.slot];
        Color32::from_rgb(r, g, b)
    }
}

fn routes(ed: &Ed, destination: u8) -> Vec<Route> {
    (0..8)
        .filter_map(|slot| {
            let base = P::MOD_MATRIX + slot * 3;
            let source = ed.get(base);
            (source != 0 && ed.get(base + 1) == destination)
                .then(|| Route { slot, source, depth: ed.get(base + 2) as i16 - 128 })
        })
        .collect()
}

/// A right button held on a control opens its menu, and must not move it.
pub fn holding_right(ui: &Ui) -> bool {
    ui.input(|i| i.pointer.secondary_down() || i.pointer.secondary_released())
}

/// Gives a control its right-click menu and returns the routings that move it.
pub fn menu(ed: &mut Ed, response: &Response, offset: usize) -> Vec<Route> {
    let Some(destination) = destination_of(offset) else { return Vec::new() };
    let fx_types = P::FX_TYPE.map(|o| ed.get(o));
    if !params::is_destination(destination, fx_types) {
        Popup::context_menu(response).show(|ui| {
            ui.weak("The synth can't modulate this parameter");
        });
        return Vec::new();
    }
    // It stays open after a source is picked, so that the depth can be set right away.
    Popup::context_menu(response).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_min_width(220.0);
        ui.strong(params::destination_name(destination, fx_types));
        for route in routes(ed, destination) {
            ui.horizontal(|ui| {
                let name = params::MOD_SOURCES[route.source.min(24) as usize];
                ui.colored_label(route.color(), format!("{}  {name}", route.slot + 1));
                if ui.small_button("\u{d7}").help("Remove this routing.").clicked() {
                    disconnect(ed, route.slot);
                }
            });
            let mut depth = route.depth;
            let slider = egui::Slider::new(&mut depth, -128..=127).text("depth");
            if ui.add(slider).about(P::MOD_MATRIX + route.slot * 3 + 2).changed() {
                ed.set(P::MOD_MATRIX + route.slot * 3 + 2, (depth + 128) as u8);
            }
        }
        ui.separator();
        let used = routes(ed, destination);
        let full = (0..8).all(|s| ed.get(P::MOD_MATRIX + s * 3) != 0 || ed.get(P::MOD_MATRIX + s * 3 + 1) != 0);
        if full {
            ui.weak("All 8 routings are in use");
        }
        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            for (source, name) in params::MOD_SOURCES.iter().enumerate().skip(1) {
                let on = used.iter().any(|r| r.source == source as u8);
                // A half-set routing can still be completed when the rest are taken.
                let half = (0..8).any(|s| {
                    let base = P::MOD_MATRIX + s * 3;
                    let ends = (ed.get(base), ed.get(base + 1));
                    ends == (source as u8, 0) || ends == (0, destination)
                });
                let button = egui::Button::selectable(on, *name);
                if ui.add_enabled(!on && (!full || half), button).help(format!("Route {name} to this control.")).clicked() {
                    connect(ed, source as u8, destination);
                }
            }
        });
    });
    routes(ed, destination)
}

/// Where a routing takes a control, as fractions of its travel from `low` to `high`. `full` is
/// the whole range of the underlying value, which a depth of 128 covers.
fn span(value: u8, low: u8, high: u8, full: u8, route: Route) -> (f32, f32) {
    let t = |v: f32| ((v - low as f32) / (high.max(low + 1) - low) as f32).clamp(0.0, 1.0);
    let value = value as f32;
    let swing = route.depth as f32 / 128.0 * full as f32;
    let start = if BIPOLAR.contains(&route.source) { value - swing } else { value };
    let (a, b) = (t(start), t(value + swing));
    (a.min(b), a.max(b))
}

/// Outlines a control, one ring inside the other when several routings move it.
pub fn border(painter: &Painter, rect: Rect, routes: &[Route]) {
    for (i, route) in routes.iter().take(3).enumerate() {
        let ring = rect.shrink(i as f32 * 2.0);
        painter.rect_stroke(ring, 5.0, Stroke::new(1.5, route.color()), StrokeKind::Inside);
    }
}

/// Bars beside a vertical track, on alternating sides.
pub fn upright(painter: &Painter, track: Rect, reach: f32, value: u8, range: (u8, u8, u8), routes: &[Route]) {
    for (i, route) in routes.iter().enumerate() {
        let (a, b) = span(value, range.0, range.1, range.2, *route);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let x = track.center().x + side * (reach + (i / 2) as f32 * 3.0);
        let y = |t: f32| track.bottom() - t * track.height();
        painter.line_segment([Pos2::new(x, y(a)), Pos2::new(x, y(b))], Stroke::new(2.5, route.color()));
    }
}

/// Arcs around a knob turning from 135 degrees through three quarters of a circle.
pub fn around(painter: &Painter, center: Pos2, radius: f32, value: u8, range: (u8, u8, u8), routes: &[Route]) {
    let arc = |a: f32, b: f32, r: f32, stroke: Stroke| {
        let points = (0..=24)
            .map(|k| center + Vec2::angled((135.0 + 270.0 * (a + (b - a) * k as f32 / 24.0)).to_radians()) * r)
            .collect();
        painter.add(egui::Shape::line(points, stroke));
    };
    for (i, route) in routes.iter().take(3).enumerate() {
        let (a, b) = span(value, range.0, range.1, range.2, *route);
        let r = radius + i as f32 * 3.0;
        // A faint full turn marks the knob even when the value has no room to move.
        arc(0.0, 1.0, r, Stroke::new(1.0, route.color().gamma_multiply(0.5)));
        arc(a, b, r, Stroke::new(2.5, route.color()));
    }
}

/// The menu, outline and range bars of an egui slider, whose rail starts at its left edge.
pub fn slider(ui: &Ui, ed: &mut Ed, response: &Response, offset: usize, value: u8, range: (u8, u8, u8)) {
    let routes = menu(ed, response, offset);
    if routes.is_empty() {
        return;
    }
    let rect = response.rect;
    let inset = rect.height() / 2.5;
    let rail = (rect.left() + inset, rect.left() + ui.spacing().slider_width - inset);
    border(ui.painter(), rect.expand(2.0), &routes);
    for (i, route) in routes.iter().enumerate() {
        let (a, b) = span(value, range.0, range.1, range.2, *route);
        let x = |t: f32| rail.0 + t * (rail.1 - rail.0);
        let y = rect.bottom() - 1.0 - i as f32 * 3.0;
        ui.painter().line_segment([Pos2::new(x(a), y), Pos2::new(x(b), y)], Stroke::new(2.5, route.color()));
    }
}

/// The menu and outline of a number box or list, where a range can't be drawn.
pub fn boxed(ui: &Ui, ed: &mut Ed, response: &Response, offset: usize) {
    let routes = menu(ed, response, offset);
    border(ui.painter(), response.rect.expand(2.0), &routes);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::Program;

    #[test]
    fn controls_map_to_the_synths_destinations() {
        for &(offset, name) in PANEL {
            let d = destination_of(offset).unwrap_or_else(|| panic!("no destination called {name}"));
            assert_eq!(params::destination_name(d, [0; 4]), name);
        }
        assert_eq!(destination_of(P::MOD_MATRIX + 2 + 3), Some(71));
        assert_eq!(destination_of(P::FX_TYPE[1] + 3), Some(92));
        assert_eq!(destination_of(P::FX_GAIN + 3), Some(129));
        assert_eq!(destination_of(14), None);
    }

    #[test]
    fn the_range_follows_depth_and_the_kind_of_source() {
        let route = |source, depth| Route { slot: 0, source, depth };
        let close = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01;
        // An envelope pushes one way, an LFO both.
        assert!(close(span(51, 0, 255, 255, route(8, 64)), (0.2, 0.7)));
        assert!(close(span(128, 0, 255, 255, route(6, 32)), (0.25, 0.75)));
        assert!(close(span(51, 0, 255, 255, route(8, -64)), (0.0, 0.2)));
    }

    #[test]
    fn a_right_click_opens_the_menu_without_moving_the_fader() {
        let ctx = egui::Context::default();
        let mut program = Program::init();
        let mut changes = Vec::new();
        let at = egui::pos2(20.0, 30.0);
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: Default::default(),
        };
        for events in [vec![], vec![egui::Event::PointerMoved(at)], vec![button(true)], vec![button(false)], vec![], vec![]] {
            let input = egui::RawInput { events, ..Default::default() };
            let _ = ctx.run_ui(input, |ui| {
                let mut ed = Ed { p: &mut program, changes: &mut changes };
                crate::widgets::fader(ui, &mut ed, 39, "Freq", (0, 255), crate::widgets::Show::Raw);
            });
        }
        assert!(changes.is_empty());
        assert!(Popup::is_any_open(&ctx));
    }
}