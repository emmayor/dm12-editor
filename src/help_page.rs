//! The Help page: topics on the left, the chosen one on the right.
//!
//! Topics are text files in `assets/help`, in a small subset of Markdown: `#`, `##` and `###`
//! headings, paragraphs, `- ` bullets, `| a | b |` tables (first row is the header), `> ` boxes
//! for examples and notes, `**bold**`, `![name] caption` for a drawn figure, and `+++ Title`
//! to `+++` for a section that folds. Lines of `@ label | notes` draw those notes on small
//! keyboards: each note sits above the one before unless it has an octave, and `+` marks an added one.

use crate::fonts;
use crate::help::Help;
use crate::help_figures;
use crate::piano;
use crate::theme::pal;
use eframe::egui::{self, text::LayoutJob, FontId, RichText, Stroke, Ui};

pub struct Topic {
    pub group: &'static str,
    pub title: &'static str,
    pub text: &'static str,
}

macro_rules! topic {
    ($group:literal, $file:literal, $title:literal) => {
        Topic { group: $group, title: $title, text: include_str!(concat!("../assets/help/", $file, ".md")) }
    };
}

pub const APP: &str = "THE APP";

pub const TOPICS: &[Topic] = &[
    topic!("THE APP", "app/overview", "Getting started"),
    topic!("THE APP", "app/connection", "How it talks to the synth"),
    topic!("THE APP", "app/presets", "Presets and saving"),
    topic!("THE APP", "app/browser", "Browser and Manager"),
    topic!("THE APP", "app/controls", "Faders, knobs and help"),
    topic!("THE APP", "app/modulation", "Modulation in the app"),
    topic!("THE APP", "app/effects", "Effects page"),
    topic!("THE APP", "app/patterns", "Sequencer, arpeggiator and chords"),
    topic!("THE APP", "app/playing", "Keyboard, controllers and audio"),
    topic!("THE APP", "app/settings", "Settings, data and troubleshooting"),
    topic!("THE HARDWARE", "hw/panel", "Front panel"),
    topic!("THE HARDWARE", "hw/rear", "Rear panel and connections"),
    topic!("THE HARDWARE", "hw/display", "Display and menu navigation"),
    topic!("THE HARDWARE", "hw/programs", "Managing programs"),
    topic!("THE HARDWARE", "hw/connectivity", "Global: connectivity"),
    topic!("THE HARDWARE", "hw/pedal", "Global: pedals and panel"),
    topic!("THE HARDWARE", "hw/system", "Global: system and calibration"),
    topic!("THE SYNTH", "synth/path", "Signal path and voices"),
    topic!("THE SYNTH", "synth/oscillators", "Oscillators and noise"),
    topic!("THE SYNTH", "synth/filters", "Filters and amplifier"),
    topic!("THE SYNTH", "synth/envelopes", "Envelopes"),
    topic!("THE SYNTH", "synth/lfo", "LFOs"),
    topic!("THE SYNTH", "synth/voice", "Polyphony, unison and portamento"),
    topic!("THE SYNTH", "synth/matrix", "Modulation matrix"),
    topic!("THE SYNTH", "synth/effects", "Effects"),
    topic!("THE SYNTH", "synth/arpeggiator", "Arpeggiator"),
    topic!("THE SYNTH", "synth/sequencer", "Control sequencer"),
    topic!("THE SYNTH", "synth/chords", "Chord and poly chord"),
    topic!("THE SYNTH", "synth/recipes", "Sound design recipes"),
    topic!("THE EFFECTS", "fx/index", "All 35 effects"),
    topic!("THE EFFECTS", "fx/dynamics", "Dynamics"),
    topic!("THE EFFECTS", "fx/tone", "Distortion and equalizers"),
    topic!("THE EFFECTS", "fx/modulation", "Modulation effects"),
    topic!("THE EFFECTS", "fx/pitch", "Pitch and stereo"),
    topic!("THE EFFECTS", "fx/delays", "Delays"),
    topic!("THE EFFECTS", "fx/reverbs", "Reverbs"),
    topic!("THE EFFECTS", "fx/combined", "Combined with reverb"),
    topic!("REFERENCE", "ref/specs", "Specifications"),
    topic!("REFERENCE", "ref/midi", "MIDI implementation"),
    topic!("REFERENCE", "ref/shortcuts", "Shortcuts"),
    topic!("REFERENCE", "ref/troubleshooting", "Troubleshooting and service"),
    topic!("REFERENCE", "ref/timing", "Appendix: sync timing"),
    topic!("REFERENCE", "ref/polychords", "Appendix: poly chords"),
    topic!("REFERENCE", "ref/defaults", "Appendix: default and revert"),
];

