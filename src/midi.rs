//! Background thread that owns the MIDI ports, so the UI never blocks on the synth.

use crate::chords::{bank_memory, Chord};
use crate::params::{self, P};
use crate::protocol::{self, Globals, NrpnDecoder, Pattern, Program, Reply, BANKS, PROGRAMS};
use midir::{Ignore, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use std::collections::BTreeSet;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

const SCAN_TIMEOUT: Duration = Duration::from_secs(2);
const VERIFY_DELAY: Duration = Duration::from_millis(250);
/// Changing an effect type makes the synth load new parameter values, which takes a moment.
const EFFECT_DELAY: Duration = Duration::from_millis(600);
const RETRY_DELAY: Duration = Duration::from_secs(3);
const IDENTITY_TIMEOUT: Duration = Duration::from_secs(1);
/// How often to look for controllers being plugged in or out.
const PORT_POLL: Duration = Duration::from_secs(1);
/// A controller knob may change the preset; read it back once the knob rests.
const KNOB_DELAY: Duration = Duration::from_millis(400);

pub enum Command {
    Select { bank: u8, prog: u8 },
    Scan,
    Reconnect,
    /// Change one parameter of the edit buffer.
    Set { offset: usize, value: u8 },
    SendEdit(Program),
    ReadEdit,
    Store { bank: u8, prog: u8, program: Program },
    ReadGlobals,
    /// Changes some global bytes, leaving the rest as the synth currently has them.
    SetGlobals(Vec<(usize, u8)>),
    ReadPattern(u8),
    StorePattern(u8, Pattern),
    ReadEditPattern,
    SendEditPattern(Pattern),
    /// Which MIDI inputs play the synth.
    SetControllers(BTreeSet<String>),
    /// The one channel (0-15) controllers are heard on; `None` is any.
    SetControllerChannel(Option<u8>),
    /// A note or wheel from the keyboard on screen, on any channel.
    Play([u8; 3]),
    ReadChords,
    StoreChord(Chord),
    StorePolyChords(Vec<Chord>),
}

pub enum Event {
    Connected(String),
    Disconnected(String),
    /// A stored preset, from a scan or after writing it.
    Program { bank: u8, prog: u8, program: Program },
    ScanProgress(usize),
    ScanDone,
    ScanFailed(String),
    EditBuffer(Program),
    /// The program now loaded on the synth, chosen there or by another application.
    DeviceSelected { bank: u8, prog: u8 },
    /// A control was moved on the synth.
    Parameter { offset: usize, value: u8 },
    Voices(u16),
    Globals(Globals),
    UserPattern(u8, Pattern),
    EditPattern(Pattern),
    Error(String),
    /// MIDI inputs present on this computer, and the ones being forwarded.
    Controllers { available: Vec<String>, open: Vec<String> },
    ControllerInput(String),
    /// A key went down or came up, on the synth or on a controller.
    Note { from_synth: bool, note: u8, on: bool },
    /// A wheel moved there.
    Bend(i16),
    ModWheel(u8),
    /// Releases for the notes held so far will not arrive.
    NotesOff,
    Chord(Chord),
    PolyChords(Vec<Chord>),
}

enum Msg {
    Command(Command),
    Midi(u64, Vec<u8>),
    Controller(String, Vec<u8>),
}

pub struct Handle {
    tx: Sender<Msg>,
    pub events: Receiver<Event>,
}

impl Handle {
    pub fn send(&self, command: Command) {
        let _ = self.tx.send(Msg::Command(command));
    }
}

pub fn spawn(wake: impl Fn() + Send + 'static) -> Handle {
    let (tx, rx) = mpsc::channel();
    let (event_tx, events) = mpsc::channel();
    let midi_tx = tx.clone();
    std::thread::spawn(move || {
        Worker {
            midi_tx,
            events: Box::new(move |e| {
                let _ = event_tx.send(e);
                wake();
            }),
            link: None,
            generation: 0,
            device: 0,
            rx_channel: 0,
            bank_cc: None,
            nrpn: NrpnDecoder::default(),
            pending: None,
            global_changes: Vec::new(),
            scan: None,
            refresh: None,
            next_retry: Instant::now(),
            wanted: BTreeSet::new(),
            controllers: Vec::new(),
            channel: None,
            sysex: Vec::new(),
            available: Vec::new(),
            unopenable: BTreeSet::new(),
            next_poll: Instant::now(),
        }
        .run(rx)
    });
    Handle { tx, events }
}

struct Link {
    out: MidiOutputConnection,
    _input: MidiInputConnection<()>,
}

struct Scan {
    bank: usize,
    received: Vec<bool>,
    deadline: Instant,
}

struct Worker {
    midi_tx: Sender<Msg>,
    events: Box<dyn Fn(Event) + Send>,
    link: Option<Link>,
    generation: u64,
    /// SysEx device ID, from the identity reply.
    device: u8,
    /// Channel the synth listens on. It can differ from the device ID.
    rx_channel: u8,
    bank_cc: Option<u8>,
    nrpn: NrpnDecoder,
    /// Port name, until the synth answers the connection messages.
    pending: Option<(String, Instant)>,
    scan: Option<Scan>,
    /// Waiting for a fresh copy of the globals to apply these to.
    global_changes: Vec<(usize, u8)>,
    /// When to read the edit buffer back.
    refresh: Option<Instant>,
    next_retry: Instant,
    /// Controllers the user picked, and the connections to those that are present.
    wanted: BTreeSet<String>,
    controllers: Vec<(String, MidiInputConnection<()>)>,
    /// A long message from the synth, as far as it has arrived.
    sysex: Vec<u8>,
    /// The only controller channel passed on, when set.
    channel: Option<u8>,
    available: Vec<String>,
    /// Already reported as impossible to open.
    unopenable: BTreeSet<String>,
    next_poll: Instant,
}

/// Moves a controller's channel message to the channel the synth listens on.
/// System messages (SysEx, clock) are not passed on.
fn rechannel(message: &[u8], channel: u8) -> Option<Vec<u8>> {
    let status = *message.first()?;
    (0x80..0xF0).contains(&status).then(|| {
        let mut out = message.to_vec();
        out[0] = (status & 0xF0) | (channel & 0x0F);
        out
    })
}

/// Whether a controller's message passes the channel filter.
fn heard(message: &[u8], channel: Option<u8>) -> bool {
    channel.is_none_or(|c| message.first().is_some_and(|status| status & 0x0F == c))
}

/// Windows hands over a long SysEx message in pieces of 1024 bytes. Returns a message once it is
/// whole.
fn assemble(partial: &mut Vec<u8>, part: Vec<u8>) -> Option<Vec<u8>> {
    match part.first() {
        // Clock and the like may arrive in the middle.
        Some(0xF8..) => return Some(part),
        Some(0xF0) => *partial = part,
        Some(0..0x80 | 0xF7) if !partial.is_empty() => partial.extend(part),
        // Another message: the rest of the long one is not coming.
        _ => {
            partial.clear();
            return Some(part);
        }
    }
    (partial.last() == Some(&0xF7)).then(|| std::mem::take(partial))
}

/// A port's name without what changes between sessions: ALSA ends it with the client and port
/// numbers, as in `Keystation:Keystation MIDI 1 24:0`.
fn stable_name(name: String, alsa: bool) -> String {
    let numbers = |s: &str| {
        s.split_once(':').is_some_and(|(a, b)| [a, b].iter().all(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit())))
    };
    match name.rsplit_once(' ') {
        Some((head, tail)) if alsa && numbers(tail) => head.to_string(),
        _ => name,
    }
}

