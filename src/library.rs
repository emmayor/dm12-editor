//! Local copy of the synth's presets, local banks and favorites, saved next to the executable.

use crate::protocol::{self, Program, Reply, BANKS, PROGRAMS, PROGRAM_LEN};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub const SLOTS: usize = BANKS * PROGRAMS;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    presets: Vec<(usize, Vec<u8>)>,
    favorites: BTreeSet<usize>,
    banks: Vec<LocalBank>,
}

/// A bank kept on this computer. Always `PROGRAMS` entries; `None` is an empty slot.
#[derive(Clone, Serialize, Deserialize)]
pub struct LocalBank {
    pub name: String,
    pub presets: Vec<Option<Vec<u8>>>,
}

impl LocalBank {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), presets: vec![None; PROGRAMS] }
    }

    pub fn get(&self, i: usize) -> Option<Program> {
        self.presets[i].clone().filter(|d| d.len() == PROGRAM_LEN).map(Program)
    }

    pub fn set(&mut self, i: usize, program: Option<&Program>) {
        self.presets[i] = program.map(|p| p.0.clone());
    }

    /// Program dumps addressed to their position, ready to be written as a .syx file.
    pub fn to_syx(&self) -> Vec<u8> {
        (0..PROGRAMS)
            .filter_map(|i| self.get(i).map(|p| protocol::program_dump(0, 0, i as u8, &p)))
            .flatten()
            .collect()
    }

    /// Reads program and edit-buffer dumps from a .syx file, keeping program numbers when free.
    pub fn from_syx(name: impl Into<String>, bytes: &[u8]) -> Vec<Self> {
        let name = name.into();
        let mut banks: Vec<Self> = Vec::new();
        let messages = bytes.split_inclusive(|&b| b == 0xF7);
        for message in messages {
            let start = message.iter().position(|&b| b == 0xF0).unwrap_or(message.len());
            let (bank, prog, program) = match protocol::parse(&message[start..]) {
                Some(Reply::Program { bank, prog, program }) => (bank, Some(prog as usize), program),
                Some(Reply::EditBuffer(program)) => (0, None, program),
                _ => continue,
            };
            let title = format!("{name} {}", bank_letter(bank as usize % BANKS));
            let index = match banks.iter().position(|b| b.name == title) {
                Some(i) => i,
                None => {
                    banks.push(Self::new(title));
                    banks.len() - 1
                }
            };
            let free = |b: &Self, i: usize| b.presets.get(i).is_some_and(Option::is_none);
            let slot = prog
                .filter(|&p| free(&banks[index], p))
                .or_else(|| (0..PROGRAMS).find(|&i| free(&banks[index], i)));
            if let Some(slot) = slot {
                banks[index].set(slot, Some(&program));
            }
        }
        banks
    }
}

pub struct Library {
    pub programs: Vec<Option<Program>>,
    pub favorites: BTreeSet<usize>,
    pub banks: Vec<LocalBank>,
    path: PathBuf,
}

pub fn bank_letter(bank: usize) -> char {
    (b'A' + bank as u8) as char
}

/// "A-001" style label, as shown on the synth.
pub fn slot_label(slot: usize) -> String {
    format!("{}-{:03}", bank_letter(slot / PROGRAMS), slot % PROGRAMS + 1)
}

/// The folder the program is in.
fn program_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| ".".into())
}