/// Widest the text runs: longer lines are tiring to read.
const COLUMN: f32 = 760.0;
const BODY: f32 = 14.0;

#[derive(Debug, PartialEq)]
pub enum Block<'a> {
    Heading(usize, &'a str),
    Paragraph(String),
    Bullet(String),
    Table(Vec<Vec<&'a str>>),
    Box(Vec<String>),
    Figure(&'a str, &'a str),
    Fold(&'a str, Vec<Block<'a>>),
    /// Keyboards, each with its label and notes.
    Keys(Vec<(&'a str, &'a str)>),
}

pub fn parse(text: &str) -> Vec<Block<'_>> {
    let mut blocks: Vec<Block> = Vec::new();
    // Whether the next plain line continues the block before it.
    let mut open = false;
    // The title of each fold being read, and the blocks that came before it.
    let mut folds: Vec<(&str, Vec<Block>)> = Vec::new();
    for line in text.lines().map(str::trim_end) {
        let mut next_open = false;
        if line.is_empty() {
        } else if let Some(title) = line.strip_prefix("+++") {
            let title = title.trim();
            if !title.is_empty() {
                folds.push((title, std::mem::take(&mut blocks)));
            } else if let Some((title, before)) = folds.pop() {
                let inside = std::mem::replace(&mut blocks, before);
                blocks.push(Block::Fold(title, inside));
            }
        } else if let Some((marks, title)) = line.split_once(' ').filter(|(m, _)| !m.is_empty() && m.bytes().all(|b| b == b'#')) {
            blocks.push(Block::Heading(marks.len(), title));
        } else if let Some(rest) = line.strip_prefix("![") {
            let (name, caption) = rest.split_once(']').unwrap_or((rest, ""));
            blocks.push(Block::Figure(name, caption.trim()));
        } else if let Some(item) = line.strip_prefix("- ") {
            blocks.push(Block::Bullet(item.to_string()));
            next_open = true;
        } else if line.starts_with('|') {
            let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
            if cells.iter().all(|c| !c.is_empty() && c.bytes().all(|b| b == b'-' || b == b':')) {
                continue;
            }
            match blocks.last_mut() {
                Some(Block::Table(rows)) if open => rows.push(cells),
                _ => blocks.push(Block::Table(vec![cells])),
            }
            next_open = true;
        } else if let Some(inside) = line.strip_prefix('>') {
            let inside = inside.trim();
            match blocks.last_mut() {
                Some(Block::Box(lines)) if open => match lines.last_mut() {
                    // Numbered steps and whatever follows a title start a line of their own.
                    Some(last) if !last.ends_with("**") && !inside.starts_with(|c: char| c.is_ascii_digit()) => {
                        last.push(' ');
                        last.push_str(inside);
                    }
                    _ => lines.push(inside.to_string()),
                },
                _ => blocks.push(Block::Box(vec![inside.to_string()])),
            }
            next_open = true;
        } else if let Some(rest) = line.strip_prefix("@ ") {
            let (label, notes) = rest.split_once('|').unwrap_or((rest, ""));
            let card = (label.trim(), notes.trim());
            match blocks.last_mut() {
                Some(Block::Keys(cards)) if open => cards.push(card),
                _ => blocks.push(Block::Keys(vec![card])),
            }
            next_open = true;
        } else if numbered(line) {
            // Each step of a list is a paragraph of its own.
            blocks.push(Block::Paragraph(line.to_string()));
            next_open = true;
        } else {
            match blocks.last_mut() {
                Some(Block::Paragraph(text) | Block::Bullet(text)) if open => {
                    text.push(' ');
                    text.push_str(line.trim_start());
                }
                _ => blocks.push(Block::Paragraph(line.to_string())),
            }
            next_open = true;
        }
        open = next_open;
    }
    // A fold left open ends with the topic.
    while let Some((title, before)) = folds.pop() {
        let inside = std::mem::replace(&mut blocks, before);
        blocks.push(Block::Fold(title, inside));
    }
    blocks
}

