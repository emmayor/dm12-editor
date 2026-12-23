//! DeepMind 12 SysEx and NRPN, per the user manual and verified against hardware.

use crate::params::{self, P};

use crate::chords::{parse_bank, Chord};
pub const BANKS: usize = 8;
pub const PROGRAMS: usize = 128;
/// Unpacked program size. The manual lists 242 bytes; current firmware sends 245.
pub const PROGRAM_LEN: usize = 245;
pub const PATTERNS: usize = 32;

/// Index order matches the category byte stored in a program.
pub const CATEGORIES: [&str; 17] = [
    "NONE", "BASS", "PAD", "LEAD", "MONO", "POLY", "STAB", "SFX", "ARP", "SEQ", "PERC",
    "AMBIENT", "MODULAR", "USER-1", "USER-2", "USER-3", "USER-4",
];

/// NRPN parameter the synth uses to report which voices are sounding.
pub const NRPN_VOICES: u16 = 356;

const HEADER: [u8; 5] = [0xF0, 0x00, 0x20, 0x32, 0x20];
const VERSION: u8 = 0x07;

/// The complete data of one program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program(pub Vec<u8>);

impl Program {
    pub fn get(&self, offset: usize) -> u8 {
        self.0[offset]
    }

    pub fn set(&mut self, offset: usize, value: u8) {
        self.0[offset] = value;
    }

    pub fn name(&self) -> String {
        let name: String = self.0[P::NAME..P::NAME + params::NAME_LEN]
            .iter()
            .take_while(|&&b| b != 0)
            .map(|&b| if (0x20..0x7F).contains(&b) { b as char } else { '?' })
            .collect();
        name.trim_end().to_string()
    }

    pub fn set_name(&mut self, name: &str) {
        let mut chars = name.chars().filter(|c| (' '..='~').contains(c));
        for i in 0..params::NAME_LEN {
            self.0[P::NAME + i] = chars.next().map_or(b' ', |c| c as u8);
        }
        self.0[P::NAME + params::NAME_LEN] = 0;
    }

    pub fn category(&self) -> u8 {
        self.0[P::CATEGORY].min(CATEGORIES.len() as u8 - 1)
    }

    /// The default program used by "Reset".
    pub fn init() -> Self {
        let mut p = Program(vec![0; PROGRAM_LEN]);
        for (offset, value) in params::INIT {
            p.0[*offset] = *value;
        }
        p.0[P::SEQ_STEPS..P::SEQ_STEPS + 32].fill(128);
        for slot in 0..8 {
            p.0[P::MOD_MATRIX + slot * 3 + 2] = 128;
        }
        for curve in [58, 67, 76] {
            p.0[curve..curve + 4].fill(128);
        }
        p.set_name("Default Program");
        p
    }
}

/// Global settings block, kept as raw bytes so unknown fields survive a round trip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Globals(pub Vec<u8>);

/// Arpeggiator pattern: last step index, 32 velocities, 32 gates, then padding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern(pub Vec<u8>);

