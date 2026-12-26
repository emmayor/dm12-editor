//! The appearance, controller and audio choices, saved next to the executable.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::PathBuf;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// Names of the MIDI inputs that play the synth.
    pub controllers: BTreeSet<String>,
    /// The only MIDI channel (1-16) heard from the controllers; `None` is any.
    pub controller_channel: Option<u8>,
    /// Chord notes lit on the keyboard: 0 none, 1 chord, 2 poly chord.
    pub chord_view: u8,
    pub audio_input: Option<String>,
    /// `None` follows the system's default output.
    pub audio_output: Option<String>,
    /// Input channels heard on the left and right, counted from 0.
    pub left: u16,
    pub right: u16,
    pub volume: f32,
    pub monitor: bool,
    pub theme: crate::theme::Theme,
    pub fonts: crate::fonts::Fonts,
    /// Show the effects as a list of parameters instead of the signal chain.
    pub fx_list: bool,
    /// Note lengths and times share one knob, as on the synth, with no SYNC buttons.
    pub fx_one_knob: bool,
    /// The effect menus are grouped by type instead of in the synth's order.
    pub fx_by_type: bool,
    /// The keyboard along the bottom is put away.
    pub hide_keyboard: bool,
    /// Look for a newer release on GitHub when the app starts.
    pub check_updates: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            controllers: BTreeSet::new(),
            controller_channel: None,
            chord_view: 0,
            audio_input: None,
            audio_output: None,
            left: 0,
            right: 1,
            volume: 1.0,
            monitor: false,
            theme: Default::default(),
            fonts: Default::default(),
            fx_list: false,
            fx_one_knob: false,
            fx_by_type: false,
            hide_keyboard: false,
            check_updates: true,
        }
    }
}

fn path() -> PathBuf {
    crate::library::data_dir().join("dm12-prefs.json")
}

impl Prefs {
    pub fn load() -> Self {
        std::fs::read(path()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        std::fs::write(path(), serde_json::to_vec_pretty(self)?)
    }
}
