//! Program data offsets (identical to the NRPN numbers) and value names.

/// Offsets referred to by name. Others appear directly in the UI, next to their label.
pub struct P;

impl P {
    pub const MOD_MATRIX: usize = 93;
    pub const SEQ_ON: usize = 117;
    pub const SEQ_CLOCK: usize = 118;
    pub const SEQ_LENGTH: usize = 119;
    pub const SEQ_SWING: usize = 120;
    pub const SEQ_KEY_LOOP: usize = 121;
    pub const SEQ_SLEW: usize = 122;
    pub const SEQ_STEPS: usize = 123;
    pub const ARP_ON: usize = 155;
    pub const FX_ROUTING: usize = 165;
    pub const FX_TYPE: [usize; 4] = [166, 179, 192, 205];
    pub const FX_GAIN: usize = 218;
    pub const FX_MODE: usize = 222;
    pub const NAME: usize = 223;
    pub const CATEGORY: usize = 240;
    pub const TRANSPOSE: usize = 241;
}

pub const NAME_LEN: usize = 16;

/// Pitch bend depths are stored as signed semitones but sent over NRPN offset by 24.
pub fn to_nrpn(offset: usize, stored: u8) -> u16 {
    match offset {
        36 | 37 => (stored as i8 as i16 + 24).clamp(0, 48) as u16,
        _ => stored as u16,
    }
}

pub fn from_nrpn(offset: usize, value: u16) -> u8 {
    match offset {
        36 | 37 => (value.min(48) as i16 - 24) as i8 as u8,
        _ => value.min(255) as u8,
    }
}

/// Non-zero values of the default program.
pub const INIT: &[(usize, u8)] = &[
    (0, 100), (7, 100), (14, 1), (15, 1), (19, 1), (27, 128), (36, 2), (37, 2), (39, 255),
    (55, 255), (64, 255), (73, 255), (80, 255), (83, 128), (84, 2), (91, 128),
    (119, 14), (120, 0), (157, 100), (158, 9), (160, 128), (164, 0),
    (218, 100), (219, 100), (220, 100), (221, 100), (241, 128),
    (42, 0), (50, 1), (22, 0), (32, 0),
];

pub const LFO_SHAPES: [&str; 7] = ["Sine", "Triangle", "Square", "Ramp Up", "Ramp Down", "S&H", "S&Glide"];
pub const RANGES: [&str; 3] = ["16'", "8'", "4'"];
pub const PWM_SOURCES: [&str; 6] = ["Manual", "LFO 1", "LFO 2", "VCA Env", "VCF Env", "Mod Env"];
pub const PITCH_SOURCES: [&str; 7] = ["LFO 1", "LFO 2", "VCA Env", "VCF Env", "Mod Env", "LFO 1 Uni", "LFO 2 Uni"];
pub const PITCH_MOD_MODE: [&str; 2] = ["OSC 1+2", "OSC 1 only"];
pub const PORTA_MODES: [&str; 14] = [
    "Normal", "Fingered", "Fixed Rate", "Fixed Rate Fing.", "Exponential", "Exponential Fing.",
    "Fixed +2", "Fixed -2", "Fixed +5", "Fixed -5", "Fixed +12", "Fixed -12", "Fixed +24", "Fixed -24",
];
pub const ENV_TRIGGERS: [&str; 5] = ["Key", "LFO 1", "LFO 2", "Loop", "Seq Step"];
pub const PRIORITY: [&str; 3] = ["Lowest", "Highest", "Last"];
pub const POLYPHONY: [&str; 13] = [
    "Poly", "Unison 2", "Unison 3", "Unison 4", "Unison 6", "Unison 12", "Mono", "Mono 2",
    "Mono 3", "Mono 4", "Mono 6", "Poly 6", "Poly 8",
];
pub const TRIGGER_MODES: [&str; 4] = ["Mono", "Re-Trigger", "Legato", "One-Shot"];
pub const ARP_CLOCKS: [&str; 13] = [
    "1/2", "3/8", "1/3", "1/4", "3/16", "1/6", "1/8", "3/32", "1/12", "1/16", "1/24", "1/32", "1/48",
];
/// The control sequencer uses a different list from the arpeggiator.
pub const SEQ_CLOCKS: [&str; 16] = [
    "4", "3", "2", "1", "1/2", "3/8", "1/3", "1/4", "3/16", "1/6", "1/8", "3/32", "1/12", "1/16",
    "3/64", "1/24",
];
pub const KEY_LOOP: [&str; 3] = ["Loop On", "Key Sync On", "Loop & Key Sync"];
pub const ARP_MODES: [&str; 11] = [
    "Up", "Down", "Up & Down", "Up Inv", "Down Inv", "Up & Down Inv", "Up Alt", "Down Alt",
    "Random", "As Played", "Chord",
];
pub const FX_ROUTINGS: [&str; 10] = [
    "1: Serial 1-2-3-4",
    "2: Parallel 1/2, then 3, 4",
    "3: Parallel 1/2, parallel 3/4",
    "4: Parallel 1/2/3/4",
    "5: Parallel 1/2/3, then 4",
    "6: Serial 1-2, parallel 3/4",
    "7: Serial 1, parallel 2/3/4",
    "8: Parallel (serial 1-2-3)/4",
    "9: Serial 3-4, feedback 4(1-2)",
    "10: Serial 4, feedback 4(1-2-3)",
];
pub const FX_MODES: [&str; 3] = ["Insert", "Send", "Bypass"];

