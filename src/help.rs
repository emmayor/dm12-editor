//! A line of help for whatever is under the pointer, shown at the right of the status bar.

use eframe::egui::{Context, Id, Response};

fn id() -> Id {
    Id::unique("help-line")
}

pub trait Help {
    /// Explains the control in the status bar while the pointer is on it, disabled or not.
    fn help(self, text: impl Into<String>) -> Self;
    /// The same, with the text for the preset byte the control edits.
    fn about(self, offset: usize) -> Self;
}

impl Help for Response {
    fn help(self, text: impl Into<String>) -> Self {
        if self.contains_pointer() || self.dragged() {
            self.ctx.data_mut(|d| d.insert_temp(id(), text.into()));
        }
        self
    }

    fn about(self, offset: usize) -> Self {
        match parameter(offset) {
            Some(text) => self.help(text),
            None => self,
        }
    }
}

/// Removes and returns what this frame's controls left.
pub fn take(ctx: &Context) -> String {
    ctx.data_mut(|d| d.remove_temp::<String>(id())).unwrap_or_default()
}

/// What a page tab leads to.
pub fn page(name: &str) -> &'static str {
    match name {
        "Browser" => "Find, filter and load presets.",
        "Synth" => "Edit the oscillators, filter, envelopes and LFOs of the preset.",
        "Modulation" => "Modulation routings as a patch board and a list.",
        "Effects" => "The four effect slots and how they are wired.",
        "Sequencer" => "The preset's control sequencer.",
        "Arpeggiator" => "The arpeggiator and its patterns.",
        "Chords" => "The synth's CHORD and POLY CHORD memories.",
        "Manager" => "Copy presets and banks between the synth and this computer.",
        "Play" => "Play the synth from other controllers and hear it through an audio input.",
        "Settings" => "The app's colors and fonts, and the synth's connections, keyboard and pedals.",
        "Help" => "How the app and the synth work.",
        _ => "",
    }
}