/// Whether a line opens a step, as in "2. Press the switch."
fn numbered(line: &str) -> bool {
    line.split_once(". ").is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Text with its `**bold**` parts picked out.
fn rich(text: &str, size: f32, color: egui::Color32, strong: egui::Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    for (i, part) in text.split("**").enumerate() {
        let bold = i % 2 == 1;
        let format = egui::TextFormat {
            font_id: if bold { FontId::new(size, fonts::title()) } else { FontId::proportional(size) },
            color: if bold { strong } else { color },
            line_height: Some(size * 1.45),
            ..Default::default()
        };
        job.append(part, 0.0, format);
    }
    job
}

fn wrapped(ui: &mut Ui, text: &str, size: f32, color: egui::Color32) {
    ui.add(egui::Label::new(rich(text, size, color, pal().text)).wrap());
}

fn table(ui: &mut Ui, rows: &[Vec<&str>], width: f32) {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(1);
    // Columns share the width by how much they hold, within limits.
    let weights: Vec<f32> = (0..columns)
        .map(|c| {
            let longest = rows.iter().filter_map(|r| r.get(c)).map(|s| s.len()).max().unwrap_or(1);
            (longest as f32).clamp(8.0, 56.0)
        })
        .collect();
    let gap = 12.0;
    let room = width - 16.0 - gap * (columns - 1) as f32;
    let total: f32 = weights.iter().sum();
    let p = pal();
    egui::Frame::group(ui.style()).fill(p.card).corner_radius(8).inner_margin(8).show(ui, |ui| {
        for (r, row) in rows.iter().enumerate() {
            if r > 0 {
                ui.separator();
            }
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (c, weight) in weights.iter().enumerate() {
                    ui.vertical(|ui| {
                        ui.set_width(room * weight / total);
                        let color = if r == 0 { p.accent } else { p.text };
                        wrapped(ui, row.get(c).copied().unwrap_or(""), 13.0, color);
                    });
                }
            });
        }
    });
}

/// The keys named, as semitones above a C0 and whether each is an added one.
fn notes(text: &str) -> Option<Vec<(u8, bool)>> {
    let mut out: Vec<(u8, bool)> = Vec::new();
    for word in text.split_whitespace() {
        let (name, added) = word.strip_prefix('+').map_or((word, false), |rest| (rest, true));
        let mut rest = name.chars();
        let mut pitch: i32 = match rest.next()? {
            'C' => 0,
            'D' => 2,
            'E' => 4,
            'F' => 5,
            'G' => 7,
            'A' => 9,
            'B' => 11,
            _ => return None,
        };
        let mut rest = rest.as_str();
        if let Some(after) = rest.strip_prefix('#') {
            (pitch, rest) = (pitch + 1, after);
        } else if let Some(after) = rest.strip_prefix('b') {
            (pitch, rest) = (pitch - 1, after);
        }
        let note = match out.last() {
            _ if !rest.is_empty() => rest.parse::<i32>().ok()? * 12 + pitch,
            // The next one up from the note before.
            Some(&(last, _)) => last as i32 + 1 + (pitch - last as i32 - 1).rem_euclid(12),
            None => 36 + pitch,
        };
        out.push((u8::try_from(note).ok()?, added));
    }
    Some(out)
}

