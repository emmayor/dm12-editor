#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod browser;
mod chords;
mod fx;
mod fx_page;
mod fonts;
mod fx_rack;
mod help;
mod help_figures;
mod help_page;
mod library;
mod manager;
mod midi;
mod mod_page;
mod modulate;
mod params;
mod piano;
mod play;
mod prefs;
mod protocol;
mod save_to;
mod seq_page;
mod settings;
mod synth_page;
mod theme;
mod update;
mod widgets;

use eframe::egui::{self, Color32, FontId, RichText, Sense};
use help::Help;
use library::{bank_letter, slot_label, Filter, Library, LocalBank, Sort, SLOTS};
use midi::{Command, Event};
use params::P;
use protocol::{Globals, Pattern, Program, CATEGORIES, PROGRAMS};
use seq_page::PatternAction;
use std::collections::BTreeSet;
use theme::pal;
use widgets::Ed;

/// Local bank that collects presets overwritten on the synth.
const REPLACED_BANK: &str = "Replaced presets";

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Browser,
    Synth,
    Modulation,
    Effects,
    Sequencer,
    Arpeggiator,
    Chords,
    Manager,
    Play,
    Settings,
    Help,
}

const PAGES: [(Page, &str); 11] = [
    (Page::Browser, "Browser"),
    (Page::Synth, "Synth"),
    (Page::Modulation, "Modulation"),
    (Page::Effects, "Effects"),
    (Page::Sequencer, "Sequencer"),
    (Page::Arpeggiator, "Arpeggiator"),
    (Page::Chords, "Chords"),
    (Page::Manager, "Manager"),
    (Page::Play, "Play"),
    (Page::Settings, "Settings"),
    (Page::Help, "Help"),
];

/// Something destructive, held until the user confirms it.
enum Pending {
    StoreChord(chords::Chord),
    StoreBank(Vec<chords::Chord>),
    Store(Vec<(usize, Program)>),
    SavePattern(u8, Pattern),
    DeleteBank(usize),
    ClearSlot(usize, usize),
}

struct App {
    library: Library,
    midi: midi::Handle,
    page: Page,

    // Browser
    search: String,
    categories: BTreeSet<u8>,
    banks: BTreeSet<usize>,
    /// The sidebar filters by bank instead of by category.
    by_bank: bool,
    favorites_only: bool,
    sort: Sort,
    save_to: Option<save_to::Dialog>,

    // Top bar arrows
    /// They step within a category instead of within a bank.
    nav_by_category: bool,
    /// A bank or category chosen on the top bar, and the preset that was current then.
    nav_pick: Option<(Option<usize>, usize)>,
    selected: Option<usize>,
    scroll_to_selected: bool,
    scroll_offset: f32,
    viewport_height: f32,

    // Editor
    edit: Option<Program>,
    name_field: String,
    pattern: Option<Pattern>,
    pattern_slot: u8,
    /// The topic open on the Help page.
    help_topic: usize,
    globals: Option<Globals>,
    voices: u16,
    /// Name we expect the synth to report after selecting a preset.
    expected: Option<String>,

    manager: manager::State,
    confirm: Option<(String, Pending)>,

    prefs: prefs::Prefs,
    play: play::State,
    piano: piano::State,
    update: update::State,
    chords: chords::State,

    port: Option<String>,
    scanning: Option<usize>,
    unsaved_library: bool,
    status: String,
    warning: bool,
}

impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        let prefs = prefs::Prefs::load();
        theme::apply(&cc.egui_ctx, prefs.theme);
        fonts::apply(&cc.egui_ctx, &prefs.fonts);
        cc.egui_ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = egui::vec2(browser::GAP, browser::GAP);
            style.interaction.selectable_labels = false;
        });
        let ctx = cc.egui_ctx.clone();
        let mut app = Self {
            prefs,
            play: play::State::new(),
            piano: Default::default(),
            update: Default::default(),
            chords: Default::default(),
            library: Library::load(),
            midi: midi::spawn(move || ctx.request_repaint()),
            page: Page::Browser,
            search: String::new(),
            categories: BTreeSet::new(),
            banks: BTreeSet::new(),
            by_bank: false,
            favorites_only: false,
            sort: Sort::Slot,
            save_to: None,
            nav_by_category: false,
            nav_pick: None,
            selected: None,
            scroll_to_selected: false,
            scroll_offset: 0.0,
            viewport_height: 0.0,
            edit: None,
            name_field: String::new(),
            pattern: None,
            pattern_slot: 0,
            help_topic: 0,
            globals: None,
            voices: 0,
            expected: None,
            manager: manager::State::default(),
            confirm: None,
            port: None,
            scanning: None,
            unsaved_library: false,
            status: "Looking for the synth…".into(),
            warning: false,
        };
        app.send_controller_channel();
        app.midi.send(Command::SetControllers(app.prefs.controllers.clone()));
        app.restart_monitor();
        if app.prefs.check_updates {
            app.check_for_updates(&cc.egui_ctx);
        }
        app
    }

    fn set_status(&mut self, text: impl Into<String>, warning: bool) {
        self.status = text.into();
        self.warning = warning;
    }

    fn ready(&self) -> bool {
        self.port.is_some() && self.scanning.is_none()
    }

    fn start_scan(&mut self) {
        if self.ready() {
            self.scanning = Some(0);
            self.set_status("Reading presets from the synth…", false);
            self.midi.send(Command::Scan);
        }
    }

    fn save_library(&mut self) {
        self.unsaved_library = false;
        if let Err(e) = self.library.save() {
            self.set_status(format!("Could not save the library: {e}"), true);
        }
    }

    fn set_edit(&mut self, program: Program) {
        self.name_field = program.name();
        self.edit = Some(program);
    }

    /// Replaces the synth's edit buffer (the stored presets are not touched).
    fn audition(&mut self, program: Program) {
        self.midi.send(Command::SendEdit(program.clone()));
        self.set_edit(program);
    }

    fn load_preset(&mut self, slot: usize) {
        let Some(program) = self.library.programs[slot].clone() else { return };
        let name = program.name();
        self.selected = Some(slot);
        // A group picked on the top bar was for the preset being left.
        self.nav_pick = None;
        if self.ready() {
            self.set_status(format!("Loaded {}  {name}", slot_label(slot)), false);
            self.midi.send(Command::Select {
                bank: (slot / PROGRAMS) as u8,
                prog: (slot % PROGRAMS) as u8,
            });
            self.expected = Some(name);
            self.set_edit(program);
        }
    }

    fn toggle_favorite(&mut self, slot: usize) {
        if !self.library.favorites.remove(&slot) {
            self.library.favorites.insert(slot);
        }
        self.save_library();
    }

    /// Writes presets to synth slots, keeping a copy of whatever they replace.
    fn store(&mut self, writes: Vec<(usize, Program)>) {
        let mut replaced = 0;
        for (slot, program) in &writes {
            let Some(old) = self.library.programs[*slot].clone() else { continue };
            if old != *program {
                self.keep_replaced(&old);
                replaced += 1;
            }
        }
        if replaced > 0 {
            self.save_library();
        }
        self.set_status(format!("Writing {} preset(s) to the synth…", writes.len()), false);
        for (slot, program) in writes {
            self.midi.send(Command::Store {
                bank: (slot / PROGRAMS) as u8,
                prog: (slot % PROGRAMS) as u8,
                program,
            });
        }
    }

    fn keep_replaced(&mut self, old: &Program) {
        let banks = &mut self.library.banks;
        let found = banks
            .iter()
            .position(|b| b.name.starts_with(REPLACED_BANK) && b.presets.iter().any(Option::is_none));
        let index = found.unwrap_or_else(|| {
            let n = banks.iter().filter(|b| b.name.starts_with(REPLACED_BANK)).count();
            banks.push(LocalBank::new(format!("{REPLACED_BANK} {}", n + 1)));
            banks.len() - 1
        });
        if let Some(free) = banks[index].presets.iter().position(Option::is_none) {
            banks[index].set(free, Some(old));
        }
    }

    fn handle_events(&mut self) {
        while let Ok(event) = self.midi.events.try_recv() {
            match event {
                Event::Connected(name) => {
                    self.set_status(format!("Connected to {name}"), false);
                    self.port = Some(name);
                    if !self.library.is_complete() {
                        self.start_scan();
                    }
                }
                Event::Disconnected(reason) => {
                    self.port = None;
                    self.scanning = None;
                    self.voices = 0;
                    self.piano.silence();
                    self.set_status(reason, true);
                }
                Event::Program { bank, prog, program } => {
                    let slot = bank as usize * PROGRAMS + prog as usize;
                    self.library.programs[slot] = Some(program);
                    self.unsaved_library = true;
                }
                Event::ScanProgress(n) => self.scanning = Some(n),
                Event::ScanDone => {
                    self.scanning = None;
                    self.set_status(format!("Read {SLOTS} presets."), false);
                    self.save_library();
                    self.midi.send(Command::ReadEdit);
                }
                Event::ScanFailed(reason) => {
                    self.scanning = None;
                    self.set_status(reason, true);
                    self.save_library();
                }
                Event::EditBuffer(program) => {
                    if let Some(expected) = self.expected.take() {
                        if expected != program.name() {
                            self.set_status(
                                format!(
                                    "The synth has \"{}\" loaded, not \"{expected}\". Set PROG-CHANGE to RX or RX-TX under Settings.",
                                    program.name()
                                ),
                                true,
                            );
                        }
                    }
                    self.set_edit(program);
                }
                Event::DeviceSelected { bank, prog } => {
                    let slot = bank as usize * PROGRAMS + prog as usize;
                    if self.selected != Some(slot) {
                        self.selected = Some(slot);
                        self.scroll_to_selected = true;
                        self.expected = None;
                    }
                }
                Event::Parameter { offset, value } => {
                    if let Some(edit) = &mut self.edit {
                        edit.set(offset, value);
                        if (P::NAME..P::CATEGORY).contains(&offset) {
                            self.name_field = edit.name();
                        }
                    }
                }
                Event::Voices(voices) => self.voices = voices,
                Event::Globals(globals) => self.globals = Some(globals),
                Event::UserPattern(n, pattern) => {
                    self.set_status(format!("Loaded User-{} pattern.", n + 1), false);
                    self.midi.send(Command::SendEditPattern(pattern.clone()));
                    self.pattern = Some(pattern);
                }
                Event::EditPattern(pattern) => self.pattern = Some(pattern),
                Event::Error(e) => self.set_status(e, true),
                Event::Note { from_synth, note, on } => {
                    let held = if from_synth { &mut self.piano.synth } else { &mut self.piano.controller };
                    if on {
                        held.insert(note);
                    } else {
                        held.remove(&note);
                    }
                }
                Event::Bend(bend) => self.piano.bend = bend,
                Event::ModWheel(value) => self.piano.modulation = value,
                Event::NotesOff => self.piano.silence(),
                Event::Chord(chord) => self.chords.read_chord(chord),
                Event::PolyChords(bank) => self.chords.read_bank(bank),
                Event::Controllers { available, open } => {
                    self.play.available = available;
                    self.play.open = open;
                }
                Event::ControllerInput(name) => {
                    self.play.activity.insert(name, std::time::Instant::now());
                }
            }
        }
    }

    /// Sends the parameters changed by the editor pages this frame.
    fn apply_changes(&mut self, changes: Vec<usize>) {
        let Some(edit) = &self.edit else { return };
        for offset in &changes {
            self.midi.send(Command::Set { offset: *offset, value: edit.get(*offset) });
        }
        // Choosing another arpeggiator pattern changes what the editor shows.
        if changes.contains(&162) {
            self.midi.send(Command::ReadEditPattern);
        }
    }

    fn edit_page(&mut self, ui: &mut egui::Ui) {
        let ready = self.ready();
        let Some(edit) = &mut self.edit else {
            ui.centered_and_justified(|ui| {
                ui.label(RichText::new("Waiting for the current preset from the synth…").weak())
            });
            return;
        };
        let mut changes = Vec::new();
        let mut action = None;
        let mut swap = None;
        let stored_vca = self.globals.as_ref().and_then(|g| g.0.get(47).copied());
        let mut vca_mode = stored_vca;
        let fx_views = (self.prefs.fx_list, self.prefs.fx_one_knob, self.prefs.fx_by_type);
        ui.add_enabled_ui(ready, |ui| {
            let mut ed = Ed { p: edit, changes: &mut changes };
            match self.page {
                Page::Synth => synth_page::show(ui, &mut ed, &mut vca_mode),
                Page::Modulation => mod_page::show(ui, &mut ed, self.selected),
                Page::Effects => {
                    let prefs = &mut self.prefs;
                    swap = fx_page::show(ui, &mut ed, &mut prefs.fx_list, &mut prefs.fx_one_knob, &mut prefs.fx_by_type);
                }
                Page::Sequencer => seq_page::sequencer(ui, &mut ed),
                Page::Arpeggiator => {
                    action = seq_page::arpeggiator(ui, &mut ed, self.pattern.as_mut(), &mut self.pattern_slot);
                }
                Page::Browser | Page::Manager | Page::Play | Page::Settings | Page::Chords | Page::Help => {}
            }
        });
        self.apply_changes(changes);
        // Sent as a whole preset, so the synth never holds a half-moved effect.
        if let (Some((a, b)), Some(mut program)) = (swap, self.edit.clone()) {
            fx_rack::swap_slots(&mut program, a, b);
            self.audition(program);
        }
        if (self.prefs.fx_list, self.prefs.fx_one_knob, self.prefs.fx_by_type) != fx_views {
            self.save_prefs();
        }
        if let Some(mode) = vca_mode.filter(|_| vca_mode != stored_vca) {
            if let Some(g) = &mut self.globals {
                g.0[47] = mode;
            }
            self.midi.send(Command::SetGlobals(vec![(47, mode)]));
        }
        match action {
            Some(PatternAction::Edited) => {
                if let Some(p) = &self.pattern {
                    self.midi.send(Command::SendEditPattern(p.clone()));
                }
            }
            Some(PatternAction::Load(n)) => self.midi.send(Command::ReadPattern(n)),
            Some(PatternAction::Save(n)) => {
                if let Some(p) = &self.pattern {
                    self.confirm = Some((
                        format!("Overwrite User-{} pattern on the synth?", n + 1),
                        Pending::SavePattern(n, p.clone()),
                    ));
                }
            }
            Some(PatternAction::Reload) => self.midi.send(Command::ReadEditPattern),
            None => {}
        }
    }

    fn nav_bar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        let width_id = egui::Id::unique("status width");
        let mut beside = true;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("DM12").family(fonts::title()).strong().size(20.0).color(pal().accent));
            for (page, name) in PAGES {
                let tab = ui.selectable_value(&mut self.page, page, RichText::new(name).size(15.0)).help(help::page(name));
                // Settings can be changed on the synth itself, so fetch them again.
                if tab.clicked() && page == Page::Chords && self.ready() {
                    self.read_chords();
                }
                if tab.clicked() && page == Page::Play {
                    self.open_play_page();
                }
                if tab.clicked() && matches!(page, Page::Synth | Page::Settings) && self.ready() {
                    self.midi.send(Command::ReadGlobals);
                }
            }
            // The status goes beside the tabs while it fits, going by how wide it was last drawn.
            beside = ui.max_rect().right() - ui.cursor().left() >= ui.data(|d| d.get_temp(width_id)).unwrap_or(480.0);
            if beside {
                self.status_cluster(ui, width_id);
            }
        });
        if !beside {
            ui.horizontal(|ui| self.status_cluster(ui, width_id));
        }        ui.separator();
        self.current_bar(ui);
        ui.add_space(4.0);
    }

    /// Connection and voices, at the right end of the line.
    fn status_cluster(&mut self, ui: &mut egui::Ui, width_id: egui::Id) {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.port.is_none() && ui.button("Reconnect").help("Look for the synth again.").clicked() {
                    self.midi.send(Command::Reconnect);
                }
                let (dot, text) = match &self.port {
                    Some(name) => (Color32::from_rgb(90, 210, 110), name.as_str()),
                    None => (Color32::from_rgb(230, 80, 80), "Not connected"),
                };
                ui.label(text).help("The MIDI port the synth is connected on.");
                let (rect, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 5.0, dot);
                ui.add_space(12.0);
                voice_leds(ui, self.voices);
                if let Some(version) = self.update.available() {
                    let text = RichText::new(format!("Update {version}")).color(pal().accent);
                    ui.add_space(12.0);
                    if ui.button(text).help("A newer version is out. Get it in Settings.").clicked() {
                        self.page = Page::Settings;
                    }
                }
            let width = ui.min_rect().width();
            ui.data_mut(|d| d.insert_temp(width_id, width));
        });
    }

    /// The preset in the edit buffer: rename, recategorise, save.
    fn current_bar(&mut self, ui: &mut egui::Ui) {
        let ready = self.ready();
        let Some(edit) = self.edit.clone() else {
            ui.label(RichText::new("No preset loaded").weak());
            return;
        };
        let stored = self.selected.and_then(|s| self.library.programs[s].as_ref());
        let modified = stored.is_some_and(|p| *p != edit);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("CURRENT").small().weak());
            self.nav_controls(ui, ready);
            let slot_text = self.selected.map_or("—".into(), slot_label);
            ui.label(RichText::new(slot_text).monospace().size(14.0));
            // What follows edits or saves the preset; what came before only chooses one.
            ui.separator();
            ui.scope(|ui| {
                if !ready {
                    ui.disable();
                }
                let name = ui.add(
                    egui::TextEdit::singleline(&mut self.name_field)
                        .id_salt("name")
                        .char_limit(params::NAME_LEN)
                        .desired_width(150.0),
                );
                let name = name.help("Name of the preset. Press Enter to apply, then Save to keep it.");
                if name.lost_focus() && self.name_field.trim_end() != edit.name() {
                    let mut renamed = edit.clone();
                    renamed.set_name(&self.name_field);
                    self.audition(renamed);
                }                let mut category = edit.category();
                egui::ComboBox::from_id_salt("category")
                    .height(420.0)
                    .selected_text(CATEGORIES[category as usize])
                    .show_ui(ui, |ui| {
                        for (i, name) in CATEGORIES.iter().enumerate() {
                            ui.selectable_value(&mut category, i as u8, *name);
                        }
                    }).response.help("Category of this preset.");
                if category != edit.category() {
                    let mut changes = Vec::new();
                    if let Some(p) = &mut self.edit {
                        Ed { p, changes: &mut changes }.set(P::CATEGORY, category);
                    }
                    self.apply_changes(changes);
                }
                if let Some(slot) = self.selected {
                    let favorite = self.library.favorites.contains(&slot);
                    if ui.selectable_label(favorite, if favorite { "★" } else { "☆" }).help("Mark or unmark this preset as a favorite.").clicked() {
                        self.toggle_favorite(slot);
                    }
                    if ui.button("Save").help("Write this preset to its slot on the synth, after asking.").clicked() {
                        self.ask_store(slot, edit.clone());
                    }
                    if ui.button("Revert").help("Discard your changes and reload the stored preset.").clicked() {
                        self.load_preset(slot);
                    }
                }
                if ui.button("Save To\u{2026}").help("Write this preset to another bank and slot.").clicked() {
                    self.open_save_to();
                }
                if ui.button("Reset").help("Start from the default program. Nothing is saved until you choose to.").clicked() {
                    self.audition(Program::init());
                }
            });
            if modified {
                ui.label(RichText::new("● modified").color(pal().warn));
            }
        });
    }

    fn ask_store(&mut self, slot: usize, program: Program) {
        let old = self.library.programs[slot].as_ref().map_or_else(String::new, |p| p.name());
        self.confirm = Some((
            format!(
                "Overwrite {} \"{old}\" on the synth with \"{}\"?\nThe old preset is kept in the local bank \"{REPLACED_BANK}\".",
                slot_label(slot),
                program.name()
            ),
            Pending::Store(vec![(slot, program)]),
        ));
    }

    fn confirm_dialog(&mut self, ctx: &egui::Context) {
        let Some((message, _)) = &self.confirm else { return };
        let mut answer = None;
        let modal = egui::Modal::new(egui::Id::unique("confirm")).show(ctx, |ui| {
            ui.set_max_width(420.0);
            ui.label(message);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Yes, do it").help("Go ahead.").clicked() {
                    answer = Some(true);
                }
                if ui.button("Cancel").help("Leave everything as it is.").clicked() {
                    answer = Some(false);
                }
            });
        });
        if modal.should_close() {
            answer = answer.or(Some(false));
        }
        let Some(yes) = answer else { return };
        let Some((_, pending)) = self.confirm.take() else { return };
        if !yes {
            return;
        }
        match pending {
            Pending::StoreChord(chord) => {
                // Forget the old reading so that the one coming back is taken.
                self.chords.stored_chord = self.chords.chord.clone();
                self.midi.send(Command::StoreChord(chord));
                self.set_status("Sent the chord to the synth.", false);
            }
            Pending::StoreBank(bank) => {
                self.chords.stored_bank = self.chords.bank.clone();
                self.midi.send(Command::StorePolyChords(bank));
                self.set_status("Sent the poly chord bank to the synth.", false);
            }
            Pending::Store(writes) => self.store(writes),
            Pending::SavePattern(n, pattern) => {
                self.midi.send(Command::StorePattern(n, pattern));
                self.set_status(format!("Saved User-{} pattern.", n + 1), false);
            }
            Pending::DeleteBank(i) => {
                if i < self.library.banks.len() {
                    self.library.banks.remove(i);
                    self.manager.bank_removed(i);
                    self.save_library();
                }
            }
            Pending::ClearSlot(bank, i) => {
                if let Some(b) = self.library.banks.get_mut(bank) {
                    b.set(i, None);
                    self.save_library();
                }
            }
        }
    }

    /// The progress bar, and the space where `status_line` writes once the page has been drawn.
    fn status_bar(&mut self, ui: &mut egui::Ui) -> egui::Rect {
        ui.horizontal(|ui| {
            if let Some(n) = self.scanning {
                ui.add(
                    egui::ProgressBar::new(n as f32 / SLOTS as f32)
                        .desired_width(220.0)
                        .text(format!("{n} / {SLOTS}")),
                )
                .help("Reading the presets from the synth.");
            }
            let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
            let mut rect = ui.allocate_exact_size(size, Sense::hover()).0;
            let icon = egui::Rect::from_min_max(egui::pos2(rect.right() - 26.0, rect.top()), rect.max);
            rect.max.x = icon.left() - 10.0;
            self.keyboard_toggle(ui, icon);
            rect
        })
        .inner
    }

    /// A small keyboard that shows or hides the one along the bottom.
    fn keyboard_toggle(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        let response = ui.interact(rect, egui::Id::unique("keyboard-toggle"), Sense::click());
        let response = response.help("Show or hide the keyboard at the bottom.");
        let ink = match (response.hovered(), self.prefs.hide_keyboard) {
            (true, _) => pal().text,
            (false, false) => pal().accent,
            (false, true) => pal().weak,
        };
        let body = egui::Rect::from_center_size(rect.center(), egui::vec2(22.0, 14.0));
        let painter = ui.painter();
        painter.rect_stroke(body, 2.0, egui::Stroke::new(1.3, ink), egui::StrokeKind::Inside);
        for i in 1..4 {
            let x = body.left() + body.width() * i as f32 / 4.0;
            painter.line_segment([egui::pos2(x, body.top()), egui::pos2(x, body.bottom())], egui::Stroke::new(1.0, ink));
            let black = egui::Rect::from_min_max(egui::pos2(x - 1.8, body.top()), egui::pos2(x + 1.8, body.center().y + 1.0));
            painter.rect_filled(black, 0.0, ink);
        }
        if response.clicked() {
            self.prefs.hide_keyboard = !self.prefs.hide_keyboard;
            self.save_prefs();
        }
    }

    /// The status message on the left, and help for the hovered control on the right.
    fn status_line(&self, ui: &egui::Ui, rect: egui::Rect, help: String) {
        let color = if self.warning { pal().warn } else { ui.visuals().text_color() };
        let line = |text: &str, color: Color32, width: f32| {
            let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), FontId::proportional(13.0), color);
            job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
            ui.painter().layout_job(job)
        };
        // Help comes first: a long status gives up all but a third of the line to it.
        let help_width = line(&help, pal().weak, f32::INFINITY).size().x;
        let status_width = line(&self.status, color, f32::INFINITY).size().x.min(rect.width() / 3.0);
        let help = line(&help, ui.visuals().text_color(), help_width.min(rect.width() - status_width - 24.0));
        let gap = if help.size().x > 0.0 { 24.0 } else { 0.0 };
        let status = line(&self.status, color, rect.width() - help.size().x - gap);
        let y = |height: f32| rect.center().y - height * 0.5;
        let at = egui::pos2(rect.left(), y(status.size().y));
        ui.painter().galley(at, status, color);
        let at = egui::pos2(rect.right() - help.size().x, y(help.size().y));
        ui.painter().galley(at, help, color);
    }
}

