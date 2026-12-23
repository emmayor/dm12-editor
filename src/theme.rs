//! Color themes. Black and white follow the hardware; Classic is the original grey and orange.

use eframe::egui::{self, Color32, Stroke};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Theme {
    #[default]
    Black,
    White,
    Classic,
}

pub const THEMES: [(Theme, &str); 3] = [(Theme::Black, "Black"), (Theme::White, "White"), (Theme::Classic, "Classic")];

pub struct Palette {
    dark: bool,
    pub bg: Color32,
    pub card: Color32,
    pub border: Color32,
    /// Fader slots, graphs and other wells.
    pub track: Color32,
    /// Behind controls that are a real fader on the synth, and the slot drawn on it.
    pub plate: Color32,
    pub plate_track: Color32,
    pub hover: Color32,
    pub text: Color32,
    pub weak: Color32,
    /// Unlit LEDs and disabled steps.
    pub dim: Color32,
    pub knob: Color32,
    pub knob_hot: Color32,
    pub accent: Color32,
    /// Text on an accent fill.
    pub on_accent: Color32,
    pub warn: Color32,
    pub wave: Color32,
}

const fn gray(v: u8) -> Color32 {
    Color32::from_rgb(v, v, v)
}

const ORANGE: Color32 = Color32::from_rgb(255, 150, 60);

static PALETTES: [Palette; 3] = [
    Palette {
        dark: true,
        bg: gray(0),
        card: gray(9),
        border: gray(72),
        track: gray(30),
        plate: gray(46),
        plate_track: gray(12),
        hover: gray(38),
        text: gray(255),
        weak: gray(165),
        dim: gray(58),
        knob: gray(215),
        knob_hot: gray(255),
        accent: gray(255),
        on_accent: gray(0),
        warn: ORANGE,
        wave: gray(255),
    },
    Palette {
        dark: false,
        bg: gray(255),
        card: gray(250),
        border: gray(175),
        track: gray(228),
        plate: gray(234),
        plate_track: gray(208),
        hover: gray(232),
        text: gray(0),
        weak: gray(85),
        dim: gray(195),
        knob: gray(60),
        knob_hot: gray(0),
        accent: gray(0),
        on_accent: gray(255),
        warn: Color32::from_rgb(190, 85, 0),
        wave: gray(0),
    },
    Palette {
        dark: true,
        bg: gray(27),
        card: gray(33),
        border: gray(60),
        track: gray(20),
        plate: gray(54),
        plate_track: gray(20),
        hover: gray(50),
        text: gray(230),
        weak: gray(145),
        dim: gray(62),
        knob: gray(185),
        knob_hot: gray(245),
        accent: ORANGE,
        on_accent: gray(255),
        warn: ORANGE,
        wave: Color32::from_rgb(250, 200, 70),
    },
];

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn pal() -> &'static Palette {
    &PALETTES[CURRENT.load(Ordering::Relaxed) as usize % PALETTES.len()]
}

pub fn apply(ctx: &egui::Context, theme: Theme) {
    CURRENT.store(theme as u8, Ordering::Relaxed);
    let p = pal();
    ctx.set_theme(if p.dark { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.all_styles_mut(|style| {
        let mut v = if p.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        v.panel_fill = p.bg;
        v.window_fill = p.card;
        v.extreme_bg_color = p.track;
        v.faint_bg_color = p.card;
        v.weak_text_color = Some(p.weak);
        let w = &mut v.widgets;
        for widget in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            widget.fg_stroke.color = p.text;
        }
        w.noninteractive.bg_stroke.color = p.border;
        w.inactive.bg_fill = p.dim;
        w.inactive.weak_bg_fill = p.hover;
        w.hovered.bg_fill = p.dim;
        w.hovered.weak_bg_fill = p.dim;
        w.hovered.bg_stroke = Stroke::new(1.0, p.weak);
        w.open.weak_bg_fill = p.hover;
        if theme == Theme::Classic {
            v.selection.bg_fill = ORANGE.gamma_multiply(0.45);
        } else {
            v.selection.bg_fill = p.accent;
            v.selection.stroke.color = p.on_accent;
        }
        style.visuals = v;
    });
}