/// Small keyboards side by side, as many to a line as fit.
fn keyboards(ui: &mut Ui, cards: &[(&str, &str)]) {
    const WHITE: f32 = 14.0;
    let p = pal();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(16.0, 10.0);
        for &(label, text) in cards {
            let lit = notes(text).unwrap_or_default();
            let low = lit.iter().map(|n| n.0).min().unwrap_or(36) / 12 * 12;
            let high = lit.iter().map(|n| n.0).max().unwrap_or(low);
            // Whole octaves, and at least two so that the cards line up.
            let octaves = (high / 12 + 1 - low / 12).max(2);
            let whites = octaves as usize * 7;
            let (rect, _) = ui.allocate_exact_size(egui::vec2(whites as f32 * WHITE, 70.0), egui::Sense::hover());
            let painter = ui.painter();
            painter.text(rect.min, egui::Align2::LEFT_TOP, label, FontId::proportional(12.5), p.text);
            let board = egui::Rect::from_min_max(rect.min + egui::vec2(0.0, 18.0), rect.max);
            for (dark, color) in [(false, egui::Color32::from_gray(225)), (true, egui::Color32::from_gray(25))] {
                for (note, key) in piano::keys(board, low, whites) {
                    if matches!(note % 12, 1 | 3 | 6 | 8 | 10) != dark {
                        continue;
                    }
                    let fill = match lit.iter().find(|n| n.0 == note) {
                        Some((_, false)) => piano::PLAYED,
                        Some((_, true)) => piano::SYNTH,
                        None => color,
                    };
                    painter.rect_filled(key, 2.0, fill);
                    painter.rect_stroke(key, 2.0, Stroke::new(1.0, egui::Color32::from_gray(90)), egui::StrokeKind::Inside);
                }
            }
        }
    });
}

fn block(ui: &mut Ui, block: &Block, width: f32) {
    let p = pal();
    match block {
        Block::Heading(level, title) => {
            let size = match level {
                1 => 24.0,
                2 => 18.0,
                _ => 15.0,
            };
            ui.add_space(if *level == 1 { 2.0 } else { 10.0 });
            ui.label(RichText::new(*title).family(fonts::title()).strong().size(size).color(p.accent));
            if *level < 3 {
                ui.separator();
            }
        }
        Block::Paragraph(text) => wrapped(ui, text, BODY, p.text),
        Block::Bullet(text) => {
            ui.horizontal_top(|ui| {
                ui.add_space(4.0);
                ui.label(RichText::new("\u{2022}").color(p.weak));
                ui.vertical(|ui| wrapped(ui, text, BODY, p.text));
            });
        }
        Block::Table(rows) => table(ui, rows, width),
        Block::Keys(cards) => keyboards(ui, cards),
        Block::Box(lines) => {
            egui::Frame::new().fill(p.track).corner_radius(8).inner_margin(10).show(ui, |ui| {
                ui.set_width(width - 20.0);
                for line in lines {
                    wrapped(ui, line, 13.5, p.text);
                }
            });
        }
        Block::Figure(name, caption) => {
            help_figures::draw(ui, name, width);
            if !caption.is_empty() {
                ui.add(egui::Label::new(RichText::new(*caption).small().color(p.weak)).wrap());
            }
        }
        Block::Fold(title, inside) => {
            egui::CollapsingHeader::new(RichText::new(*title).family(fonts::title()).size(14.0).color(p.text))
                .id_salt(title)
                // The tests draw what is folded away too.
                .default_open(cfg!(test))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    let width = width - ui.spacing().indent;
                    ui.set_width(width);
                    for part in inside {
                        self::block(ui, part, width);
                    }
                });
        }
    }
}

