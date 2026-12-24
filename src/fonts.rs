//! The fonts for titles, the interface and readouts. The files are in `assets/fonts`, with
//! their licenses.

use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontTweak, TextStyle};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// What a font is used for.
#[derive(Clone, Copy, PartialEq)]
pub enum Role {
    Title,
    Interface,
    Readout,
}

pub struct Font {
    pub name: &'static str,
    pub note: &'static str,
    /// `None` is one of egui's own.
    file: Option<&'static [u8]>,
    /// Evens out how large the fonts look at the same size.
    scale: f32,
}

macro_rules! font {
    ($name:literal, $note:literal, $file:literal, $scale:literal) => {
        Font {
            name: $name,
            note: $note,
            file: Some(include_bytes!(concat!("../assets/fonts/", $file, ".ttf"))),
            scale: $scale,
        }
    };
}

/// egui's proportional and monospace fonts.
pub const UBUNTU: &str = "Ubuntu Light";
pub const HACK: &str = "Hack";

pub static FONTS: [Font; 16] = [
    Font { name: UBUNTU, note: "The original look", file: None, scale: 1.0 },
    font!("Inter", "Clean and neutral", "Inter", 0.96),
    font!("IBM Plex Sans", "Technical, slightly squared", "IBMPlexSans", 0.96),
    font!("Barlow", "Equipment panel lettering", "Barlow", 1.0),
    font!("Barlow Semi Condensed", "Panel lettering, fits tight labels", "BarlowSemiCondensed", 1.02),
    font!("Roboto Condensed", "Narrow and plain", "RobotoCondensed", 1.0),
    font!("Source Sans 3", "Soft and open", "SourceSans3", 1.05),
    font!("Atkinson Hyperlegible", "Easiest to read", "AtkinsonHyperlegible", 0.98),
    font!("Rajdhani", "Squared, synth-like", "Rajdhani", 1.08),
    font!("Michroma", "Wide, retro-futurist", "Michroma", 0.8),
    font!("Orbitron", "Geometric sci-fi", "Orbitron", 0.88),
    Font { name: HACK, note: "The original readouts", file: None, scale: 1.0 },
    font!("JetBrains Mono", "Very legible digits", "JetBrainsMono", 0.95),
    font!("IBM Plex Mono", "Pairs with IBM Plex Sans", "IBMPlexMono", 0.95),
    font!("Share Tech Mono", "Instrument display", "ShareTechMono", 1.0),
    font!("VT323", "Old pixel LCD", "VT323", 1.2),
];

/// The chosen fonts, by name.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fonts {
    pub title: String,
    pub interface: String,
    pub readout: String,
}

impl Default for Fonts {
    fn default() -> Self {
        Self { title: "Inter".into(), interface: "Barlow".into(), readout: HACK.into() }
    }
}

impl Fonts {
    pub fn get_mut(&mut self, role: Role) -> &mut String {
        match role {
            Role::Title => &mut self.title,
            Role::Interface => &mut self.interface,
            Role::Readout => &mut self.readout,
        }
    }
}

static INSTALLED: AtomicBool = AtomicBool::new(false);

/// The family titles are written in.
pub fn title() -> FontFamily {
    // Only tests draw without the fonts set up, and egui does not know the name there.
    match INSTALLED.load(Ordering::Relaxed) {
        true => FontFamily::Name("title".into()),
        false => FontFamily::Proportional,
    }
}

/// The family showing one particular font, for the lists to choose from.
pub fn family(name: &'static str) -> FontFamily {
    FontFamily::Name(name.into())
}

fn definitions(chosen: &Fonts) -> FontDefinitions {
    let mut defs = FontDefinitions::default();
    // egui's own chains, which end in the symbol and emoji fonts.
    let proportional = defs.families[&FontFamily::Proportional].clone();
    let monospace = defs.families[&FontFamily::Monospace].clone();
    for font in &FONTS {
        if let Some(file) = font.file {
            // Variable fonts are pinned to their regular weight.
            let tweak = FontTweak {
                scale: font.scale,
                coords: egui::epaint::text::VariationCoords::new([(b"wght", 400.0)]),
                ..Default::default()
            };
            defs.font_data.insert(font.name.to_owned(), Arc::new(FontData::from_static(file).tweak(tweak)));
        }
    }
    // A chosen font comes first, and whatever it lacks falls back to egui's.
    let chain = |name: &str, fallback: &[String]| {
        let own = FONTS.iter().find(|f| f.name == name && f.file.is_some());
        own.map(|f| f.name.to_owned()).into_iter().chain(fallback.iter().cloned()).collect::<Vec<_>>()
    };
    for font in &FONTS {
        let fallback = if font.name == HACK { &monospace } else { &proportional };
        defs.families.insert(family(font.name), chain(font.name, fallback));
    }
    let readout = chain(&chosen.readout, if chosen.readout == UBUNTU { &proportional } else { &monospace });
    defs.families.insert(FontFamily::Monospace, readout);
    let pick = |name: &str| chain(name, if name == HACK { &monospace } else { &proportional });
    defs.families.insert(FontFamily::Proportional, pick(&chosen.interface));
    defs.families.insert(FontFamily::Name("title".into()), pick(&chosen.title));
    defs
}

/// Puts the chosen fonts to use, from the next frame on.
pub fn apply(ctx: &egui::Context, chosen: &Fonts) {
    ctx.set_fonts(definitions(chosen));
    INSTALLED.store(true, Ordering::Relaxed);
    ctx.all_styles_mut(|style| {
        // The numbers in sliders and drag boxes are readouts too.
        style.drag_value_text_style = TextStyle::Monospace;
        // Small is the grey text of hints and labels.
        for (kind, size) in [(TextStyle::Monospace, 13.0), (TextStyle::Small, 12.0)] {
            if let Some(font) = style.text_styles.get_mut(&kind) {
                font.size = size;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_font_loads_and_draws_digits() {
        let ctx = egui::Context::default();
        ctx.set_fonts(definitions(&Fonts::default()));
        let _ = ctx.run_ui(Default::default(), |ui| {
            for font in &FONTS {
                let id = egui::FontId::new(14.0, family(font.name));
                let galley = ui.painter().layout_no_wrap("Rate 1/64".into(), id, egui::Color32::WHITE);
                assert!(galley.size().x > 20.0, "{}", font.name);
            }
        });
    }

    #[test]
    fn the_chosen_font_leads_its_family() {
        let chosen = Fonts { title: "Orbitron".into(), interface: "Inter".into(), readout: "VT323".into() };
        let defs = definitions(&chosen);
        assert_eq!(defs.families[&FontFamily::Proportional][0], "Inter");
        assert_eq!(defs.families[&FontFamily::Monospace][0], "VT323");
        assert_eq!(defs.families[&FontFamily::Name("title".into())][0], "Orbitron");
        // A name that is no longer offered falls back to the original.
        let gone = Fonts { interface: "Comic".into(), ..chosen };
        assert_eq!(definitions(&gone).families[&FontFamily::Proportional], FontDefinitions::default().families[&FontFamily::Proportional]);
    }
}