/// The folder the system gives programs for a user's data. `var` reads an environment variable.
fn user_data(os: &str, var: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    let set = |name| var(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    match os {
        "windows" => set("APPDATA"),
        "macos" => set("HOME").map(|home| home.join("Library/Application Support")),
        // Linux and the like, where XDG says to ignore a relative path.
        _ => set("XDG_DATA_HOME")
            .filter(|dir| dir.has_root())
            .or_else(|| set("HOME").map(|home| home.join(".local/share"))),
    }
}

/// Where presets, banks and settings are kept: a `DM12 Editor` folder in the user's data folder,
/// so that they survive updates and uninstalling, and the program can sit in a folder it may not
/// write to.
pub fn data_dir() -> PathBuf {
    let Some(base) = user_data(std::env::consts::OS, |name| std::env::var_os(name)) else {
        return program_dir();
    };
    let dir = base.join("DM12 Editor");
    match std::fs::create_dir_all(&dir) {
        Ok(()) => dir,
        Err(_) => program_dir(),
    }
}

/// Earlier builds kept their files beside the program. Copies across any that the data folder
/// does not have yet, leaving the originals where they are.
pub fn adopt_old_files() {
    adopt(&program_dir(), &data_dir());
}

fn adopt(from: &Path, to: &Path) {
    for name in ["dm12-editor.json", "dm12-prefs.json", "dm12-library.json"] {
        let (old, new) = (from.join(name), to.join(name));
        if old.is_file() && !new.exists() {
            // Through a temporary file, so that half a copy is never taken for the real one.
            let temp = new.with_extension("json.tmp");
            if std::fs::copy(&old, &temp).is_ok() {
                let _ = std::fs::rename(&temp, &new);
            }
        }
    }
}

/// The order presets are listed in.
#[derive(Clone, Copy, PartialEq)]
pub enum Sort {
    Slot,
    Name,
    /// Grouped by category, in slot order within each.
    Category,
}

pub struct Filter<'a> {
    pub search: &'a str,
    /// Empty means every category.
    pub categories: &'a BTreeSet<u8>,
    /// Empty means every bank.
    pub banks: &'a BTreeSet<usize>,
    pub favorites_only: bool,
    pub sort: Sort,
}

pub struct Filtered {
    pub slots: Vec<usize>,
    /// Matches per category, ignoring the category selection.
    pub categories: [usize; protocol::CATEGORIES.len()],
    /// Matches per bank, ignoring the bank selection.
    pub banks: [usize; BANKS],
}

impl Library {
    pub fn load() -> Self {
        let path = data_dir().join("dm12-editor.json");
        if path.exists() {
            return Self::load_from(path);
        }
        // Carry favorites over from the earlier preset browser, leaving its file alone.
        let mut library = Self::load_from_readonly(data_dir().join("dm12-library.json"));
        library.path = path;
        library
    }