fn voice_leds(ui: &mut egui::Ui, voices: u16) {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(12.0 * 13.0, 12.0), Sense::hover());
    for i in 0..12 {
        let center = rect.left_center() + egui::vec2(6.0 + i as f32 * 13.0, 0.0);
        let color = if voices & (1 << i) != 0 { pal().accent } else { pal().dim };
        ui.painter().circle_filled(center, 4.5, color);
    }
    response.help("Voices: lit for each of the 12 voices that is sounding.");
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.handle_events();
        self.watch_monitor(ui.ctx());
        self.poll_update(ui.ctx());
        // Presets written one by one are saved once the replies have settled.
        if self.unsaved_library && self.scanning.is_none() {
            self.save_library();
        }

        egui::Panel::top("nav").show(ui, |ui| self.nav_bar(ui));
        let status = egui::Panel::bottom("status").show(ui, |ui| self.status_bar(ui)).inner;
        if !self.prefs.hide_keyboard {
            egui::Panel::bottom("piano").show(ui, |ui| self.piano_bar(ui));
        }
        match self.page {
            Page::Browser => self.browser(ui),
            Page::Help => help_page::show(ui, &mut self.help_topic),
            Page::Manager => {
                egui::CentralPanel::default().show(ui, |ui| self.manager_page(ui));
            }
            Page::Settings => {
                egui::CentralPanel::default().show(ui, |ui| self.settings_page(ui));
            }
            Page::Play => {
                egui::CentralPanel::default().show(ui, |ui| self.play_page(ui));
            }
            Page::Chords => {
                egui::CentralPanel::default().show(ui, |ui| self.chords_page(ui));
            }
            _ => {
                egui::CentralPanel::default().show(ui, |ui| self.edit_page(ui));
            }
        }
        let ctx = ui.ctx().clone();
        self.save_to_dialog(&ctx);
        self.confirm_dialog(&ctx);
        // Last, so that it has what the pointer is on in this very frame.
        self.status_line(ui, status, help::take(&ctx));
    }
}

fn main() -> eframe::Result {
    library::adopt_old_files();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("DM12 Editor")
            // Ties the window to its launcher and icon on Linux.
            .with_app_id("dm12-editor")
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon/icon.png")).unwrap_or_default())
            .with_inner_size([1280.0, 860.0])
            .with_min_inner_size([900.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native("dm12-browser", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
