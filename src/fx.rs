//! The 35 effects, indexed by the type number the synth stores (not the manual's numbering).
//! Raw ranges were read from the hardware; display ranges and scales
//! follow the Behringer app, which rounds differently from manual section 9.3.
//!
//! Parameter spec: "Label;raw_max;min;max;unit" (add ";log" for a logarithmic scale, or
//! and ";size" where the top depends on the Size control before it), or "Label;=A|B|C" for a list of options. A trailing ";sync" marks a time or speed whose first
//! values are note lengths that follow the tempo.

/// The note lengths, stored as 0 to 19 in a synced control. Time or speed starts after them.
pub const NOTES: [&str; 20] = [
    "4 bars", "3 bars", "2 bars", "1 bar", "1/2", "3/8", "1/3", "1/4", "3/16", "1/6",
    "1/8", "3/32", "1/12", "1/16", "3/64", "1/24", "1/32", "3/128", "1/48", "1/64",
];
const FIRST_TIMED: u8 = NOTES.len() as u8;

pub struct Effect {
    pub name: &'static str,
    pub params: &'static [&'static str],
}

pub struct Param {
    pub label: &'static str,
    pub max: u8,
    min_shown: f32,
    max_shown: f32,
    unit: &'static str,
    log: bool,
    /// The control before this one is a Size that sets how far this one reaches.
    pub by_size: bool,
    pub sync: bool,
    pub options: Vec<&'static str>,
}

impl Param {
    pub fn parse(spec: &'static str) -> Self {
        let mut parts = spec.split(';');
        let label = parts.next().unwrap_or("?");
        let second = parts.next().unwrap_or("255");
        let mut p = Param { label, max: 255, min_shown: 0.0, max_shown: 100.0, unit: "", log: false, by_size: false, sync: false, options: Vec::new() };
        if let Some(list) = second.strip_prefix('=') {
            p.options = list.split('|').collect();
            p.max = p.options.len() as u8 - 1;
        } else {
            p.max = second.parse().unwrap_or(255);
            let mut number = || parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
            p.min_shown = number();
            p.max_shown = number();
            p.unit = parts.next().unwrap_or("");
            for flag in parts {
                p.log |= flag == "log";
                p.sync |= flag == "sync";
                p.by_size |= flag == "size";
            }
        }
        p
    }

    /// Sets the top of a control that depends on Size, from the raw Size (0 to 100).
    /// A curve of the Size percentage as shown (1% to 100%), through the decay times read on the
    /// synth: 0.2 s at 1%, 5.2 s at 50.5%, 9.4 s at 68.3% and 19 s at 100%. The exponent eases
    /// off as Size grows: one fixed power can't pass through all four.
    pub fn follow_size(&mut self, size: u8) {
        if self.by_size {
            let percent = 1.0 + 0.99 * size.min(100) as f32;
            let x = percent / 100.0;
            self.max_shown = 0.2 + 18.8 * x.powf(2.116 - 0.352 * x);
        }
    }

    /// For an on/off switch, the raw value that means on.
    pub fn switch(&self) -> Option<u8> {
        match self.options[..] {
            ["Off", "On"] => Some(1),
            ["On", "Off"] => Some(0),
            _ => None,
        }
    }

    /// The raw values one knob covers. A synced control either takes them all, as on the synth,
    /// or only the half (notes, or time) that `raw` is in.
    pub fn range(&self, raw: u8, one_knob: bool) -> (u8, u8) {
        match self.sync && !one_knob {
            false => (0, self.max),
            true if raw < FIRST_TIMED => (0, FIRST_TIMED - 1),
            true => (FIRST_TIMED, self.max),
        }
    }

    pub fn format(&self, raw: u8) -> String {
        if !self.options.is_empty() {
            return self.options.get(raw as usize).map_or_else(|| raw.to_string(), |s| s.to_string());
        }
        if self.sync && raw < FIRST_TIMED {
            return NOTES[raw as usize].to_string();
        }
        let start = if self.sync { FIRST_TIMED } else { 0 };
        let t = ((raw - start) as f32 / (self.max - start).max(1) as f32).min(1.0);
        let v = if self.log && self.min_shown > 0.0 {
            self.min_shown * (self.max_shown / self.min_shown).powf(t)
        } else {
            self.min_shown + (self.max_shown - self.min_shown) * t
        };
        let digits = match v.abs() {
            x if x >= 100.0 => 0,
            x if x >= 10.0 => 1,
            _ => 2,
        };
        match self.unit {
            "Hz" if v >= 1000.0 => format!("{:.2} kHz", v / 1000.0),
            "" => format!("{v:.digits$}"),
            unit => format!("{v:.digits$} {unit}"),
        }
    }
}