/// What a preset byte does, by its offset.
pub fn parameter(offset: usize) -> Option<&'static str> {
    Some(match offset {
        0 | 7 => "LFO rate: how fast it cycles. With Arp sync on it picks a note length instead.",
        1 | 8 => "LFO delay: how long after a key before the LFO starts, fading in.",
        2 | 9 => "LFO waveform.",
        3 | 10 => "Key sync: restart the LFO's cycle on each new note.",
        4 | 11 => "Arp sync: lock the LFO to the tempo.",
        5 | 12 => "LFO phase: each voice on its own (Poly), all together (Mono), or spread apart.",
        6 | 13 => "Slew: rounds off the LFO's corners and steps.",
        14 => "OSC 1 octave: 16', 8' or 4'.",
        15 => "OSC 2 octave: 16', 8' or 4'.",
        16 => "What moves OSC 1's pulse width. Manual makes the PWM fader set the width itself.",
        17 => "What moves OSC 2's tone. Manual makes the Tone mod fader set it directly.",
        18 => "OSC 1 square (pulse) wave on or off.",
        19 => "OSC 1 sawtooth wave on or off.",
        20 => "Oscillator sync: OSC 2 restarts with OSC 1, for hard, vocal tones.",
        21 => "How much the chosen source bends OSC 1's pitch.",
        22 => "What modulates OSC 1's pitch.",
        23 => "How much aftertouch adds to OSC 1's pitch modulation.",
        24 => "How much the mod wheel adds to OSC 1's pitch modulation.",
        25 => "Pulse width of OSC 1's square wave, or how much its source moves it.",
        26 => "Volume of OSC 2.",
        27 => "OSC 2 pitch offset from OSC 1, up to an octave either way.",
        28 => "Tone of OSC 2's wave, or how much its source moves it.",
        29 => "How much the chosen source bends OSC 2's pitch.",
        30 => "How much aftertouch adds to OSC 2's pitch modulation.",
        31 => "How much the mod wheel adds to OSC 2's pitch modulation.",
        32 => "What modulates OSC 2's pitch.",
        33 => "Volume of the noise generator.",
        34 => "Portamento time: how long a note takes to glide from the last one.",
        35 => "How the pitch glides: always or only when playing legato, by time or by rate.",
        36 => "Pitch bend range upwards, in semitones.",
        37 => "Pitch bend range downwards, in semitones.",
        38 => "Which oscillators OSC 1's pitch modulation reaches.",
        39 => "Low-pass filter cutoff: lower is darker.",
        40 => "High-pass filter cutoff: higher removes more bass.",
        41 => "Resonance: emphasis at the cutoff. High settings make the filter whistle.",
        42 => "How much the VCF envelope moves the cutoff.",
        43 => "How much key velocity affects the filter envelope.",
        44 => "How much pitch bend moves the cutoff.",
        45 => "How much the LFO moves the cutoff.",
        46 => "Which LFO moves the filter.",
        47 => "How much aftertouch adds to the filter's LFO depth.",
        48 => "How much the mod wheel adds to the filter's LFO depth.",
        49 => "Key tracking: how far the cutoff follows the note played.",
        50 => "Whether the envelope raises the cutoff (Normal) or lowers it (Inverted).",
        51 => "Filter slope: 2 pole is gentler, 4 pole steeper.",
        52 => "Bass boost: extra low end after the high-pass filter.",
        53 => "VCA envelope attack: time to reach full volume.",
        54 => "VCA envelope decay: time to fall to the sustain level.",
        55 => "VCA envelope sustain: level held while the key is down.",
        56 => "VCA envelope release: fade time after the key is let go.",
        57 | 66 | 75 => "What starts this envelope: keys, an LFO, a loop or the sequencer.",
        58 => "Shape of the VCA attack; 128 is a straight line.",
        59 => "Shape of the VCA decay; 128 is a straight line.",
        60 => "Shape of the VCA sustain: lets the level fall or rise while held; 128 is flat.",
        61 => "Shape of the VCA release; 128 is a straight line.",
        62 => "VCF envelope attack: time to reach its peak.",
        63 => "VCF envelope decay: time to fall to the sustain level.",
        64 => "VCF envelope sustain: level held while the key is down.",
        65 => "VCF envelope release: fall time after the key is let go.",
        67 => "Shape of the VCF attack; 128 is a straight line.",
        68 => "Shape of the VCF decay; 128 is a straight line.",
        69 => "Shape of the VCF sustain: lets the level fall or rise while held; 128 is flat.",
        70 => "Shape of the VCF release; 128 is a straight line.",
        71 => "Mod envelope attack: time to reach its peak.",
        72 => "Mod envelope decay: time to fall to the sustain level.",
        73 => "Mod envelope sustain: level held while the key is down.",
        74 => "Mod envelope release: fall time after the key is let go.",
        76 => "Shape of the mod envelope's attack; 128 is a straight line.",
        77 => "Shape of the mod envelope's decay; 128 is a straight line.",
        78 => "Shape of the mod envelope's sustain; 128 is flat.",
        79 => "Shape of the mod envelope's release; 128 is a straight line.",
        80 => "Volume of this preset.",
        81 => "How much the VCA envelope shapes the volume.",
        82 => "How much key velocity affects the volume.",
        83 => "Pan spread: places the voices across the stereo field.",
        84 => "Which notes win when you play more than there are voices.",
        85 => "Poly, unison (several voices per note) or mono.",
        86 => "Whether envelopes restart on every note or carry on when playing legato.",
        87 => "Unison detune: tunes stacked voices apart for a thicker sound.",
        88 => "Oscillator drift: small random pitch wander, like a vintage synth.",
        89 => "Parameter drift: small random differences between voices.",
        90 => "How fast the drift wanders.",
        91 => "Portamento balance between OSC 1 and OSC 2: one can glide slower than the other.",
        92 => "Restart the oscillators' waveform on every key press.",
        93..=116 => match (offset - 93) % 3 {
            0 => "Modulation source of this routing.",
            1 => "What this routing modulates.",
            _ => "Depth of this routing: how far and which way the source moves the destination.",
        },
        117 => "Run the control sequencer.",
        118 => "Length of each sequencer step.",
        119 => "Number of sequencer steps.",
        120 => "Swing: delays every other step.",
        121 => "Whether the sequence loops, restarts on each key, or both.",
        122 => "Slew: glides between step values instead of jumping.",
        123..=154 => "Sequencer step value, used wherever Ctrl Seq is a modulation source.",
        155 => "Arpeggiator on or off: plays held notes one after another.",
        156 => "Order in which the arpeggiator plays the held notes.",
        157 => "Tempo, also used by everything synced to it.",
        158 => "Note length of each arpeggiator step.",
        159 => "Restart the arpeggio on each new key.",
        160 => "Gate: how long each arpeggiated note sounds.",
        161 => "Hold: keep arpeggiating after the keys are let go.",
        162 => "Velocity and gate pattern the arpeggiator follows.",
        163 => "Swing: delays every other arpeggiator step.",
        164 => "How many octaves the arpeggio covers.",
        165 => "How the four effects are wired together.",
        218..=221 => "Output level of this effect slot.",
        _ => return None,
    })
}

