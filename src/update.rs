//! Looks for a newer release on GitHub, and on an installed Windows copy downloads and runs its
//! installer. Nothing about the user or the synth is sent: it is one request for the public list
//! of releases.

use crate::help::Help;
use crate::theme::pal;
use crate::widgets::card;
use crate::App;
use eframe::egui::{self, RichText, Ui};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

const RELEASES: &str = "https://api.github.com/repos/emmayor/dm12-editor/releases?per_page=30";
/// The only places a release page or a download may be.
const PAGES: &str = "https://github.com/emmayor/dm12-editor/releases/";
const AGENT: &str = concat!("dm12-editor/", env!("CARGO_PKG_VERSION"));
const CURRENT: &str = env!("CARGO_PKG_VERSION");
/// Far above any installer this app will have.
const LARGEST: u64 = 100 << 20;

#[derive(Deserialize)]
struct Listed {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Clone, Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    /// "sha256:" and the file's hash, as GitHub computes it.
    #[serde(default)]
    digest: Option<String>,
}

/// A release newer than this program, with a package for this system.
#[derive(Clone)]
pub struct Release {
    pub version: Version,
    page: String,
    package: Asset,
}

fn package_name(version: &Version) -> String {
    let end = if cfg!(windows) {
        "setup.exe"
    } else if cfg!(target_os = "macos") {
        "macos.zip"
    } else {
        "linux-x86_64.tar.gz"
    };
    format!("DM12-Editor-{version}-{end}")
}

/// The newest release after `current` in GitHub's list. Alphas count: they are all there is yet.
fn newest(json: &str, current: &Version) -> Result<Option<Release>, String> {
    let listed: Vec<Listed> = serde_json::from_str(json).map_err(|e| format!("GitHub's answer was not understood: {e}"))?;
    Ok(listed
        .into_iter()
        .filter(|r| !r.draft && r.html_url.starts_with(PAGES))
        .filter_map(|r| {
            let version = Version::parse(r.tag_name.strip_prefix('v')?).ok()?;
            let name = package_name(&version);
            let package = r.assets.into_iter().find(|a| a.name == name && a.browser_download_url.starts_with(PAGES))?;
            Some(Release { version, page: r.html_url, package })
        })
        .filter(|r| r.version > *current)
        .max_by(|a, b| a.version.cmp(&b.version)))
}

fn get(url: &str, limit: u64) -> Result<Vec<u8>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(120))).build().into();
    let mut response = agent.get(url).header("User-Agent", AGENT).call().map_err(|e| e.to_string())?;
    response.body_mut().with_config().limit(limit).read_to_vec().map_err(|e| e.to_string())
}

fn check() -> Result<Option<Release>, String> {
    let body = get(RELEASES, 4 << 20)?;
    let current = Version::parse(CURRENT).map_err(|e| e.to_string())?;
    newest(&String::from_utf8_lossy(&body), &current)
}

/// Whether the bytes are the ones GitHub says the file holds. Without a hash, they are not.
fn matches(bytes: &[u8], digest: Option<&str>) -> bool {
    let hash: String = Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
    digest.and_then(|d| d.strip_prefix("sha256:")).is_some_and(|d| d.eq_ignore_ascii_case(&hash))
}

/// Fetches the installer into a temporary folder.
fn download(release: &Release) -> Result<PathBuf, String> {
    let bytes = get(&release.package.browser_download_url, LARGEST)?;
    if !matches(&bytes, release.package.digest.as_deref()) {
        return Err("The download does not match its checksum, so it was not run.".into());
    }
    let folder = std::env::temp_dir().join("DM12 Editor update");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    // Named from the version, not from what the server calls it.
    let path = folder.join(package_name(&release.version));
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Whether this copy was put there by the Windows installer, which can then replace it.
fn installed() -> bool {
    cfg!(windows) && std::env::current_exe().is_ok_and(|exe| exe.with_file_name("unins000.exe").exists())
}

#[derive(Default)]
pub enum State {
    #[default]
    Idle,
    Checking(Receiver<Result<Option<Release>, String>>),
    UpToDate,
    Available(Release),
    Downloading(Release, Receiver<Result<PathBuf, String>>),
    /// What went wrong, and the release it was for, if one was found.
    Failed(String, Option<Release>),
}

impl State {
    /// The version waiting to be installed.
    pub fn available(&self) -> Option<&Version> {
        match self {
            State::Available(r) | State::Downloading(r, _) | State::Failed(_, Some(r)) => Some(&r.version),
            _ => None,
        }
    }
}

/// Runs `work` off the interface's thread and wakes the interface when it is done.
fn spawn<T: Send + 'static>(ctx: &egui::Context, work: impl FnOnce() -> T + Send + 'static) -> Receiver<T> {
    let (send, receive) = channel();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        // The window may have closed meanwhile.
        let _ = send.send(work());
        ctx.request_repaint();
    });
    receive
}

impl App {
    pub fn check_for_updates(&mut self, ctx: &egui::Context) {
        if !matches!(self.update, State::Checking(_) | State::Downloading(..)) {
            self.update = State::Checking(spawn(ctx, check));
        }
    }