macro_rules! fx {
    ($name:literal, $($p:expr),* $(,)?) => {
        Effect { name: $name, params: &[$($p),*] }
    };
}

macro_rules! factor {
    ($label:literal) => {
        concat!($label, ";=1/4|3/8|1/2|2/3|1|4/3|3/2|2|3")
    };
}

macro_rules! switch {
    ($label:literal) => {
        concat!($label, ";=Off|On")
    };
}

pub const EFFECTS: [Effect; 36] = [
    fx!("None",),
    fx!("Hall Reverb", "PreDelay;100;0;200;ms", "Decay;50;0.2;4.9;s;log", "Size;49;2;100;", "Damping;24;1000;20000;Hz;log", "Diffusion;29;0;100;%", "Mix;100;0;100;%", "Lo Cut;50;10;500;Hz;log", "Hi Cut;50;200;20000;Hz;log", "Bass Mult;50;0.5;2;x;log", "Spread;50;0;50;", "Shape;50;0;250;", "Mod Speed;20;0;100;"),
    fx!("Plate Reverb", "PreDelay;100;0;200;ms", "Decay;50;0.5;10;s;log", "Size;49;2;100;", "Damping;24;1000;20000;Hz;log", "Diffusion;29;0;100;%", "Mix;100;0;100;%", "Lo Cut;50;10;500;Hz;log", "Hi Cut;50;200;20000;Hz;log", "Bass Mult;50;0.5;2;x;log", "Xover;50;10;500;Hz;log", "Mod Depth;49;1;50;", "Mod Speed;20;0;100;"),
    fx!("Rich Plate", "PreDelay;100;0;200;ms", "Decay;50;0.3;28.9;s;log", "Size;35;4;39;m", "Damping;24;1000;20000;Hz;log", "Diffusion;25;0;100;%", "Mix;100;0;100;%", "Lo Cut;50;10;500;Hz;log", "Hi Cut;50;200;20000;Hz;log", "Bass Mult;52;0.25;4;x;log", "Spread;50;0;50;", "Attack;50;0;100;", "Spin;20;0;100;%"),
    fx!("Ambience", "PreDelay;100;0;200;ms", "Decay;50;0.2;7.3;s;log", "Size;49;2;100;", "Damping;24;1000;20000;Hz;log", "Diffusion;29;0;100;%", "Mix;100;0;100;%", "Lo Cut;50;10;500;Hz;log", "Hi Cut;50;200;20000;Hz;log", "Mod;50;0;100;%", "Tail Gain;50;0;100;%"),
    fx!("Gated Reverb", "PreDelay;100;0;200;ms", "Decay;50;140;1000;ms", "Attack;30;0;30;", "Density;49;1;50;", "Spread;50;0;100;", "Mix;100;0;100;%", "Lo Cut;50;10;500;Hz;log", "Hi Shelf Freq;50;200;20000;Hz;log", "Hi Shelf Gain;60;-30;0;dB", "Diffusion;29;0;100;%"),
    fx!("Reverse Reverb", "PreDelay;100;0;200;ms", "Decay;50;140;1000;ms;log", "Rise;50;0;50;", "Diffusion;29;0;100;%", "Spread;50;0;100;", "Mix;100;0;100;%", "Lo Cut;50;10;500;Hz;log", "Hi Shelf Freq;50;200;20000;Hz;log", "Hi Shelf Gain;60;-30;0;dB"),
    fx!("Rack Amp", "Preamp;40;0;10;", "Buzz;40;0;10;", "Punch;40;0;10;", "Crunch;40;0;10;", "Drive;40;0;10;", "Level;40;0;10;", "Low;40;0;10;", "High;40;0;10;", switch!("Cabinet")),
    fx!("Mood Filter", "Speed;100;0.05;20;Hz;log;sync", "Depth;50;0;100;%", "Resonance;20;0;100;%", "Base Freq;100;20;15000;Hz;log", "Type;=LP|HP|BP|Notch", "Mix;100;0;100;%", "Wave;=Triangle|Sine|Saw Up|Saw Down|Square|Ramp|Random", "Env Mod;100;-100;100;%", "Attack;50;10;250;ms;log", "Release;50;10;500;ms;log", "Drive;50;0;100;%", "Slope;=2 Pole|4 Pole"),
    fx!("Phaser", "Speed;100;0.05;5;Hz;log;sync", "Depth;50;0;100;%", "Resonance;40;0;80;%", "Base Freq;25;0;50;", "Stages;10;2;12;", "Mix;100;0;100;%", "Wave;20;-50;50;", "LFO Phase;36;0;180;deg", "Env Mod;40;-100;100;%", "Attack;50;10;1000;ms;log", "Hold;50;1;2000;ms;log", "Release;50;10;1000;ms;log"),
    fx!("Chorus", "Speed;100;0.05;5;Hz;log;sync", "Width L;20;0;100;%", "Width R;20;0;100;%", "Delay L;50;0.5;50;ms;log", "Delay R;50;0.5;50;ms;log", "Mix;100;0;100;%", "Lo Cut;50;10;500;Hz;log", "Hi Cut;50;200;20000;Hz;log", "Phase;36;0;180;deg", "Wave;20;0;100;%", "Spread;20;0;100;%"),
    fx!("Flanger", "Speed;100;0.05;5;Hz;log;sync", "Width L;20;0;100;%", "Width R;20;0;100;%", "Delay L;50;0.5;20;ms;log", "Delay R;50;0.5;20;ms;log", "Mix;100;0;100;%", "Lo Cut;50;10;500;Hz;log", "Hi Cut;50;200;20000;Hz;log", "Phase;36;0;180;deg", "Feed Lo Cut;50;10;500;Hz;log", "Feed Hi Cut;50;200;20000;Hz;log", "Feedback;36;-90;90;%"),
    fx!("Mod Delay Reverb", "Time;254;1;1500;ms;sync", "Factor;=1|1/2|2/3|3/2", "Feedback;50;0;100;%", "Feed Hi Cut;50;200;20000;Hz;log", "Depth;20;0;100;%", "Speed;100;0.05;10;Hz;log", "Mode;=Parallel|Serial", "Reverb Type;=Ambience|Club|Hall", "Decay;18;1;10;", "Damping;50;1000;20000;Hz;log", "Balance;40;-100;100;", "Mix;100;0;100;%"),
    fx!("Delay", "Mix;100;0;100;%", "Time;254;1;1500;ms;sync", "Mode;=Stereo|Cross|Mono|Ping Pong", factor!("Factor L"), factor!("Factor R"), "Offset;200;-100;100;ms", "Lo Cut;50;10;500;Hz;log", "Hi Cut;50;200;20000;Hz;log", "Feed Lo Cut;50;10;500;Hz;log", "Feedback L;50;0;100;%", "Feedback R;50;0;100;%", "Feed Hi Cut;50;200;20000;Hz;log"),
    fx!("3-Tap Delay", "Time;254;1;1500;ms;sync", "Gain T;50;0;100;%", "Pan T;40;-100;100;%", "Feedback;50;0;100;%", factor!("Factor A"), "Gain A;50;0;100;%", "Pan A;40;-100;100;%", factor!("Factor B"), "Gain B;50;0;100;%", "Pan B;40;-100;100;%", switch!("X-Feed"), "Mix;100;0;100;%"),
    fx!("4-Tap Delay", "Time;254;1;1500;ms;sync", "Gain;50;0;100;%", "Feedback;50;0;100;%", "Spread;6;0;6;", factor!("Factor A"), "Gain A;50;0;100;%", factor!("Factor B"), "Gain B;50;0;100;%", factor!("Factor C"), "Gain C;50;0;100;%", switch!("X-Feed"), "Mix;100;0;100;%"),
    fx!("Rotary Speaker", "Lo Speed;100;0.1;4;Hz;log", "Hi Speed;100;2;10;Hz;log", "Accel;50;0;100;%", "Distance;50;0;100;%", "Balance;40;-100;100;", "Mix;100;0;100;%", "Motor;=Run|Stop", "Speed;=Slow|Fast"),
    fx!("Chorus-D", switch!("On"), "Mode;=Mono|Stereo", "Mix;100;0;100;%", switch!("Switch 1"), switch!("Switch 2"), switch!("Switch 3"), switch!("Switch 4")),
    fx!("Enhancer", "Out Gain;48;-12;12;dB", "Spread;50;0;100;%", "Bass Gain;50;0;100;%", "Bass Freq;49;1;50;", "Mid Gain;50;0;100;%", "Mid Q;49;1;50;", "Hi Gain;50;0;100;%", "Hi Freq;49;1;50;", switch!("Solo")),
    fx!("Edison", switch!("On"), "In Mode;=Stereo|M/S", "Out Mode;=Stereo|M/S", "St Spread;50;-50;50;", "LMF Spread;50;-50;50;", "Balance;50;-50;50;", "Center Dist;50;-50;50;", "Gain;48;-12;12;dB"),
    fx!("Auto Pan", "Speed;100;0.05;5;Hz;log;sync", "Phase;36;0;180;deg", "Wave;20;-50;50;", "Depth;20;0;100;%", "Env Speed;20;0;100;%", "Env Depth;20;0;100;%", "Attack;50;10;1000;ms;log", "Hold;50;1;2000;ms;log", "Release;50;10;1000;ms;log"),
    fx!("Tel-Ray Delay", "Mix;100;0;100;%", "Delay;100;0;100;%", "Sustain;100;0;100;%", "Wobble;50;0;100;%", "Tone;50;0;100;%"),
    fx!("TC DeepVerb", "Preset;=Ambience|Church|Gate|Hall|Lo Fi|Modulated|Plate|Room|Spring|Tile|Default", "Decay;100;0.1;20;s", "Tone;100;-50;50;%", "PreDelay;200;0;200;ms", "Mix;100;0;100;%"),
    fx!("Flanger Reverb", "Speed;100;0.05;4;Hz;log;sync", "Depth;20;0;100;%", "Delay;50;0.5;20;ms;log", "Phase;36;0;180;deg", "Feedback;36;-90;90;%", "Balance;40;-100;100;", "PreDelay;100;0;200;ms", "Decay;50;0.1;5;s;log", "Size;73;2;100;", "Damping;50;1000;20000;Hz;log", "Lo Cut;50;10;500;Hz;log", "Mix;100;0;100;%"),
    fx!("Chorus Reverb", "Speed;100;0.05;4;Hz;log;sync", "Depth;20;0;100;%", "Delay;50;0.5;50;ms;log", "Phase;36;0;180;deg", "Wave;20;0;100;%", "Balance;40;-100;100;", "PreDelay;100;0;200;ms", "Decay;50;0.1;5;s;log", "Size;49;2;100;", "Damping;50;1000;20000;Hz;log", "Lo Cut;50;10;500;Hz;log", "Mix;100;0;100;%"),
    fx!("Delay Reverb", "Time;254;1;1500;ms;sync", "Pattern;=1/4|1/3|3/8|1/2|2/3|3/4|1|1/4X|1/3X|3/8X|1/2X|2/3X|3/4X|1X", "Feed Hi Cut;50;1000;20000;Hz;log", "Feedback;50;0;100;%", "X-Feed;50;0;100;%", "Balance;40;-100;100;", "PreDelay;100;0;200;ms", "Decay;50;0.1;5;s;log", "Size;49;2;100;", "Damping;50;1000;20000;Hz;log", "Lo Cut;50;10;500;Hz;log", "Mix;100;0;100;%"),
    fx!("Chamber Reverb", "PreDelay;254;0;200;ms", "Decay;50;0.3;28.9;s;log", "Size;36;4;76;m", "Damping;24;1000;20000;Hz;log", "Diffusion;25;0;100;%", "Mix;100;0;100;%", "Lo Cut;50;10;500;Hz;log", "Hi Cut;50;200;20000;Hz;log", "Bass Mult;52;0.25;4;x;log", "Spread;50;0;50;", "Shape;50;0;250;", "Spin;20;0;100;%"),
    fx!("Room Reverb", "PreDelay;254;0;200;ms", "Decay;50;0.3;28.9;s;log", "Size;36;4;76;m", "Damping;24;1000;20000;Hz;log", "Diffusion;25;0;100;%", "Mix;100;0;100;%", "Lo Cut;50;10;500;Hz;log", "Hi Cut;50;200;20000;Hz;log", "Bass Mult;52;0.25;4;x;log", "Spread;50;0;50;", "Shape;50;0;250;", "Spin;20;0;100;%"),
    fx!("Vintage Room", "PreDelay;100;0;200;ms", "Size;100;1;100;%", "Decay;100;0.1;19;s;log;size", "Lo Mult;100;0.1;10;x;log", "Hi Mult;100;0.1;10;x;log", "Density;50;0;100;%", "Lo Cut;50;10;500;Hz;log", "Hi Cut;50;200;20000;Hz;log", "ER Level;50;0;100;%", "ER Delay;100;0;200;ms", "Mix;100;0;100;%", switch!("Freeze")),
    fx!("Dual Pitch", "Semi 1;24;-12;12;st", "Cent 1;100;-50;50;ct", "Delay 1;100;1;500;ms;log;sync", "Gain 1;50;0;100;%", "Pan 1;40;-100;100;%", "Mix;100;0;100;%", "Semi 2;24;-12;12;st", "Cent 2;100;-50;50;ct", "Delay 2;100;1;500;ms;log;sync", "Gain 2;50;0;100;%", "Pan 2;40;-100;100;%", "Hi Cut;50;2000;20000;Hz;log"),
    fx!("Midas EQ", "Lo Shelf Gain;64;-16;16;dB", "Lo Shelf Freq;100;16;400;Hz;log", "Lo Mid Gain;64;-16;16;dB", "Lo Mid Freq;100;80;2000;Hz;log", "Lo Mid Q;100;0.3;5;", "Hi Mid Gain;64;-16;16;dB", "Hi Mid Freq;100;320;8000;Hz;log", "Hi Mid Q;100;0.3;5;", "Hi Shelf Gain;64;-16;16;dB", "Hi Shelf Freq;100;1000;20000;Hz;log", "EQ;=In|Out"),
    fx!("Fair Compressor", "Mode;=Off|Stereo|Dual|M/S", "In Gain L/M;60;-20;10;dB", "Thresh L/M;100;0;10;", "Time L/M;5;1;6;", "DC Bias L/M;50;0;100;%", "Out Gain L/M;48;-18;6;dB", "Bias Balance;40;-100;100;%", "In Gain R/S;60;-20;10;dB", "Thresh R/S;100;0;10;", "Time R/S;5;1;6;", "DC Bias R/S;50;0;100;%", "Out Gain R/S;48;-18;6;dB"),
    fx!("Multiband Dist", "Input Gain;100;-24;24;dB", "Type;=Valve|Saturation|Tube|PF Valve|PF Sat|PF Tube", "Low Level;50;-12;12;dB", "Low Drive;50;0;100;%", "Xover 1;50;30;9000;Hz;log", "Mid Level;50;-12;12;dB", "Mid Drive;50;0;100;%", "Xover 2;50;30;9000;Hz;log", "High Level;50;-12;12;dB", "High Drive;50;0;100;%", "Cabinet;=Off|VTw|VBs|A10|Mid|BFC|B60|V30|S78|Oax|A12|Rck", "Output Gain;50;-12;12;dB"),
    fx!("Noise Gate", "Threshold;100;-50;0;dB", "Range;100;-100;0;dB", "Attack;50;0;20;ms", "Release;50;2;2000;ms;log", "Hold;50;2;2000;ms;log", "Punch;12;-6;6;", "Mode;=Gate|Transient|Ducker", "Power;=On|Off"),
    fx!("Decimator Delay", "Mix;100;0;100;%", "Time;254;1;1500;ms;sync", "Downsample;200;0;100;%", factor!("Factor L"), factor!("Factor R"), "Bit Reduce;95;24;1;bit", "Cutoff;100;30;20000;Hz;log", "Resonance;100;0;100;%", "Type;=LP|HP|BP|Notch", "Feedback L;50;0;100;%", "Feedback R;50;0;100;%", "Decimate;=Pre|Post"),
    fx!("Vintage Pitch", "Semi 1;24;-12;12;st", "Cent 1;100;-50;50;ct", "Delay 1;100;1;500;ms;log;sync", "Feedback 1;100;0;100;%", "Pan 1;40;-100;100;%", "Mix;100;0;100;%", "Semi 2;24;-12;12;st", "Cent 2;100;-50;50;ct", "Delay 2;100;1;500;ms;log;sync", "Feedback 2;100;0;100;%", "Pan 2;40;-100;100;%", "Hi Cut;50;2000;20000;Hz;log"),
];

