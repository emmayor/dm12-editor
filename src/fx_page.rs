//! The four effect slots and their routing: the signal chain, or a plain list of parameters.

use crate::help::Help;
use crate::modulate;
use crate::fx::{Param, EFFECTS, TYPES};
use crate::fx_rack::{self, Routing};
use crate::theme::pal;
use crate::params::{self, P};
use crate::widgets::{button, centered, choice, group, Ed};
use eframe::egui::{self, Align2, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui};

/// Returns two slots to exchange, if asked for.
pub fn show(ui: &mut Ui, ed: &mut Ed, list: &mut bool, one_knob: &mut bool, by_type: &mut bool) -> Option<(usize, usize)> {
    let mut swap = None;
    ui.horizontal(|ui| {
        ui.selectable_value(list, false, "Signal chain").help("The effects drawn in the order the sound passes through them.");
        ui.selectable_value(list, true, "Parameter list").help("All four effects as lists of parameters.");
        ui.add_space(16.0);
        choice(ui, ed, P::FX_ROUTING, "Routing", &params::FX_ROUTINGS);
        choice(ui, ed, P::FX_MODE, "Mode", &params::FX_MODES);
        ui.add_space(16.0);
        ui.checkbox(one_knob, "Notes and time on one knob")
            .help("As on the synth, note lengths and times share one control. Unticked, SYNC buttons switch between them.");
    });
    ui.data_mut(|d| {
        d.insert_temp(one_knob_id(), *one_knob);
        d.insert_temp(by_type_id(), *by_type);
    });
    let view = ui.available_size();
    egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
        if !*list {
            swap = fx_rack::chain(ui, ed);
            return;
        }
        centered(ui, view, |ui| {
            routing_graph(ui, ed);
            for row in 0..2 {
                ui.horizontal_top(|ui| {
                    slot(ui, ed, row * 2);
                    slot(ui, ed, row * 2 + 1);
                });
            }
        });
    });
    *by_type = ui.data(|d| d.get_temp(by_type_id())).unwrap_or(*by_type);
    swap
}

fn by_type_id() -> egui::Id {
    egui::Id::unique("fx-by-type")
}

/// The list of effects for a slot, in the synth's order or grouped by what they do.
pub fn effect_menu(ui: &mut Ui, salt: impl std::hash::Hash + std::fmt::Debug, kind: &mut u8, width: f32) {
    let name = EFFECTS.get(*kind as usize).map_or("?", |e| e.name);
    let mut by_type: bool = ui.data(|d| d.get_temp(by_type_id())).unwrap_or(false);
    egui::ComboBox::from_id_salt(salt)
        .width(width)
        .height(520.0)
        .truncate()
        // The list has to stay open while it is reordered.
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .selected_text(name)
        .show_ui(ui, |ui| {
            if ui.checkbox(&mut by_type, "Group by type").changed() {
                ui.data_mut(|d| d.insert_temp(by_type_id(), by_type));
            }
            ui.separator();
            let mut entry = |ui: &mut Ui, i: u8| {
                if ui.selectable_value(kind, i, EFFECTS[i as usize].name).clicked() {
                    ui.close();
                }
            };
            if by_type {
                entry(ui, 0);
                for (title, effects) in TYPES {
                    ui.label(RichText::new(title).small().weak());
                    effects.iter().for_each(|&i| entry(ui, i));
                }
            } else {
                (0..EFFECTS.len() as u8).for_each(|i| entry(ui, i));
            }
        })
        .response
        .help(crate::help::effect(name));
}

fn one_knob_id() -> egui::Id {
    egui::Id::unique("fx-one-knob")
}

pub fn one_knob(ui: &Ui) -> bool {
    ui.data(|d| d.get_temp(one_knob_id())).unwrap_or(false)
}

/// The value after pressing SYNC: what this control last had on the other side.
pub fn switch_sync(ui: &Ui, param: &Param, offset: usize, value: u8) -> u8 {
    let synced = |raw: u8| raw < crate::fx::NOTES.len() as u8;
    let id = egui::Id::unique(("fx-other", offset));
    // To begin with, a quarter note, or a time in the lower part of the range.
    let usual = if synced(value) { 80.min(param.max) } else { 7 };
    let other = ui.data(|d| d.get_temp::<u8>(id)).filter(|&o| synced(o) != synced(value) && o <= param.max);
    ui.data_mut(|d| d.insert_temp(id, value));
    other.unwrap_or(usual)
}