    /// Takes in what the background work has found.
    pub fn poll_update(&mut self, ctx: &egui::Context) {
        match &self.update {
            State::Checking(receive) => {
                let Ok(result) = receive.try_recv() else { return };
                self.update = match result {
                    Ok(Some(release)) => {
                        self.set_status(format!("DM12 Editor {} is available: see Settings.", release.version), false);
                        State::Available(release)
                    }
                    Ok(None) => State::UpToDate,
                    // A check nobody asked for fails quietly: it shows in Settings only.
                    Err(e) => State::Failed(format!("Could not check for updates: {e}"), None),
                };
            }
            State::Downloading(release, receive) => {
                let Ok(result) = receive.try_recv() else { return };
                let started = result.and_then(|path| {
                    std::process::Command::new(path)
                        .args(["/SILENT", "/SP-", "/CLOSEAPPLICATIONS", "/relaunch=1"])
                        .spawn()
                        .map_err(|e| format!("Could not start the installer: {e}"))
                });
                match started {
                    Ok(_) => {
                        self.update = State::Idle;
                        // Out of the installer's way; it starts the new version when done.
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    Err(e) => self.update = State::Failed(e, Some(release.clone())),
                }
            }
            _ => {}
        }
    }

    pub fn update_card(&mut self, ui: &mut Ui, area: egui::Rect) {
        let mut wanted = self.prefs.check_updates;
        let (mut check_now, mut install) = (false, None);
        card(ui, area, "UPDATES", area.width() - 24.0, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("Version {CURRENT}"));
                match &self.update {
                    State::Idle => {}
                    State::Checking(_) => {
                        ui.spinner();
                        ui.label("Looking for a newer version…");
                    }
                    State::UpToDate => {
                        ui.label(RichText::new("This is the newest version.").color(pal().weak));
                    }
                    State::Available(r) | State::Failed(_, Some(r)) => {
                        ui.label(RichText::new(format!("Version {} is available.", r.version)).color(pal().accent));
                    }
                    State::Downloading(r, _) => {
                        ui.spinner();
                        ui.label(format!("Downloading version {}…", r.version));
                    }
                    State::Failed(..) => {}
                }
            });
            if let State::Failed(message, _) = &self.update {
                ui.label(RichText::new(message).color(pal().warn));
            }
            ui.horizontal_wrapped(|ui| {
                let busy = matches!(self.update, State::Checking(_) | State::Downloading(..));
                if ui.add_enabled(!busy, egui::Button::new("Check now")).help("Ask GitHub whether a newer version has been released.").clicked() {
                    check_now = true;
                }
                if let State::Available(r) | State::Failed(_, Some(r)) = &self.update {
                    if installed() && ui.button("Download and install").help("Download the installer, close the app, update it and open it again.").clicked() {
                        install = Some(r.clone());
                    }
                    if ui.button("Release page").help("Open the release on GitHub in your browser.").clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(&r.page));
                    }
                }
                ui.checkbox(&mut wanted, "Check when the app starts")
                    .help("Look for a newer version each time the app starts. Only the list of releases is requested from GitHub.");
            });
        });
        if wanted != self.prefs.check_updates {
            self.prefs.check_updates = wanted;
            self.save_prefs();
        }
        if check_now {
            self.check_for_updates(ui.ctx());
        }
        if let Some(release) = install {
            let job = release.clone();
            self.update = State::Downloading(release, spawn(ui.ctx(), move || download(&job)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(tag: &str, draft: bool, asset: &str) -> String {
        format!(r#"{{"tag_name":"{tag}","draft":{draft},"html_url":"{PAGES}tag/{tag}","assets":[{{"name":"{asset}","browser_download_url":"{PAGES}download/{tag}/{asset}"}}]}}"#)
    }

    #[test]
    fn finds_the_newest_release_for_this_system() {
        let v = |s: &str| Version::parse(s).unwrap();
        let has = |s: &str| listed(&format!("v{s}"), false, &package_name(&v(s)));
        let list = format!(
            "[{},{},{},{},{}]",
            has("0.1.0-alpha.2"),
            has("0.1.0-alpha.10"),
            has("0.1.0-alpha.9"),
            listed("v0.2.0", true, &package_name(&v("0.2.0"))),
            listed("v0.3.0", false, "another-system.zip"),
        );
        let found = |current: &str| newest(&list, &v(current)).unwrap().map(|r| r.version.to_string());
        assert_eq!(found("0.1.0-alpha.3"), Some("0.1.0-alpha.10".into()));
        assert_eq!(found("0.1.0-alpha.10"), None);
        assert_eq!(found("0.1.0"), None);
    }

    #[test]
    fn refuses_downloads_from_elsewhere() {
        let list = format!("[{}]", listed("v9.0.0", false, &package_name(&Version::new(9, 0, 0))));
        let elsewhere = list.replace(&format!("{PAGES}download"), "https://example.com/download");
        assert!(newest(&list, &Version::new(1, 0, 0)).unwrap().is_some());
        assert!(newest(&elsewhere, &Version::new(1, 0, 0)).unwrap().is_none());
    }

    #[test]
    fn checks_the_hash() {
        let digest = "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(matches(b"abc", Some(digest)));
        assert!(!matches(b"abd", Some(digest)));
        assert!(!matches(b"abc", None));
    }

    /// Asks GitHub for real: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn reads_the_published_releases() {
        let list = String::from_utf8(get(RELEASES, 4 << 20).unwrap()).unwrap();
        let release = newest(&list, &Version::parse("0.1.0-alpha.1").unwrap()).unwrap().unwrap();
        println!("newest: {} {:?}", release.version, release.package.digest);
    }

    /// Downloads the newest package and checks it against its hash, without running it.
    #[test]
    #[ignore]
    fn downloads_the_newest_release() {
        let list = String::from_utf8(get(RELEASES, 4 << 20).unwrap()).unwrap();
        let release = newest(&list, &Version::parse("0.1.0-alpha.1").unwrap()).unwrap().unwrap();
        println!("downloaded to {}", download(&release).unwrap().display());
    }
}