/// The effects by what they do, as indexes into `EFFECTS`. None belongs to no type.
pub const TYPES: [(&str, &[u8]); 9] = [
    ("Dynamics", &[31, 33]),
    ("Distortion", &[7, 32]),
    ("Equalizer", &[30, 18]),
    ("Modulation", &[10, 17, 11, 9, 8, 16]),
    ("Pitch", &[29, 35]),
    ("Stereo", &[19, 20]),
    ("Delay", &[13, 14, 15, 21, 34]),
    ("Reverb", &[1, 2, 3, 4, 26, 27, 28, 22, 5, 6]),
    ("Combined with reverb", &[12, 25, 24, 23]),
];

/// Parameters each effect does not offer to the modulation matrix, numbered from 1: the ones the
/// manual leaves without a star. In the order of `EFFECTS`. Asked for one of these, the synth
/// takes the next parameter it does offer.
const NOT_DESTINATIONS: [&[usize]; 36] = [
    &[],                  // None
    &[1, 3, 5, 10, 12],   // Hall Reverb
    &[1, 3, 5, 11, 12],   // Plate Reverb
    &[1, 3, 5, 10],       // Rich Plate
    &[1, 3, 5, 9],        // Ambience
    &[1, 2, 5, 10],       // Gated Reverb
    &[1, 2, 4, 5],        // Reverse Reverb
    &[9],                 // Rack Amp
    &[1, 5, 7, 12],       // Mood Filter
    &[5, 7, 8],           // Phaser
    &[4, 5, 9, 10],       // Chorus
    &[4, 5, 9],           // Flanger
    &[1, 2, 7, 8],        // Mod Delay Reverb
    &[2, 3, 4, 5, 6],     // Delay
    &[1, 5, 8, 11],       // 3-Tap Delay
    &[1, 4, 5, 7, 9, 11], // 4-Tap Delay
    &[],                  // Rotary Speaker
    &[1, 2, 4, 5, 6, 7],  // Chorus-D
    &[9],                 // Enhancer
    &[1, 2, 3],           // Edison
    &[],                  // Auto Pan
    &[],                  // Tel-Ray Delay
    &[1, 4],              // TC DeepVerb
    &[3, 7, 9],           // Flanger Reverb
    &[3, 5, 7, 9],        // Chorus Reverb
    &[1, 2, 7, 9],        // Delay Reverb
    &[1, 3, 5, 10, 12],   // Chamber Reverb
    &[1, 3, 5, 10, 12],   // Room Reverb
    &[1, 2, 9, 10],       // Vintage Room
    &[3, 9],              // Dual Pitch
    &[],                  // Midas EQ
    &[1, 4, 10],          // Fair Compressor
    &[2, 11],             // Multiband Dist
    &[7, 8],              // Noise Gate
    &[2, 4, 5, 6, 9, 12], // Decimator Delay
    &[3, 9],              // Vintage Pitch
];