fn slot(ui: &mut Ui, ed: &mut Ed, n: usize) {
    let type_offset = P::FX_TYPE[n];
    group(ui, &format!("FX {}", n + 1), |ui| {
        ui.set_width(430.0);
        ui.set_min_height(318.0);
        let mut kind = ed.get(type_offset);
        ui.horizontal(|ui| {
            effect_menu(ui, ("fx", n), &mut kind, 200.0);
            let mut level = ed.get(P::FX_GAIN + n);
            ui.label(RichText::new("Level").small().weak());
            let response = ui.add(egui::Slider::new(&mut level, 0..=150)).about(P::FX_GAIN + n);
            if !modulate::holding_right(ui) {
                ed.set(P::FX_GAIN + n, level);
            }
            modulate::slider(ui, ed, &response, P::FX_GAIN + n, ed.get(P::FX_GAIN + n), (0, 150, 150));
        });
        ed.set(type_offset, kind);
        ui.separator();

        let Some(effect) = EFFECTS.get(kind as usize) else { return };
        ui.spacing_mut().slider_width = 230.0;
        egui::Grid::new(("fx-params", n)).num_columns(2).show(ui, |ui| {
            for (i, spec) in effect.params.iter().enumerate() {
                let mut param = Param::parse(spec);
                let offset = type_offset + 1 + i;
                if param.by_size {
                    param.follow_size(ed.get(offset - 1));
                }
                let mut value = ed.get(offset).min(param.max);
                let before = value;
                let about = crate::help::fx_control(param.label);
                // A switch carries its name on the button.
                let label = if param.switch().is_some() { "" } else { param.label };
                let mut name = ui.add(egui::Label::new(label).sense(egui::Sense::click())).help(about);
                let mut control = None;
                if let Some(on) = param.switch() {
                    let (rect, response) = ui.allocate_exact_size(egui::vec2(96.0, 22.0), Sense::click());
                    if response.clicked() {
                        value ^= 1;
                    }
                    fx_rack::lamp_button(ui.painter(), rect, value == on, param.label, pal().accent);
                    name = response.help(about);
                } else if param.options.is_empty() || param.options.len() > 4 {
                    let (low, high) = param.range(value, one_knob(ui));
                    ui.horizontal(|ui| {
                        let slider = egui::Slider::new(&mut value, low..=high).custom_formatter(|v, _| param.format(v as u8));
                        control = Some(ui.add(slider).help(about));
                        if modulate::holding_right(ui) {
                            value = before;
                        }
                        let synced = (value as usize) < crate::fx::NOTES.len();
                        if param.sync && !one_knob(ui) && ui.selectable_label(synced, "SYNC").help("SYNC: switch between note lengths that follow the tempo and a free time.").clicked() {
                            value = switch_sync(ui, &param, offset, value);
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        for (k, option) in param.options.iter().enumerate() {
                            if ui.add(button(value as usize == k, option)).help(about).clicked() {
                                value = k as u8;
                            }
                        }
                    });
                }
                if value != before {
                    ed.set(offset, value);
                }
                match control {
                    Some(slider) => {
                        let (low, high) = param.range(value, one_knob(ui));
                        modulate::slider(ui, ed, &slider, offset, value, (low, high, param.max));
                        modulate::menu(ed, &name, offset);
                    }
                    None => modulate::boxed(ui, ed, &name, offset),
                }
                ui.end_row();
            }
        });
    });
}

/// Block diagram: lanes are parallel, boxes within a lane are in series.
fn routing_graph(ui: &mut Ui, ed: &Ed) {
    let (stages, back): (Vec<Vec<&[usize]>>, &[usize]) = match fx_rack::routing(ed.get(P::FX_ROUTING)) {
        Routing::Forward(stages) => (stages.iter().map(|s| s.to_vec()).collect(), &[]),
        Routing::Feedback { main, back } => (vec![vec![main]], back),
    };
    let p = pal();
    let (rect, diagram) = ui.allocate_exact_size(egui::vec2(260.0, 96.0), Sense::hover());
    diagram.help("The current routing: side by side is parallel, one after another is series.");
    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, p.track);
    let wire = Stroke::new(1.2, p.weak);
    let block = |center: Pos2, number: usize| {
        let block = Rect::from_center_size(center, egui::vec2(26.0, 17.0));
        let empty = ed.get(P::FX_TYPE[number - 1]) == 0;
        painter.rect_filled(block, 3.0, if empty { p.dim } else { p.accent });
        painter.rect_stroke(block, 3.0, wire, StrokeKind::Inside);
        let ink = if empty { p.text } else { p.on_accent };
        painter.text(block.center(), Align2::CENTER_CENTER, number.to_string(), FontId::proportional(11.0), ink);
    };
    let mut x = rect.left() + 14.0;
    let mid = rect.center().y;
    painter.line_segment([Pos2::new(rect.left() + 4.0, mid), Pos2::new(x, mid)], wire);
    for stage in &stages {
        let width = stage.iter().map(|lane| lane.len()).max().unwrap_or(1) as f32 * 40.0;
        for (l, lane) in stage.iter().enumerate() {
            let y = mid + (l as f32 - (stage.len() - 1) as f32 * 0.5) * 22.0;
            painter.line_segment([Pos2::new(x, mid), Pos2::new(x + 6.0, y)], wire);
            painter.line_segment([Pos2::new(x + 6.0, y), Pos2::new(x + width, y)], wire);
            painter.line_segment([Pos2::new(x + width, y), Pos2::new(x + width + 6.0, mid)], wire);
            for (i, number) in lane.iter().enumerate() {
                block(Pos2::new(x + 24.0 + i as f32 * 40.0, y), *number);
            }
        }
        x += width + 6.0;
    }
    painter.line_segment([Pos2::new(x, mid), Pos2::new(rect.right() - 4.0, mid)], wire);
    // The feedback loop, above the last effect of the main chain.
    if !back.is_empty() {
        let (from, to, y) = (rect.left() + 14.0, x + 4.0, mid - 30.0);
        painter.line(vec![Pos2::new(to, mid), Pos2::new(to, y), Pos2::new(from, y), Pos2::new(from, mid)], wire);
        for (i, number) in back.iter().enumerate() {
            block(Pos2::new(from + 26.0 + i as f32 * 34.0, y), *number);
        }
    }
}