    fn load_from_readonly(path: PathBuf) -> Self {
        let favorites = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Stored>(&bytes).ok())
            .map_or_else(BTreeSet::new, |s| s.favorites);
        Self { programs: vec![None; SLOTS], favorites, banks: Vec::new(), path }
    }

    pub fn load_from(path: PathBuf) -> Self {
        let stored: Stored = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|_| {
                // Keep the unreadable file around so favorites are not silently lost.
                let _ = std::fs::rename(&path, path.with_extension("json.bad"));
                Stored::default()
            }),
            Err(_) => Stored::default(),
        };
        let mut programs = vec![None; SLOTS];
        for (slot, data) in stored.presets {
            if slot < SLOTS && data.len() == PROGRAM_LEN {
                programs[slot] = Some(Program(data));
            }
        }
        let mut banks = stored.banks;
        for bank in &mut banks {
            bank.presets.resize(PROGRAMS, None);
        }
        Self { programs, favorites: stored.favorites, banks, path }
    }

    pub fn save(&self) -> std::io::Result<()> {
        let stored = Stored {
            presets: self
                .programs
                .iter()
                .enumerate()
                .filter_map(|(i, p)| p.as_ref().map(|p| (i, p.0.clone())))
                .collect(),
            favorites: self.favorites.clone(),
            banks: self.banks.clone(),
        };
        let temp = self.path.with_extension("json.tmp");
        std::fs::write(&temp, serde_json::to_vec(&stored)?)?;
        std::fs::rename(temp, &self.path)
    }

    pub fn is_complete(&self) -> bool {
        self.programs.iter().all(Option::is_some)
    }

    pub fn filtered(&self, f: &Filter) -> Filtered {
        let needle = f.search.trim().to_lowercase();
        let mut found = Filtered { slots: Vec::new(), categories: [0; protocol::CATEGORIES.len()], banks: [0; BANKS] };
        for (i, p) in self.programs.iter().enumerate() {
            let Some(p) = p else { continue };
            if (f.favorites_only && !self.favorites.contains(&i))
                || (!needle.is_empty() && !p.name().to_lowercase().contains(&needle))
            {
                continue;
            }
            let bank = i / PROGRAMS;
            let in_bank = f.banks.is_empty() || f.banks.contains(&bank);
            let in_category = f.categories.is_empty() || f.categories.contains(&p.category());
            if in_bank {
                found.categories[p.category() as usize] += 1;
            }
            if in_category {
                found.banks[bank] += 1;
            }
            if in_bank && in_category {
                found.slots.push(i);
            }
        }
        match f.sort {
            Sort::Slot => {}
            Sort::Name => {
                found.slots.sort_by_cached_key(|&i| self.programs[i].as_ref().map(|p| p.name().to_lowercase()))
            }
            Sort::Category => found.slots.sort_by_key(|&i| self.programs[i].as_ref().map(|p| p.category())),
        }
        found
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::P;

    fn named(name: &str, category: u8) -> Program {
        let mut p = Program::init();
        p.set_name(name);
        p.set(P::CATEGORY, category);
        p
    }

    fn sample() -> Library {
        let mut lib = Library::load_from(std::env::temp_dir().join("dm12-test-absent.json"));
        for (slot, name, category) in [(0, "Zed Bass", 1), (1, "Air Pad", 2), (128, "Acid Bass", 1)] {
            lib.programs[slot] = Some(named(name, category));
        }
        lib
    }

    #[test]
    fn filters_by_category_bank_search_and_sorts() {
        let lib = sample();
        let cats = BTreeSet::from([1]);
        let (all, second) = (BTreeSet::new(), BTreeSet::from([1]));
        let mut f = Filter { search: "", categories: &cats, banks: &all, favorites_only: false, sort: Sort::Slot };
        let found = lib.filtered(&f);
        assert_eq!(found.slots, [0, 128]);
        assert_eq!((found.categories[1], found.categories[2]), (2, 1));
        assert_eq!(found.banks[..2], [1, 1]);
        f.sort = Sort::Name;
        assert_eq!(lib.filtered(&f).slots, [128, 0]);
        f.banks = &second;
        assert_eq!(lib.filtered(&f).slots, [128]);
        f.banks = &all;
        f.search = "zed";
        assert_eq!(lib.filtered(&f).slots, [0]);
        let both = BTreeSet::from([1, 2]);
        (f.search, f.categories, f.sort) = ("", &both, Sort::Category);
        assert_eq!(lib.filtered(&f).slots, [0, 128, 1]);
    }
    #[test]
    fn adopts_old_files_without_overwriting() {
        let root = std::env::temp_dir().join(format!("dm12-adopt-{}", std::process::id()));
        let (from, to) = (root.join("old"), root.join("new"));
        std::fs::create_dir_all(&from).unwrap();
        std::fs::create_dir_all(&to).unwrap();
        std::fs::write(from.join("dm12-editor.json"), "old library").unwrap();
        std::fs::write(from.join("dm12-prefs.json"), "old prefs").unwrap();
        std::fs::write(to.join("dm12-prefs.json"), "new prefs").unwrap();
        adopt(&from, &to);
        assert_eq!(std::fs::read_to_string(to.join("dm12-editor.json")).unwrap(), "old library");
        assert_eq!(std::fs::read_to_string(to.join("dm12-prefs.json")).unwrap(), "new prefs");
        assert!(from.join("dm12-editor.json").exists());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn finds_each_system_s_data_folder() {
        let var = |name: &str| match name {
            "APPDATA" => Some("/roaming".into()),
            "HOME" => Some("/home/me".into()),
            "XDG_DATA_HOME" => Some("relative".into()),
            _ => None,
        };
        assert_eq!(user_data("windows", var), Some("/roaming".into()));
        assert_eq!(user_data("macos", var), Some(Path::new("/home/me").join("Library/Application Support")));
        assert_eq!(user_data("linux", var), Some(Path::new("/home/me").join(".local/share")));
        assert_eq!(user_data("linux", |_| None), None);
    }
    #[test]
    fn saves_and_reloads() {
        let path = std::env::temp_dir().join(format!("dm12-test-{}.json", std::process::id()));
        let mut lib = sample();
        lib.path = path.clone();
        lib.favorites.insert(128);
        let mut bank = LocalBank::new("Mine");
        bank.set(3, lib.programs[0].as_ref());
        lib.banks.push(bank);
        lib.save().unwrap();
        let again = Library::load_from(path.clone());
        assert_eq!(again.programs, lib.programs);
        assert_eq!(again.favorites, lib.favorites);
        assert_eq!(again.banks[0].get(3), lib.programs[0]);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn syx_files_round_trip() {
        let mut bank = LocalBank::new("x");
        bank.set(0, Some(&named("One", 1)));
        bank.set(9, Some(&named("Two", 2)));
        let back = LocalBank::from_syx("x", &bank.to_syx());
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].presets, bank.presets);
    }

    #[test]
    fn labels_slots_like_the_synth() {
        assert_eq!(slot_label(0), "A-001");
        assert_eq!(slot_label(SLOTS - 1), "H-128");
    }
}