/// Whether parameter `i` (from 0) of effect `kind` can be modulated.
pub fn is_destination(kind: u8, i: usize) -> bool {
    let kind = kind as usize;
    EFFECTS.get(kind).is_some_and(|e| i < e.params.len()) && !NOT_DESTINATIONS[kind].contains(&(i + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_manuals_starred_parameters_are_destinations() {
        let fixed = |name: &str| {
            let kind = EFFECTS.iter().position(|e| e.name == name).unwrap();
            let params = EFFECTS[kind].params.iter().enumerate();
            params
                .filter(|(i, _)| !is_destination(kind as u8, *i))
                .map(|(_, spec)| spec.split(';').next().unwrap())
                .collect::<Vec<_>>()
        };
        assert_eq!(fixed("Fair Compressor"), ["Mode", "Time L/M", "Time R/S"]);
        assert_eq!(fixed("Delay"), ["Time", "Mode", "Factor L", "Factor R", "Offset"]);
        assert_eq!(fixed("3-Tap Delay"), ["Time", "Factor A", "Factor B", "X-Feed"]);
        assert_eq!(fixed("Chorus"), ["Delay L", "Delay R", "Phase", "Wave"]);
        assert_eq!(fixed("Hall Reverb"), ["PreDelay", "Size", "Diffusion", "Spread", "Mod Speed"]);
        assert_eq!(fixed("Dual Pitch"), ["Delay 1", "Delay 2"]);
    }

    #[test]
    fn every_spec_parses_and_fits_a_slot() {
        for effect in &EFFECTS {
            assert!(effect.params.len() <= 12, "{}", effect.name);
            for spec in effect.params {
                assert!(Param::parse(spec).max > 0, "{spec}");
            }
        }
    }

    #[test]
    fn synced_controls_start_with_note_lengths() {
        let time = Param::parse(EFFECTS[13].params[1]);
        assert!(time.sync);
        assert_eq!([time.format(0), time.format(7), time.format(19)], ["4 bars", "1/4", "1/64"]);
        assert_eq!([time.format(20), time.format(254)], ["1.00 ms", "1500 ms"]);
        assert_eq!(time.range(7, false), (0, 19));
        assert_eq!(time.range(80, false), (20, 254));
        assert_eq!(time.range(80, true), (0, 254));
        assert_eq!(EFFECTS.iter().flat_map(|e| e.params).filter(|s| Param::parse(s).sync).count(), 17);
    }

    #[test]
    fn speeds_and_delays_are_logarithmic_like_the_behringer_app() {
        let chorus = |i: usize, raw| Param::parse(EFFECTS[10].params[i]).format(raw);
        assert_eq!([chorus(0, 20), chorus(0, 60), chorus(0, 100)], ["0.05 Hz", "0.50 Hz", "5.00 Hz"]);
        assert_eq!([chorus(3, 0), chorus(3, 25), chorus(3, 50)], ["0.50 ms", "5.00 ms", "50.0 ms"]);
    }
    #[test]
    fn matches_values_read_on_the_synth() {
        let shown = |effect: &str, i: usize, raw| {
            let effect = EFFECTS.iter().find(|e| e.name == effect).unwrap();
            Param::parse(effect.params[i]).format(raw)
        };
        assert_eq!(shown("Rotary Speaker", 0, 50), "0.63 Hz");
        let room = EFFECTS.iter().find(|e| e.name == "Vintage Room").unwrap();
        let top = |size| {
            let mut decay = Param::parse(room.params[2]);
            decay.follow_size(size);
            decay.format(100)
        };
        assert_eq!([top(0), top(50), top(68), top(100)], ["0.20 s", "5.20 s", "9.40 s", "19.0 s"]);
        // About halfway along the knob at full Size the synth shows 1.3 s.
        let mut decay = Param::parse(room.params[2]);
        decay.follow_size(100);
        assert_eq!([decay.format(0), decay.format(49)], ["0.10 s", "1.31 s"]);
        let tops: Vec<f32> = (0..=100)
            .map(|size| {
                let mut decay = Param::parse(room.params[2]);
                decay.follow_size(size);
                decay.max_shown
            })
            .collect();
        assert!(tops.windows(2).all(|w| w[1] > w[0]), "a larger Size always decays longer");
        assert_eq!([shown("TC DeepVerb", 1, 0), shown("TC DeepVerb", 1, 100)], ["0.10 s", "20.0 s"]);
        assert_eq!([shown("Mod Delay Reverb", 5, 50), shown("Delay Reverb", 1, 13)], ["0.71 Hz", "1X"]);
        assert_eq!([shown("Fair Compressor", 1, 0), shown("Fair Compressor", 1, 60)], ["-20.0 dB", "10.0 dB"]);
    }

    #[test]
    fn every_effect_has_one_type() {
        let mut listed: Vec<u8> = TYPES.iter().flat_map(|t| t.1).copied().collect();
        listed.sort();
        assert_eq!(listed, (1..EFFECTS.len() as u8).collect::<Vec<_>>());
    }

    #[test]
    fn matches_values_shown_by_the_behringer_app() {
        let hall = |i: usize, raw| Param::parse(EFFECTS[1].params[i]).format(raw);
        assert_eq!(hall(0, 10), "20.0 ms");
        assert_eq!(hall(1, 25), "0.99 s");
        assert_eq!(hall(3, 10), "3.48 kHz");
    }
}