/// Order as shown by the Behringer app on firmware 1.1.2, which differs from the manual's table.
pub const MOD_SOURCES: [&str; 25] = [
    "None", "Pitch Bend", "Mod Wheel", "Foot Ctrl", "Breath Ctrl", "Pressure", "LFO 1", "LFO 2",
    "Env 1 (VCA)", "Env 2 (VCF)", "Env 3 (Mod)", "Note Number", "Note Velocity", "Ctrl Seq",
    "LFO 1 Uni", "LFO 2 Uni", "LFO 1 Fade", "LFO 2 Fade", "Note Off Vel", "Voice Num",
    "CC X (115)", "CC Y (116)", "CC Z (117)", "Uni Voice", "Expression",
];

const DESTINATIONS: [&str; 78] = [
    "None", "LFO1 Rate", "LFO1 Delay", "LFO1 Slew", "LFO1 Shape", "LFO2 Rate", "LFO2 Delay",
    "LFO2 Slew", "LFO2 Shape", "OSC1+2 Pitch", "OSC1 Pitch", "OSC2 Pitch", "OSC1 PM Depth",
    "PWM Depth", "Tone Mod Depth", "OSC2 PM Depth", "Porta Time", "VCF Freq", "VCF Res",
    "VCF Env", "VCF LFO", "Env Rates", "All Attack", "All Decay", "All Sustain", "All Release",
    "Env1 Rates", "Env2 Rates", "Env3 Rates", "Env1 Curves", "Env2 Curves", "Env3 Curves",
    "Env1 Attack", "Env1 Decay", "Env1 Sustain", "Env1 Release", "Env1 Att Curve",
    "Env1 Dec Curve", "Env1 Sus Curve", "Env1 Rel Curve", "Env2 Attack", "Env2 Decay",
    "Env2 Sustain", "Env2 Release", "Env2 Att Curve", "Env2 Dec Curve", "Env2 Sus Curve",
    "Env2 Rel Curve", "Env3 Attack", "Env3 Decay", "Env3 Sustain", "Env3 Release",
    "Env3 Att Curve", "Env3 Dec Curve", "Env3 Sus Curve", "Env3 Rel Curve", "VCA All",
    "VCA Active", "VCA Env Depth", "Pan Spread", "VCA Pan", "OSC2 Level", "Noise Level",
    "HPF Freq", "Unison Detune", "OSC Drift", "Param Drift", "Drift Rate", "Arp Gate",
    "Seq Slew", "Mod 1 Depth", "Mod 2 Depth", "Mod 3 Depth", "Mod 4 Depth", "Mod 5 Depth",
    "Mod 6 Depth", "Mod 7 Depth", "Mod 8 Depth",
];
pub const MOD_DESTINATION_MAX: u8 = 132;

/// Whether the synth accepts `d` as a routing's destination with these effects loaded.
pub fn is_destination(d: u8, fx_types: [u8; 4]) -> bool {
    !(78..=125).contains(&d) || {
        let (slot, i) = ((d - 78) as usize / 12, (d - 78) as usize % 12);
        crate::fx::is_destination(fx_types[slot], i)
    }
}

/// After the fixed list come the 12 parameters of each effect slot (78-125), the slot levels
/// (126-129) and the fine pitches (130-132). `fx_types` names the parameters.
pub fn destination_name(d: u8, fx_types: [u8; 4]) -> String {
    match d {
        0..=77 => DESTINATIONS[d as usize].to_string(),
        78..=125 => {
            let (slot, i) = ((d - 78) as usize / 12, (d - 78) as usize % 12);
            let label = crate::fx::EFFECTS
                .get(fx_types[slot] as usize)
                .and_then(|e| e.params.get(i))
                .and_then(|spec| spec.split(';').next());
            match label {
                Some(label) => format!("FX{} {label}", slot + 1),
                None => format!("FX{} Param {}", slot + 1, i + 1),
            }
        }
        126..=129 => format!("FX{} Level", d - 125),
        130 => "OSC1+2 Fine".into(),
        131 => "OSC1 Fine".into(),
        132 => "OSC2 Fine".into(),
        _ => format!("#{d}"),
    }
}