/// What a global setting does, by its offset.
pub fn global(offset: usize) -> &'static str {
    match offset {
        4 | 12 | 19 => "MIDI channel the synth listens on for this connection; 0 means all.",
        5 | 13 | 20 => "MIDI channel the synth sends on for this connection.",
        6 | 14 | 21 => "Whether program changes are received, sent, both or neither.",
        7 | 15 | 22 => "How knob moves travel on this connection. NRPN lets the app follow the synth.",
        8 => "Copy what arrives at MIDI IN to MIDI OUT.",
        9 => "Pass MIDI input on to USB.",
        10 => "Pass MIDI input on to WiFi.",
        16 => "Pass USB input on to MIDI OUT.",
        17 => "Pass USB input on to WiFi.",
        23 => "Pass WiFi input on to MIDI OUT.",
        24 => "Pass WiFi input on to USB.",
        31 => "Fine tuning of the whole synth.",
        32 => "What a pedal in the pedal input controls.",
        33 => "How the sustain input behaves: pedal polarity, tap tempo or gate.",
        44 => "Whether the pedal sustains all notes or only those held when pressed.",
        47 => "VCA character: Transparent is clean, Ballsy adds grit. Not part of a preset.",
        48 => "Chain several synths together for more voices.",
        49 => "Change programs together across the chained synths.",
        50 => "Limit which keys the synth plays.",
        51 => "Lowest note of the key range.",
        52 => "Highest note of the key range.",
        53 => "Shift the whole keyboard by semitones.",
        54 => "Whether pitch bend moves all notes or only held ones.",
        _ => "A setting of the synth, not part of any preset.",
    }
}

/// What an effect does, by its name.
pub fn effect(name: &str) -> &'static str {
    match name {
        "None" => "Empty slot.",
        "Hall Reverb" => "Hall Reverb: a large, lush space.",
        "Plate Reverb" => "Plate Reverb: the bright, dense sound of a studio plate.",
        "Rich Plate" => "Rich Plate: a thicker plate reverb with attack and spin.",
        "Ambience" => "Ambience: a short space that adds room without a long tail.",
        "Gated Reverb" => "Gated Reverb: a burst of reverb that cuts off sharply.",
        "Reverse Reverb" => "Reverse Reverb: a tail that swells instead of fading.",
        "Rack Amp" => "Rack Amp: guitar amplifier drive and tone.",
        "Mood Filter" => "Mood Filter: a Moog-style filter moved by an LFO and the signal's level.",
        "Phaser" => "Phaser: sweeping notches.",
        "Chorus" => "Chorus: doubles the sound with slowly detuned copies.",
        "Flanger" => "Flanger: jet-like sweeps from very short delays.",
        "Mod Delay Reverb" => "Modulation, delay and reverb in one slot.",
        "Delay" => "Stereo delay.",
        "3-Tap Delay" => "Delay with three echoes.",
        "4-Tap Delay" => "Delay with four echoes.",
        "Rotary Speaker" => "Rotary Speaker: a spinning speaker cabinet.",
        "Chorus-D" => "Chorus-D: a subtle dimensional chorus.",
        "Enhancer" => "Enhancer: adds punch and clarity without much more volume.",
        "Edison" => "Edison: widens or narrows the stereo image.",
        "Auto Pan" => "Auto Pan: moves the sound from side to side.",
        "Tel-Ray Delay" => "Tel-Ray Delay: a warm, wobbly oil-can echo.",
        "TC DeepVerb" => "TC DeepVerb: reverb with presets.",
        "Flanger Reverb" => "Flanger followed by reverb.",
        "Chorus Reverb" => "Chorus followed by reverb.",
        "Delay Reverb" => "Delay followed by reverb.",
        "Chamber Reverb" => "Chamber Reverb: a smooth echo-chamber space.",
        "Room Reverb" => "Room Reverb: a small to medium room.",
        "Vintage Room" => "Vintage Room: an early digital reverb.",
        "Dual Pitch" => "Dual Pitch: two pitch-shifted copies.",
        "Midas EQ" => "Midas EQ: four-band equalizer.",
        "Fair Compressor" => "Fair Compressor: a Fairchild-style valve compressor.",
        "Multiband Dist" => "Multiband Dist: distortion split into three frequency bands.",
        "Noise Gate" => "Noise Gate: silences the signal below a threshold.",
        "Decimator Delay" => "Decimator Delay: delay with bit and sample-rate reduction.",
        "Vintage Pitch" => "Vintage Pitch: pitch shifter with feedback.",
        _ => "Effect in this slot.",
    }
}