pub fn show(ui: &mut Ui, chosen: &mut usize) {
    egui::Panel::left("help topics").resizable(false).exact_size(250.0).show(ui, |ui| {
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let mut first = 0;
            for topics in TOPICS.chunk_by(|a, b| a.group == b.group) {
                let group = topics[0].group;
                ui.add_space(6.0);
                egui::CollapsingHeader::new(RichText::new(group).family(fonts::title()).strong().color(pal().weak))
                    .default_open(true)
                    .show_unindented(ui, |ui| {
                        for (i, topic) in (first..).zip(topics) {
                            let button = egui::Button::selectable(*chosen == i, topic.title)
                                .stroke(Stroke::NONE)
                                .min_size(egui::vec2(ui.available_width(), 24.0));
                            let what = match group {
                                APP => "How this part of the app works.",
                                "THE EFFECTS" => "What these effects do.",
                                "REFERENCE" => "Tables to look things up in.",
                                _ => "How this part of the synth works.",
                            };
                            if ui.add(button).help(what).clicked() {
                                *chosen = i;
                            }
                        }
                    });
                first += topics.len();
            }
        });
    });
    egui::CentralPanel::default().show(ui, |ui| {
        let topic = &TOPICS[(*chosen).min(TOPICS.len() - 1)];
        // Each topic keeps its own place.
        egui::ScrollArea::vertical().id_salt(("help", *chosen)).auto_shrink(false).show(ui, |ui| {
            let width = (ui.available_width() - 24.0).min(COLUMN);
            ui.horizontal_top(|ui| {
                ui.add_space(((ui.available_width() - width) * 0.5).max(8.0));
                ui.vertical(|ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing.y = 8.0;
                    for part in parse(topic.text) {
                        block(ui, &part, width);
                    }
                    ui.add_space(40.0);
                });
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_markup() {
        let blocks = parse("# Title\n\ntext **b**\nmore\n- one\n  still one\n| a | b |\n|---|---|\n| 1 | 2 |\n> **t**\n> note\n> more\n> 1. step\n![x] cap");
        assert_eq!(
            blocks,
            [
                Block::Heading(1, "Title"),
                Block::Paragraph("text **b** more".into()),
                Block::Bullet("one still one".into()),
                Block::Table(vec![vec!["a", "b"], vec!["1", "2"]]),
                Block::Box(vec!["**t**".into(), "note more".into(), "1. step".into()]),
                Block::Figure("x", "cap"),
            ]
        );
    }

    /// Every block, those inside folds included.
    fn all(blocks: Vec<Block<'_>>) -> Vec<Block<'_>> {
        blocks
            .into_iter()
            .flat_map(|b| match b {
                Block::Fold(_, inside) => all(inside),
                other => vec![other],
            })
            .collect()
    }

    #[test]
    fn keeps_steps_apart() {
        let blocks = parse("1. one\n   more\n2. two");
        assert_eq!(blocks, [Block::Paragraph("1. one more".into()), Block::Paragraph("2. two".into())]);
    }

    #[test]
    fn reads_notes() {
        assert_eq!(parse("@ a | C E\n@ b | G"), [Block::Keys(vec![("a", "C E"), ("b", "G")])]);
        assert_eq!(notes("C Eb G"), Some(vec![(36, false), (39, false), (43, false)]));
        // The ninth goes above, and an added note keeps its own octave.
        assert_eq!(notes("+F2 F3 A C D"), Some(vec![(29, true), (41, false), (45, false), (48, false), (50, false)]));
        assert_eq!(notes("H"), None);
    }

    #[test]
    fn reads_folds() {
        let blocks = parse("a\n+++ More\n| x |\n+++\nb");
        assert_eq!(
            blocks,
            [
                Block::Paragraph("a".into()),
                Block::Fold("More", vec![Block::Table(vec![vec!["x"]])]),
                Block::Paragraph("b".into()),
            ]
        );
    }

    #[test]
    fn every_topic_is_titled_and_its_figures_exist() {
        for topic in TOPICS {
            let blocks = parse(topic.text);
            assert!(matches!(blocks.first(), Some(Block::Heading(1, _))), "{}", topic.title);
            for part in &all(blocks) {
                match part {
                    Block::Figure(name, _) => assert!(help_figures::NAMES.contains(name), "{}: {name}", topic.title),
                    Block::Table(rows) => assert!(rows.iter().all(|r| r.len() == rows[0].len()), "{}: {:?}", topic.title, rows[0]),
                    Block::Keys(cards) => assert!(cards.iter().all(|c| notes(c.1).is_some_and(|n| !n.is_empty())), "{}: {cards:?}", topic.title),
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn every_effect_is_described() {
        let headings: Vec<&str> = TOPICS
            .iter()
            .filter(|t| t.group == "THE EFFECTS")
            .flat_map(|t| all(parse(t.text)))
            .filter_map(|b| match b {
                Block::Heading(2, title) => Some(title),
                _ => None,
            })
            .collect();
        for effect in &crate::fx::EFFECTS[1..] {
            assert!(headings.contains(&effect.name), "{}", effect.name);
        }
    }

    #[test]
    fn every_topic_draws() {
        let ctx = egui::Context::default();
        crate::fonts::apply(&ctx, &Default::default());
        for i in 0..TOPICS.len() {
            let mut chosen = i;
            let output = ctx.run_ui(Default::default(), |ui| show(ui, &mut chosen));
            assert!(!output.shapes.is_empty());
        }
    }
}