/// A controller's name as it is listed and remembered.
fn controller_name(input: &MidiInput, port: &midir::MidiInputPort) -> Option<String> {
    input.port_name(port).ok().map(|n| stable_name(n, cfg!(target_os = "linux")))
}

/// What a channel message means to the keyboard on screen.
fn performance(message: &[u8], from_synth: bool) -> Option<Event> {
    let [status, a, b] = *message else { return None };
    match status & 0xF0 {
        0x90 => Some(Event::Note { from_synth, note: a, on: b > 0 }),
        0x80 => Some(Event::Note { from_synth, note: a, on: false }),
        0xE0 => Some(Event::Bend((((b as i32) << 7 | a as i32) - 8192) as i16)),
        0xB0 if a == 1 => Some(Event::ModWheel(b)),
        0xB0 if a == 123 => Some(Event::NotesOff),
        _ => None,
    }
}

impl Worker {
    fn run(mut self, rx: Receiver<Msg>) {
        self.connect(true);
        loop {
            match rx.recv_timeout(Duration::from_millis(30)) {
                Ok(Msg::Command(c)) => self.command(c),
                Ok(Msg::Midi(generation, m)) if generation == self.generation => {
                    if let Some(whole) = assemble(&mut self.sysex, m) {
                        self.midi(&whole);
                    }
                }
                Ok(Msg::Controller(name, m)) => self.controller(name, &m),
                Ok(Msg::Midi(..)) | Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            self.tick();
        }
    }

    fn command(&mut self, command: Command) {
        if matches!(command, Command::Reconnect) {
            return self.connect(true);
        }
        let command = match command {
            Command::SetControllers(wanted) => {
                self.wanted = wanted;
                self.unopenable.clear();
                return self.poll_controllers(true);
            }
            Command::SetControllerChannel(channel) => {
                if channel != self.channel {
                    self.channel = channel;
                    // Notes held on the old channel would never be released.
                    self.release_notes();
                }
                return;
            }
            Command::Play(message) => {
                if let Some(out) = rechannel(&message, self.rx_channel) {
                    self.transmit(&out);
                }
                return;
            }
            other => other,
        };
        if self.link.is_none() {
            return;
        }
        if self.scan.is_some() {
            if !matches!(command, Command::Scan) {
                (self.events)(Event::Error("Wait for the library read to finish.".into()));
            }
            return;
        }
        let device = self.device;
        match command {
            Command::Reconnect | Command::SetControllers(_) | Command::SetControllerChannel(_) | Command::Play(_) => {}
            Command::Select { bank, prog } => {
                self.bank_cc = Some(bank);
                for m in protocol::select_messages(self.rx_channel, bank, prog) {
                    self.transmit(&m);
                }
                self.refresh = Some(Instant::now() + VERIFY_DELAY);
            }
            Command::Scan => {
                self.refresh = None;
                self.request_bank(0);
            }
            Command::Set { offset, value } => {
                for m in protocol::nrpn(self.rx_channel, offset as u16, params::to_nrpn(offset, value)) {
                    self.transmit(&m);
                }
                if P::FX_TYPE.contains(&offset) {
                    self.refresh = Some(Instant::now() + EFFECT_DELAY);
                }
            }
            Command::SendEdit(program) => {
                self.transmit(&protocol::edit_buffer_dump(device, &program));
                self.refresh = Some(Instant::now() + VERIFY_DELAY);
            }
            Command::ReadEdit => {
                self.transmit(&protocol::edit_buffer_request(device));
            }
            Command::Store { bank, prog, program } => {
                self.transmit(&protocol::program_dump(device, bank, prog, &program));
                std::thread::sleep(Duration::from_millis(150));
                // Read the slot back so the library shows what the synth really holds.
                self.transmit(&protocol::program_request(device, bank, prog));
            }
            Command::ReadGlobals => {
                self.transmit(&protocol::globals_request(device));
            }
            Command::SetGlobals(changes) => {
                self.global_changes.extend(changes);
                self.transmit(&protocol::globals_request(device));
            }
            Command::ReadPattern(n) => {
                self.transmit(&protocol::user_pattern_request(device, n));
            }
            Command::StorePattern(n, pattern) => {
                self.transmit(&protocol::user_pattern_dump(device, n, &pattern));
            }
            Command::ReadEditPattern => {
                self.transmit(&protocol::edit_pattern_request(device));
            }
            Command::SendEditPattern(pattern) => {
                self.transmit(&protocol::edit_pattern_dump(device, &pattern));
            }
            Command::ReadChords => {
                self.transmit(&protocol::chord_request(device, false));
                self.transmit(&protocol::chord_request(device, true));
            }
            // Read back afterwards, so the page shows what the synth really holds.
            Command::StoreChord(chord) => {
                self.transmit(&protocol::chord_dump(device, false, &chord.to_memory()));
                std::thread::sleep(Duration::from_millis(300));
                self.transmit(&protocol::chord_request(device, false));
            }
            Command::StorePolyChords(bank) => {
                if let Some(data) = bank_memory(&bank) {
                    self.transmit(&protocol::chord_dump(device, true, &data));
                    std::thread::sleep(Duration::from_millis(300));
                    self.transmit(&protocol::chord_request(device, true));
                }
            }
        }
    }

    fn midi(&mut self, m: &[u8]) {
        if let Some(event) = performance(m, true) {
            (self.events)(event);
        }
        match *m {
            [status, controller, data] if status & 0xF0 == 0xB0 => {
                if controller == 32 {
                    self.bank_cc = Some(data);
                } else if let Some((parameter, value)) = self.nrpn.feed(controller, data) {
                    if parameter == protocol::NRPN_VOICES {
                        (self.events)(Event::Voices(value));
                    } else if (parameter as usize) <= P::TRANSPOSE {
                        let offset = parameter as usize;
                        (self.events)(Event::Parameter { offset, value: params::from_nrpn(offset, value) });
                        if P::FX_TYPE.contains(&offset) {
                            self.refresh = Some(Instant::now() + EFFECT_DELAY);
                        }
                    }
                }
                return;
            }
            [status, prog] if status & 0xF0 == 0xC0 => {
                if let Some(bank) = self.bank_cc.filter(|&b| (b as usize) < BANKS) {
                    (self.events)(Event::DeviceSelected { bank, prog });
                    self.refresh = Some(Instant::now() + VERIFY_DELAY);
                }
                return;
            }
            _ => {}
        }
        match protocol::parse(m) {
            Some(Reply::Identity { device }) => {
                self.device = device & 0x0F;
                self.transmit(&protocol::app_notify(self.device));
            }
            Some(Reply::App { rx, bank, prog }) => {
                self.rx_channel = rx.saturating_sub(1) & 0x0F;
                if let Some((name, _)) = self.pending.take() {
                    self.bank_cc = Some(bank);
                    (self.events)(Event::Connected(name));
                    (self.events)(Event::DeviceSelected { bank, prog });
                    for request in [
                        protocol::edit_buffer_request(self.device),
                        protocol::globals_request(self.device),
                        protocol::edit_pattern_request(self.device),
                        protocol::chord_request(self.device, false),
                        protocol::chord_request(self.device, true),
                    ] {
                        self.transmit(&request);
                    }
                }
            }
            Some(Reply::Program { bank, prog, program }) => {
                if bank as usize >= BANKS || prog as usize >= PROGRAMS {
                    return;
                }
                (self.events)(Event::Program { bank, prog, program });
                self.scan_received(bank as usize, prog as usize);
            }
            Some(Reply::EditBuffer(program)) => (self.events)(Event::EditBuffer(program)),
            Some(Reply::Globals(mut globals)) => {
                if self.global_changes.is_empty() {
                    return (self.events)(Event::Globals(globals));
                }
                for (offset, value) in std::mem::take(&mut self.global_changes) {
                    if let Some(byte) = globals.0.get_mut(offset) {
                        *byte = value;
                    }
                }
                self.transmit(&protocol::globals_dump(self.device, &globals));
                std::thread::sleep(Duration::from_millis(100));
                self.transmit(&protocol::globals_request(self.device));
                // The receive channel may have changed.
                self.transmit(&protocol::app_notify(self.device));
            }
            Some(Reply::UserPattern { number, pattern }) => (self.events)(Event::UserPattern(number, pattern)),
            Some(Reply::EditPattern(pattern)) => (self.events)(Event::EditPattern(pattern)),
            Some(Reply::Chord(chord)) => (self.events)(Event::Chord(chord)),
            Some(Reply::PolyChords(bank)) => (self.events)(Event::PolyChords(bank)),
            None => {}
        }
    }

    fn controller(&mut self, name: String, m: &[u8]) {
        if !heard(m, self.channel) {
            return;
        }
        let Some(out) = rechannel(m, self.rx_channel) else { return };
        if self.link.is_none() {
            return;
        }
        self.transmit(&out);
        if let Some(event) = performance(&out, false) {
            (self.events)(event);
        }
        match *out.as_slice() {
            [status, _, velocity] if status & 0xF0 == 0x90 && velocity > 0 => {}
            [status, 32, bank] if status & 0xF0 == 0xB0 => self.bank_cc = Some(bank),
            // Performance controls (wheels, pedals, all-notes-off) leave the preset alone.
            [status, controller, _] if status & 0xF0 == 0xB0 => {
                if !matches!(controller, 0 | 1 | 2 | 4 | 11 | 64..=69 | 120..=127) {
                    self.refresh = Some(Instant::now() + KNOB_DELAY);
                }
            }
            [status, prog] if status & 0xF0 == 0xC0 => {
                if let Some(bank) = self.bank_cc.filter(|&b| (b as usize) < BANKS) {
                    (self.events)(Event::DeviceSelected { bank, prog });
                    self.refresh = Some(Instant::now() + VERIFY_DELAY);
                }
            }
            _ => return,
        }
        (self.events)(Event::ControllerInput(name));
    }

    /// Lifts the sustain pedal and stops notes a vanished controller may have left held.
    fn release_notes(&mut self) {
        let status = 0xB0 | (self.rx_channel & 0x0F);
        self.transmit(&[status, 64, 0]);
        self.transmit(&[status, 123, 0]);
        (self.events)(Event::NotesOff);
    }

    fn poll_controllers(&mut self, changed: bool) {
        self.next_poll = Instant::now() + PORT_POLL;
        let Ok(input) = MidiInput::new("DM12 ports") else { return };
        let available: Vec<String> = input
            .ports()
            .iter()
            .filter_map(|p| controller_name(&input, p))
            // The synth's own port would feed back into itself, as would this program's output,
            // which Linux lists among the inputs.
            .filter(|n| !n.to_lowercase().contains("deepmind") && !n.starts_with("DM12 Editor"))
            .collect();
        let mut changed = changed || available != self.available;
        self.available = available;

        let before = self.controllers.len();
        self.controllers.retain(|(n, _)| self.wanted.contains(n) && self.available.contains(n));
        if self.controllers.len() != before {
            self.release_notes();
            changed = true;
        }
        let missing: Vec<String> = self
            .wanted
            .iter()
            .filter(|n| self.available.contains(n) && !self.controllers.iter().any(|(open, _)| open == *n))
            .cloned()
            .collect();
        for name in missing {
            match self.open_controller(&name) {
                Ok(connection) => {
                    self.unopenable.remove(&name);
                    self.controllers.push((name, connection));
                    changed = true;
                }
                Err(e) => {
                    if self.unopenable.insert(name.clone()) {
                        (self.events)(Event::Error(format!("Cannot open {name}: {e}. Another program may be holding it.")));
                    }
                }
            }
        }
        if changed {
            (self.events)(Event::Controllers {
                available: self.available.clone(),
                open: self.controllers.iter().map(|(n, _)| n.clone()).collect(),
            });
        }
    }

    fn open_controller(&self, name: &str) -> Result<MidiInputConnection<()>, String> {
        let mut input = MidiInput::new("DM12 Editor").map_err(|e| e.to_string())?;
        input.ignore(Ignore::All);
        let port = input
            .ports()
            .into_iter()
            .find(|p| controller_name(&input, p).is_some_and(|n| n == name))
            .ok_or("it is gone")?;
        let tx = self.midi_tx.clone();
        let name = name.to_string();
        input
            .connect(
                &port,
                "dm12-controller",
                move |_, m, _| {
                    let _ = tx.send(Msg::Controller(name.clone(), m.to_vec()));
                },
                (),
            )
            .map_err(|e| e.to_string())
    }

    fn scan_received(&mut self, bank: usize, prog: usize) {
        let Some(scan) = &mut self.scan else { return };
        if scan.bank != bank {
            return;
        }
        scan.received[prog] = true;
        scan.deadline = Instant::now() + SCAN_TIMEOUT;
        let count = scan.received.iter().filter(|r| **r).count();
        (self.events)(Event::ScanProgress(bank * PROGRAMS + count));
        if count == PROGRAMS {
            if bank + 1 < BANKS {
                self.request_bank(bank + 1);
            } else {
                self.scan = None;
                (self.events)(Event::ScanDone);
            }
        }
    }

    fn request_bank(&mut self, bank: usize) {
        self.scan = Some(Scan {
            bank,
            received: vec![false; PROGRAMS],
            deadline: Instant::now() + SCAN_TIMEOUT,
        });
        let request = protocol::bank_dump_request(self.device, bank as u8);
        self.transmit(&request);
    }

    fn tick(&mut self) {
        let now = Instant::now();
        if self.scan.as_ref().is_some_and(|s| now > s.deadline) {
            let bank = self.scan.take().map_or(0, |s| s.bank);
            (self.events)(Event::ScanFailed(format!(
                "The synth stopped answering while reading bank {}. Press Rescan to retry.",
                crate::library::bank_letter(bank)
            )));
        }
        if self.refresh.is_some_and(|due| now >= due) {
            self.refresh = None;
            let request = protocol::edit_buffer_request(self.device);
            self.transmit(&request);
        }
        if self.pending.as_ref().is_some_and(|(_, deadline)| now > *deadline) {
            let name = self.pending.take().map(|p| p.0).unwrap_or_default();
            self.drop_link(format!("{name} is not answering. Check the USB connection."));
        }
        if self.link.is_none() && now >= self.next_retry {
            self.connect(false);
        }
        if now >= self.next_poll {
            self.poll_controllers(false);
        }
    }

    fn transmit(&mut self, message: &[u8]) {
        let Some(link) = &mut self.link else { return };
        if let Err(e) = link.out.send(message) {
            self.drop_link(format!("MIDI send failed: {e}"));
        }
    }

    fn drop_link(&mut self, reason: String) {
        self.link = None;
        self.pending = None;
        self.scan = None;
        self.refresh = None;
        self.next_retry = Instant::now() + RETRY_DELAY;
        (self.events)(Event::Disconnected(reason));
    }

    fn connect(&mut self, report: bool) {
        self.link = None;
        self.scan = None;
        self.refresh = None;
        self.pending = None;
        self.global_changes.clear();
        self.bank_cc = None;
        self.generation += 1;
        match self.open() {
            Ok((link, name)) => {
                self.link = Some(link);
                self.pending = Some((name, Instant::now() + IDENTITY_TIMEOUT));
                self.transmit(&protocol::identity_request());
            }
            Err(e) => {
                self.next_retry = Instant::now() + RETRY_DELAY;
                if report {
                    (self.events)(Event::Disconnected(e));
                }
            }
        }
    }

    fn open(&self) -> Result<(Link, String), String> {
        let mut input = MidiInput::new("DM12 Editor").map_err(|e| e.to_string())?;
        input.ignore(Ignore::None);
        let output = MidiOutput::new("DM12 Editor").map_err(|e| e.to_string())?;
        let matches = |name: Result<String, _>| -> Option<String> {
            let name: Result<String, midir::PortInfoError> = name;
            name.ok().filter(|n| n.to_lowercase().contains("deepmind"))
        };
        let (in_port, name) = input
            .ports()
            .into_iter()
            .find_map(|p| matches(input.port_name(&p)).map(|n| (p, n)))
            .ok_or("No DeepMind MIDI input found. Is it on and plugged in over USB?")?;
        let out_port = output
            .ports()
            .into_iter()
            .find(|p| matches(output.port_name(p)).is_some())
            .ok_or("No DeepMind MIDI output found.")?;
        let tx = self.midi_tx.clone();
        let generation = self.generation;
        let input = input
            .connect(
                &in_port,
                "dm12-in",
                move |_, m, _| {
                    let _ = tx.send(Msg::Midi(generation, m.to_vec()));
                },
                (),
            )
            .map_err(|e| format!("Cannot open {name}: {e}. Another program may be holding it."))?;
        let out = output
            .connect(&out_port, "dm12-out")
            .map_err(|e| format!("Cannot open {name}: {e}. Another program may be holding it."))?;
        Ok((Link { out, _input: input }, name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_alsa_port_numbers() {
        let name = || "Keys:Keys MIDI 1 24:0".to_string();
        assert_eq!(stable_name(name(), true), "Keys:Keys MIDI 1");
        assert_eq!(stable_name(name(), false), name());
        assert_eq!(stable_name("Pad 2".to_string(), true), "Pad 2");
    }

    #[test]
    fn the_channel_filter_passes_any_or_one() {
        assert!(heard(&[0x95, 60, 100], None));
        assert!(heard(&[0x95, 60, 100], Some(5)));
        assert!(!heard(&[0x95, 60, 100], Some(4)));
    }

    #[test]
    fn long_messages_are_put_back_together() {
        let mut partial = Vec::new();
        assert_eq!(assemble(&mut partial, vec![0xF0, 1, 2]), None);
        assert_eq!(assemble(&mut partial, vec![0xF8]), Some(vec![0xF8]));
        assert_eq!(assemble(&mut partial, vec![3, 0xF7]), Some(vec![0xF0, 1, 2, 3, 0xF7]));
        assert_eq!(assemble(&mut partial, vec![0x90, 60, 1]), Some(vec![0x90, 60, 1]));
    }

    #[test]
    fn channel_messages_light_the_keyboard() {
        assert!(matches!(performance(&[0x93, 60, 9], true), Some(Event::Note { note: 60, on: true, from_synth: true })));
        assert!(matches!(performance(&[0x93, 60, 0], false), Some(Event::Note { on: false, .. })));
        assert!(matches!(performance(&[0xE0, 0, 64], false), Some(Event::Bend(0))));
        assert!(performance(&[0xF8], false).is_none());
    }

    #[test]
    fn controller_messages_move_to_the_synth_channel() {
        assert_eq!(rechannel(&[0x90, 60, 100], 3), Some(vec![0x93, 60, 100]));
        assert_eq!(rechannel(&[0xE9, 0, 64], 3), Some(vec![0xE3, 0, 64]));
        assert_eq!(rechannel(&[0xF8], 3), None);
        assert_eq!(rechannel(&[0xF0, 1, 0xF7], 3), None);
        assert_eq!(rechannel(&[], 3), None);
    }
}