/// What an effect's control does, by its label.
pub fn fx_control(label: &str) -> &'static str {
    // "Gain A", "Delay 2" and "Thresh L/M" explain like their plain forms, naming the part.
    match label {
        "PreDelay" => "Gap before the reverb starts.",
        "Decay" => "How long the reverb takes to die away.",
        "Size" => "Size of the simulated space.",
        "Damping" => "How quickly the high frequencies of the tail fade.",
        "Diffusion" => "How soon the reflections blur into a smooth wash.",
        "Mix" => "Balance between the dry sound and the effect.",
        "Lo Cut" => "Removes low frequencies from the effect.",
        "Hi Cut" => "Removes high frequencies from the effect.",
        "Bass Mult" | "Lo Mult" => "Makes the bass decay longer or shorter than the rest.",
        "Hi Mult" => "Makes the treble decay longer or shorter than the rest.",
        "Spread" => "Stereo width of the effect.",
        "Shape" => "How the reverb builds up and dies away.",
        "Spin" => "Movement in the reverb tail.",
        "Mod Speed" => "Speed of the movement in the tail.",
        "Mod Depth" => "Amount of movement in the tail.",
        "Mod" => "Amount of movement in the tail.",
        "Xover" => "Frequency where the bass multiplier takes over.",
        "Tail Gain" => "Level of the reverb tail.",
        "Density" => "Number of reflections.",
        "Hi Shelf Freq" => "Where the treble shelf begins.",
        "Hi Shelf Gain" => "Boost or cut of the treble shelf.",
        "Rise" => "How steeply the reversed tail swells.",
        "ER Level" => "Level of the early reflections.",
        "ER Delay" => "Delay of the early reflections.",
        "Freeze" => "Holds the current reverb tail indefinitely.",
        "Preamp" => "Input gain into the amplifier.",
        "Buzz" => "Low-frequency breakup.",
        "Punch" => "Extra midrange bite.",
        "Crunch" => "Soft, high-frequency distortion.",
        "Drive" => "Amount of overdrive.",
        "Level" => "Output level.",
        "Low" => "Bass tone control.",
        "High" => "Treble tone control.",
        "Speed" => "How fast the effect moves.",
        "Depth" => "How far the effect moves.",
        "Resonance" => "Emphasis at the filter or phaser frequency.",
        "Base Freq" => "Starting frequency of the sweep.",
        "Type" => "Kind of filter or distortion.",
        "Wave" => "Shape of the modulating wave.",
        "Env Mod" => "How much the signal's level moves the effect, up or down.",
        "Attack" => "How fast it responds when the signal rises.",
        "Release" => "How fast it lets go when the signal falls.",
        "Hold" => "How long it stays before releasing.",
        "Slope" => "Filter steepness.",
        "Stages" => "Number of phaser stages: more gives more notches.",
        "LFO Phase" | "Phase" => "Offset between the left and right movement.",
        "Width L" | "Width R" => "How far the delay time is swept on this side.",
        "Delay L" | "Delay R" => "Base delay time on this side.",
        "Feed Lo Cut" | "Feed LC" => "Removes lows from the repeats.",
        "Feed Hi Cut" | "Feed HC" => "Removes highs from the repeats, so they get darker.",
        "Feedback" | "Feedback L" | "Feedback R" => "How much of the output is fed back: more repeats.",
        "Time" => "Delay time, or a note length that follows the tempo.",
        "Factor" | "Factor L" | "Factor R" | "Factor A" | "Factor B" | "Factor C" => {
            "This echo's time as a fraction of the main delay time."
        }
        "Mode" => "How this effect operates.",
        "Reverb Type" => "Kind of reverb.",
        "Balance" => "Balance between the two parts of the effect.",
        "Offset" => "Shifts the left and right echoes apart.",
        "Gain" => "Overall level.",
        "Gain T" | "Gain A" | "Gain B" | "Gain C" | "Gain 1" | "Gain 2" => "Level of this echo or voice.",
        "Pan T" | "Pan A" | "Pan B" | "Pan 1" | "Pan 2" => "Left-right position of this echo or voice.",
        "X-Feed" => "Sends each side's signal into the other.",
        "Lo Speed" => "Rotor speed when slow.",
        "Hi Speed" => "Rotor speed when fast.",
        "Accel" => "How quickly the rotor changes speed.",
        "Distance" => "Distance between the microphones and the speaker.",
        "Motor" => "Rotor running or stopped.",
        "Out Gain" | "Output Gain" | "Out Gain L/M" | "Out Gain R/S" => "Output level, to make up for changes in volume.",
        "Bass Gain" => "Amount of added bass.",
        "Bass Freq" => "Where the added bass sits.",
        "Mid Gain" => "Amount of added midrange.",
        "Mid Q" => "Width of the midrange band.",
        "Hi Gain" => "Amount of added treble.",
        "Hi Freq" => "Where the added treble sits.",
        "Solo" => "Hear only what the enhancer adds.",
        "In Mode" => "Treat the input as stereo or mid/side.",
        "Out Mode" => "Deliver the output as stereo or mid/side.",
        "St Spread" => "Stereo width.",
        "LMF Spread" => "Width of the low-mid frequencies.",
        "Center Dist" => "Level of the center compared with the sides.",
        "On" => "Effect on or off.",
        "Env Speed" => "How much the signal's level changes the speed.",
        "Env Depth" => "How much the signal's level changes the depth.",
        "Delay" => "Delay time.",
        "Sustain" => "How long the echoes last.",
        "Wobble" => "Pitch wobble of the echoes.",
        "Tone" => "Brightness of the effect.",
        "Preset" => "Starting preset of the reverb.",
        "Pattern" => "Rhythm of the right echoes against the left.",
        "Semi 1" | "Semi 2" => "Pitch shift of this voice in semitones.",
        "Cent 1" | "Cent 2" => "Fine pitch shift of this voice, in hundredths of a semitone.",
        "Delay 1" | "Delay 2" => "Delay before this voice.",
        "Feedback 1" | "Feedback 2" => "How much this voice is fed back into itself.",
        "Lo Shelf Gain" => "Boost or cut of the bass shelf.",
        "Lo Shelf Freq" => "Where the bass shelf begins.",
        "Lo Mid Gain" => "Boost or cut of the low-mid band.",
        "Lo Mid Freq" => "Center of the low-mid band.",
        "Lo Mid Q" => "Width of the low-mid band.",
        "Hi Mid Gain" => "Boost or cut of the high-mid band.",
        "Hi Mid Freq" => "Center of the high-mid band.",
        "Hi Mid Q" => "Width of the high-mid band.",
        "EQ" => "Equalizer in or bypassed.",
        "In Gain L/M" | "In Gain R/S" => "Input level of this channel.",
        "Thresh L/M" | "Thresh R/S" => "Level above which this channel is compressed.",
        "Time L/M" | "Time R/S" => "Attack and release speed of this channel.",
        "DC Bias L/M" | "DC Bias R/S" => "Ratio and knee of the compression on this channel.",
        "Bias Balance" => "Adjusts the bias current to accentuate attacks.",
        "Input Gain" => "Level going into the distortion.",
        "Low Level" | "Mid Level" | "High Level" => "Volume of this frequency band.",
        "Low Drive" | "Mid Drive" | "High Drive" => "Distortion of this frequency band.",
        "Xover 1" | "Xover 2" => "Frequency where two bands meet.",
        "Cabinet" => "Speaker cabinet simulation.",
        "Threshold" => "Level below which the gate closes.",
        "Range" => "How much the gate turns the signal down.",
        "Power" => "Gate on or off.",
        "Downsample" => "Lowers the sample rate for a gritty sound.",
        "Bit Reduce" => "Number of bits: fewer is rougher.",
        "Cutoff" => "Frequency of the filter.",
        "Decimate" => "Whether decimation comes before or after the delay.",
        "Switch 1" | "Switch 2" | "Switch 3" | "Switch 4" => "Chorus mode buttons of the original unit.",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_parameter_is_explained() {
        for offset in (0..=165).chain(218..=221) {
            assert!(parameter(offset).is_some(), "offset {offset}");
        }
        for effect_ in &crate::fx::EFFECTS {
            assert_ne!(effect(effect_.name), "Effect in this slot.", "{}", effect_.name);
            for spec in effect_.params {
                let label = crate::fx::Param::parse(spec).label;
                assert!(!fx_control(label).is_empty(), "{}: {label}", effect_.name);
            }
        }
    }
}