impl Pattern {
    pub fn len(&self) -> usize {
        (self.0[0] as usize + 1).min(32)
    }
    pub fn set_len(&mut self, len: usize) {
        self.0[0] = (len.clamp(1, 32) - 1) as u8;
    }
    pub fn velocity(&self, step: usize) -> u8 {
        self.0[1 + step]
    }
    pub fn gate(&self, step: usize) -> u8 {
        self.0[33 + step]
    }
    pub fn set_velocity(&mut self, step: usize, v: u8) {
        self.0[1 + step] = v.min(127);
    }
    pub fn set_gate(&mut self, step: usize, v: u8) {
        self.0[33 + step] = v.min(127);
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reply {
    Chord(Chord),
    PolyChords(Vec<Chord>),
    Identity { device: u8 },
    /// Answer to the "control app connected" message. `rx` is 0 for all channels, else 1-16.
    App { rx: u8, bank: u8, prog: u8 },
    Program { bank: u8, prog: u8, program: Program },
    EditBuffer(Program),
    Globals(Globals),
    UserPattern { number: u8, pattern: Pattern },
    EditPattern(Pattern),
}

fn request(device: u8, body: &[u8]) -> Vec<u8> {
    let mut m = HEADER.to_vec();
    m.push(device);
    m.extend_from_slice(body);
    m.push(0xF7);
    m
}

fn dump(device: u8, head: &[u8], data: &[u8]) -> Vec<u8> {
    let mut body = head.to_vec();
    body.extend(pack(data));
    request(device, &body)
}

pub fn identity_request() -> Vec<u8> {
    vec![0xF0, 0x7E, 0x7F, 0x06, 0x01, 0xF7]
}

pub fn app_notify(device: u8) -> Vec<u8> {
    request(device, &[0x00, 0x00])
}

pub fn program_request(device: u8, bank: u8, prog: u8) -> Vec<u8> {
    request(device, &[0x01, bank, prog])
}

pub fn edit_buffer_request(device: u8) -> Vec<u8> {
    request(device, &[0x03])
}

pub fn globals_request(device: u8) -> Vec<u8> {
    request(device, &[0x05])
}

pub fn user_pattern_request(device: u8, number: u8) -> Vec<u8> {
    request(device, &[0x07, number])
}

pub fn bank_dump_request(device: u8, bank: u8) -> Vec<u8> {
    request(device, &[0x09, bank, 0, 127])
}

pub fn edit_pattern_request(device: u8) -> Vec<u8> {
    request(device, &[0x0E])
}

/// Sending a program dump to the synth stores it in that slot.
pub fn program_dump(device: u8, bank: u8, prog: u8, program: &Program) -> Vec<u8> {
    dump(device, &[0x02, VERSION, bank, prog], &program.0)
}

pub fn edit_buffer_dump(device: u8, program: &Program) -> Vec<u8> {
    dump(device, &[0x04, VERSION], &program.0)
}

pub fn globals_dump(device: u8, globals: &Globals) -> Vec<u8> {
    dump(device, &[0x06, VERSION], &globals.0)
}

pub fn user_pattern_dump(device: u8, number: u8, pattern: &Pattern) -> Vec<u8> {
    dump(device, &[0x08, VERSION, number], &pattern.0)
}

pub fn edit_pattern_dump(device: u8, pattern: &Pattern) -> Vec<u8> {
    dump(device, &[0x0F, VERSION], &pattern.0)
}

/// Bank Select (CC 32) followed by Program Change.
pub fn select_messages(channel: u8, bank: u8, prog: u8) -> [Vec<u8>; 2] {
    let ch = channel & 0x0F;
    [vec![0xB0 | ch, 32, bank], vec![0xC0 | ch, prog]]
}

/// The four controller messages of one NRPN write.
pub fn nrpn(channel: u8, parameter: u16, value: u16) -> [[u8; 3]; 4] {
    let status = 0xB0 | (channel & 0x0F);
    [
        [status, 99, (parameter >> 7) as u8 & 0x7F],
        [status, 98, parameter as u8 & 0x7F],
        [status, 6, (value >> 7) as u8 & 0x7F],
        [status, 38, value as u8 & 0x7F],
    ]
}

/// Reassembles NRPN writes sent by the synth when its controls are moved.
#[derive(Default)]
pub struct NrpnDecoder {
    parameter: u16,
    value_msb: u8,
}

impl NrpnDecoder {
    pub fn feed(&mut self, controller: u8, data: u8) -> Option<(u16, u16)> {
        match controller {
            99 => self.parameter = (self.parameter & 0x7F) | ((data as u16) << 7),
            98 => self.parameter = (self.parameter & !0x7F) | data as u16,
            6 => self.value_msb = data,
            38 => return Some((self.parameter, ((self.value_msb as u16) << 7) | data as u16)),
            _ => {}
        }
        None
    }
}

const CHORD_VERSION: u8 = 7;

pub fn chord_request(device: u8, poly: bool) -> Vec<u8> {
    let mut m = HEADER.to_vec();
    m.extend([device, if poly { 0x1D } else { 0x1B }, 0xF7]);
    m
}

/// Writes a chord memory, in the same form as the synth reports it.
pub fn chord_dump(device: u8, poly: bool, data: &[u8]) -> Vec<u8> {
    let mut m = HEADER.to_vec();
    m.extend([device, if poly { 0x1E } else { 0x1C }, CHORD_VERSION]);
    m.extend(pack(data));
    m.push(0xF7);
    m
}

/// "Packed MS bit" format: each group is one byte of high bits, then up to 7 low bytes.
pub fn pack(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() * 8 / 7 + 8);
    for group in data.chunks(7) {
        out.push(group.iter().enumerate().fold(0, |acc, (i, b)| acc | ((b >> 7) << i)));
        out.extend(group.iter().map(|b| b & 0x7F));
    }
    out
}

pub fn unpack(packed: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(packed.len() * 7 / 8);
    for group in packed.chunks(8) {
        for (i, b) in group.iter().skip(1).enumerate() {
            out.push(b | (((group[0] >> i) & 1) << 7));
        }
    }
    out
}

fn program(packed: &[u8]) -> Option<Program> {
    let mut data = unpack(packed);
    if data.len() < 242 {
        return None;
    }
    data.resize(PROGRAM_LEN, 0);
    Some(Program(data))
}

fn pattern(packed: &[u8]) -> Option<Pattern> {
    let data = unpack(packed);
    (data.len() >= 65).then_some(Pattern(data))
}

pub fn parse(m: &[u8]) -> Option<Reply> {
    if m.len() < 8 || m[0] != 0xF0 || m.last() != Some(&0xF7) {
        return None;
    }
    let end = m.len() - 1;
    if m.len() >= 11 && m[1] == 0x7E && m[3] == 0x06 && m[4] == 0x02 && m[5..8] == [0x00, 0x20, 0x32] && m[8] == 0x20 {
        return Some(Reply::Identity { device: m[2] });
    }
    if m[..5] != HEADER {
        return None;
    }
    // m[5] device, m[6] command, m[7] comms protocol version.
    let body = |from: usize| m.get(from..end);
    match m[6] {
        0x10 if m.len() >= 14 => Some(Reply::App { rx: m[8], bank: m[11], prog: m[12] }),
        0x02 => Some(Reply::Program { bank: *m.get(8)?, prog: *m.get(9)?, program: program(body(10)?)? }),
        0x04 => Some(Reply::EditBuffer(program(body(8)?)?)),
        0x06 => {
            let data = unpack(body(8)?);
            (data.len() >= 55).then_some(Reply::Globals(Globals(data)))
        }
        0x08 => Some(Reply::UserPattern { number: *m.get(8)?, pattern: pattern(body(9)?)? }),
        0x0F => Some(Reply::EditPattern(pattern(body(8)?)?)),
        // Only the layout this was worked out from, so nothing else is ever written back.
        0x1C if m[7] == CHORD_VERSION => Some(Reply::Chord(Chord::parse_memory(&unpack(body(8)?))?)),
        0x1E if m[7] == CHORD_VERSION => Some(Reply::PolyChords(parse_bank(&unpack(body(8)?))?)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_round_trips_high_bits() {
        let data: Vec<u8> = (0..=255).collect();
        assert_eq!(unpack(&pack(&data)), data);
    }

    #[test]
    fn program_dump_round_trips() {
        let mut p = Program::init();
        p.set_name("Everything");
        p.set(P::CATEGORY, 13);
        let m = program_dump(0, 2, 5, &p);
        assert_eq!(m.len(), 291);
        assert_eq!(parse(&m), Some(Reply::Program { bank: 2, prog: 5, program: p.clone() }));
        assert_eq!((p.name(), p.category()), ("Everything".to_string(), 13));
    }

    #[test]
    fn parses_replies_captured_from_hardware() {
        let id = [0xF0, 0x7E, 0x00, 0x06, 0x02, 0x00, 0x20, 0x32, 0x20, 0x00, 0x01, 0, 0, 0, 0, 0, 0xF7];
        assert_eq!(parse(&id), Some(Reply::Identity { device: 0 }));
        let app = [0xF0, 0, 0x20, 0x32, 0x20, 0, 0x10, 7, 4, 4, 1, 4, 0x36, 0xF7];
        assert_eq!(parse(&app), Some(Reply::App { rx: 4, bank: 4, prog: 54 }));
    }

    #[test]
    fn nrpn_round_trips() {
        let mut decoder = NrpnDecoder::default();
        let mut out = None;
        for [_, cc, v] in nrpn(4, NRPN_VOICES, 0x0C08) {
            out = decoder.feed(cc, v).or(out);
        }
        assert_eq!(out, Some((NRPN_VOICES, 0x0C08)));
    }

    #[test]
    fn pattern_length_is_stored_as_last_step() {
        let mut p = Pattern(vec![0; 70]);
        p.set_len(8);
        assert_eq!((p.0[0], p.len()), (7, 8));
    }

    #[test]
    fn rejects_truncated_and_foreign_messages() {
        assert_eq!(parse(&[0xF0, 0x00, 0x20, 0x32, 0x20, 0x00, 0x02, 0x07, 0, 0, 1, 2, 0xF7]), None);
        assert_eq!(parse(&[0xB0, 32, 1]), None);
        assert_eq!(parse(&[]), None);
    }
}
