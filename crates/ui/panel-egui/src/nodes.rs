use amigo_panel_api::*;
use amigo_runtime_control::ControlValue;
use amigo_scene::{SceneUiNodeComponentDocument as Node, SceneUiNodeTypeComponentDocument as Kind};
use eframe::egui;

use super::PanelApp;

impl PanelApp {
    fn options_for(&self, node: &Node) -> Vec<String> {
        node.options_bind
            .as_ref()
            .and_then(|path| self.values.get(path))
            .and_then(|value| value.value.as_string())
            .map(|value| {
                value
                    .split('\n')
                    .filter(|option| !option.is_empty())
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_else(|| node.options.clone())
    }
    pub(super) fn node(&mut self, ui: &mut egui::Ui, node: &Node) {
        if node
            .visible_bind
            .as_ref()
            .and_then(|p| self.values.get(p))
            .is_some_and(|p| p.value == ControlValue::Bool(false))
        {
            return;
        }
        let enabled = !node
            .enabled_bind
            .as_ref()
            .and_then(|p| self.values.get(p))
            .is_some_and(|p| p.value == ControlValue::Bool(false));
        let id = node.id.as_deref().unwrap_or("layout");
        let hint = self
            .document
            .as_ref()
            .and_then(|d| d.presentation.get(id))
            .cloned()
            .unwrap_or_default();
        ui.push_id(id, |ui| {
            ui.add_enabled_ui(enabled, |ui| match node.kind {
                Kind::Row => {
                    ui.horizontal_wrapped(|ui| {
                        for child in &node.children {
                            self.node(ui, child);
                        }
                    });
                }
                Kind::Panel | Kind::Column | Kind::Stack => {
                    ui.vertical(|ui| {
                        for child in &node.children {
                            self.node(ui, child);
                        }
                    });
                }
                Kind::GroupBox => {
                    egui::CollapsingHeader::new(node.text.as_deref().unwrap_or(id))
                        .default_open(!hint.collapsed)
                        .show(ui, |ui| {
                            for child in &node.children {
                                self.node(ui, child);
                            }
                        });
                }
                Kind::TabView => {
                    let selected = self.tabs.entry(id.to_owned()).or_insert_with(|| {
                        node.tabs.first().map(|t| t.id.clone()).unwrap_or_default()
                    });
                    if !node.tabs.iter().any(|t| t.id == *selected) {
                        *selected = node.tabs.first().map(|t| t.id.clone()).unwrap_or_default();
                    }
                    let columns = ((ui.available_width() / 112.0).floor() as usize).max(1);
                    for row in node.tabs.chunks(columns) {
                        ui.horizontal_wrapped(|ui| {
                            for tab in row {
                                let active = *selected == tab.id;
                                let label = if active {
                                    egui::RichText::new(&tab.label).strong()
                                } else {
                                    egui::RichText::new(&tab.label)
                                };
                                if ui
                                    .add_sized(
                                        [104.0, 30.0],
                                        egui::Button::new(label).selected(active),
                                    )
                                    .clicked()
                                {
                                    *selected = tab.id.clone();
                                }
                            }
                        });
                    }
                    let selected = selected.clone();
                    let selected_label = node
                        .tabs
                        .iter()
                        .find(|tab| tab.id == selected)
                        .map(|tab| tab.label.as_str())
                        .unwrap_or("Workspace");
                    ui.separator();
                    ui.label(egui::RichText::new(selected_label).heading().strong());
                    for child in &node.children {
                        if child.id.as_deref() == Some(&selected) {
                            egui::ScrollArea::vertical()
                                .id_salt((id, &selected))
                                .show(ui, |ui| self.node(ui, child));
                        }
                    }
                }
                Kind::Text => {
                    let value = node.text_bind.as_ref().and_then(|p| self.values.get(p));
                    ui.label(
                        value
                            .map(|p| {
                                format!(
                                    "{}: {}",
                                    node.text.as_deref().unwrap_or(id),
                                    display(&p.value)
                                )
                            })
                            .unwrap_or_else(|| node.text.clone().unwrap_or_default()),
                    );
                }
                Kind::Button => {
                    if ui.button(node.text.as_deref().unwrap_or(id)).clicked() {
                        if self
                            .document
                            .as_ref()
                            .is_some_and(|d| d.confirm_actions.iter().any(|action| action == id))
                        {
                            self.confirm = Some(id.to_owned());
                        } else {
                            self.click(id);
                        }
                    }
                }
                Kind::Spacer => {
                    ui.add_space(node.style.height.unwrap_or(8.0));
                }
                _ => self.property(ui, node),
            })
        });
    }
    pub(super) fn click(&mut self, id: &str) {
        self.request += 1;
        self.send(ClientMessage::Click {
            request: self.request,
            generation: self.generation,
            revision: self.revision,
            control: id.to_owned(),
        });
    }
    fn property(&mut self, ui: &mut egui::Ui, node: &Node) {
        let id = node.id.as_deref().unwrap_or("property");
        let Some(path) = &node.value_bind else {
            ui.colored_label(egui::Color32::YELLOW, format!("{id}: missing value_bind"));
            return;
        };
        let Some(snapshot) = self.values.get(path).cloned() else {
            ui.label(format!("{id}: waiting for {path}"));
            return;
        };
        let mut value = snapshot.value.clone();
        let label = node.text.as_deref().unwrap_or(id);
        let hint = self
            .document
            .as_ref()
            .and_then(|d| d.presentation.get(id))
            .cloned()
            .unwrap_or_default();
        let options = self.options_for(node);
        let changed = ui
            .add_enabled_ui(snapshot.writable, |ui| {
                if !matches!(value, ControlValue::Bool(_)) {
                    ui.horizontal(|ui| {
                        ui.label(label).on_hover_text(
                            hint.tooltip
                                .as_deref()
                                .or(snapshot.description.as_deref())
                                .unwrap_or(label),
                        );
                        if snapshot.writable
                            && hint.reset != Some(false)
                            && hint.choices.is_empty()
                            && ui
                                .small_button("Reset")
                                .on_hover_text("Restore the authored default")
                                .clicked()
                        {
                            self.request += 1;
                            self.send(ClientMessage::Reset {
                                request: self.request,
                                generation: self.generation,
                                revision: self.revision,
                                control: id.into(),
                            });
                            self.pending.remove(path);
                        }
                    });
                }
                match &mut value {
                    ControlValue::Bool(v) => ui
                        .checkbox(v, label)
                        .on_hover_text(hint.tooltip.as_deref().unwrap_or(label))
                        .changed(),
                    ControlValue::F64(v) => {
                        let range = snapshot.range.as_ref();
                        let min = node.min.map(f64::from).or(range.and_then(|r| r.min));
                        let max = node.max.map(f64::from).or(range.and_then(|r| r.max));
                        match (min, max) {
                            (Some(a), Some(b)) => ui
                                .add(
                                    egui::Slider::new(v, a..=b)
                                        .suffix(hint.suffix.as_deref().unwrap_or(""))
                                        .step_by(node.step.unwrap_or(0.01) as f64),
                                )
                                .changed(),
                            _ => ui
                                .add(egui::DragValue::new(v).speed(node.step.unwrap_or(0.01)))
                                .changed(),
                        }
                    }
                    ControlValue::I64(v) => ui.add(egui::DragValue::new(v)).changed(),
                    ControlValue::U64(v) => ui.add(egui::DragValue::new(v)).changed(),
                    ControlValue::String(v) | ControlValue::AssetRef(v) => {
                        if self
                            .document
                            .as_ref()
                            .and_then(|d| d.preset_name_bind.as_ref())
                            == Some(path)
                        {
                            let before = v.clone();
                            ui.text_edit_singleline(v);
                            egui::ComboBox::from_id_salt("saved-presets")
                                .selected_text("Saved presets")
                                .show_ui(ui, |ui| {
                                    for name in &self.preset_names {
                                        ui.selectable_value(v, name.clone(), name);
                                    }
                                });
                            *v != before
                        } else if !hint.choices.is_empty() && options == node.options {
                            let before = v.clone();
                            egui::ScrollArea::horizontal()
                                .id_salt("thumbnails")
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        for choice in &hint.choices {
                                            ui.vertical(|ui| {
                                                let (rect, response) = ui.allocate_exact_size(
                                                    egui::vec2(70.0, 70.0),
                                                    egui::Sense::click(),
                                                );
                                                ui.painter().rect_filled(
                                                    rect,
                                                    6.0,
                                                    if *v == choice.value {
                                                        ui.visuals().selection.bg_fill
                                                    } else {
                                                        egui::Color32::from_rgb(38, 42, 48)
                                                    },
                                                );
                                                let artwork = choice
                                                    .artwork_bind
                                                    .as_ref()
                                                    .and_then(|p| self.values.get(p))
                                                    .and_then(|p| p.value.as_string())
                                                    .or(choice.artwork.as_deref());
                                                if let Some(triangles) = artwork.and_then(|key| {
                                                    self.document.as_ref()?.artwork.get(key)
                                                }) {
                                                    let area = rect.shrink(4.0);
                                                    let mut mesh = egui::Mesh::default();
                                                    for triangle in triangles {
                                                        let base = mesh.vertices.len() as u32;
                                                        for p in &triangle.points {
                                                            mesh.colored_vertex(
                                                                area.min
                                                                    + egui::vec2(
                                                                        p[0] * area.width(),
                                                                        p[1] * area.height(),
                                                                    ),
                                                                egui::Color32::from_rgb(
                                                                    triangle.color[0],
                                                                    triangle.color[1],
                                                                    triangle.color[2],
                                                                ),
                                                            );
                                                        }
                                                        mesh.add_triangle(base, base + 1, base + 2);
                                                    }
                                                    // A single mesh avoids AA fringes on tiny/degenerate imported faces.
                                                    ui.painter()
                                                        .with_clip_rect(area)
                                                        .add(egui::Shape::mesh(mesh));
                                                }
                                                if response.on_hover_text(&choice.label).clicked() {
                                                    *v = choice.value.clone();
                                                }
                                                if ui
                                                    .selectable_label(
                                                        *v == choice.value,
                                                        &choice.label,
                                                    )
                                                    .clicked()
                                                {
                                                    *v = choice.value.clone();
                                                }
                                                if let Some(status) = choice
                                                    .status_bind
                                                    .as_ref()
                                                    .and_then(|p| self.values.get(p))
                                                {
                                                    ui.small(display(&status.value));
                                                }
                                            });
                                        }
                                    });
                                });
                            if hint.navigation {
                                let index = options.iter().position(|o| o == v).unwrap_or(0);
                                ui.horizontal(|ui| {
                                    if ui.button("< Previous").clicked() {
                                        *v = options[(index + options.len() - 1) % options.len()]
                                            .clone();
                                    }
                                    ui.label(format!(
                                        "{} / {} · {}",
                                        index + 1,
                                        options.len(),
                                        hint.choices
                                            .iter()
                                            .find(|c| c.value == *v)
                                            .map(|c| c.label.as_str())
                                            .unwrap_or(v)
                                    ));
                                    if ui.button("Next >").clicked() {
                                        *v = options[(index + 1) % options.len()].clone();
                                    }
                                });
                            }
                            *v != before
                        } else if options.is_empty()
                            && node.options_bind.is_some()
                            && matches!(node.kind, Kind::OptionSet | Kind::Dropdown)
                        {
                            ui.weak("No scene instances — add a model from Asset Browser.");
                            false
                        } else if options.is_empty() {
                            ui.text_edit_singleline(v).changed()
                        } else if node.kind == Kind::OptionSet {
                            let before = v.clone();
                            ui.horizontal_wrapped(|ui| {
                                for option in &options {
                                    ui.selectable_value(v, option.clone(), option);
                                }
                            });
                            *v != before
                        } else {
                            let before = v.clone();
                            egui::ComboBox::from_id_salt("choice")
                                .selected_text(v.as_str())
                                .show_ui(ui, |ui| {
                                    for option in &options {
                                        ui.selectable_value(v, option.clone(), option);
                                    }
                                });
                            *v != before
                        }
                    }
                    ControlValue::Color(v) => ui.color_edit_button_rgba_unmultiplied(v).changed(),
                    ControlValue::Vec2(v) => {
                        ui.horizontal(|ui| {
                            v.iter_mut().enumerate().fold(false, |changed, (i, x)| {
                                ui.add(
                                    egui::DragValue::new(x)
                                        .prefix(["X ", "Y "][i])
                                        .speed(node.step.unwrap_or(0.01))
                                        .suffix(hint.suffix.as_deref().unwrap_or("")),
                                )
                                .changed()
                                    || changed
                            })
                        })
                        .inner
                    }
                    ControlValue::Vec3(v) => {
                        ui.horizontal(|ui| {
                            v.iter_mut().enumerate().fold(false, |changed, (i, x)| {
                                ui.add(
                                    egui::DragValue::new(x)
                                        .prefix(["X ", "Y ", "Z "][i])
                                        .speed(node.step.unwrap_or(0.01))
                                        .suffix(hint.suffix.as_deref().unwrap_or("")),
                                )
                                .changed()
                                    || changed
                            })
                        })
                        .inner
                    }
                    ControlValue::Null => {
                        ui.label("unavailable");
                        false
                    }
                }
            })
            .inner;
        if changed {
            self.request += 1;
            if !self.send(ClientMessage::Edit {
                request: self.request,
                generation: self.generation,
                revision: self.revision,
                control: id.to_owned(),
                value: value.clone(),
            }) {
                return;
            }
            self.pending
                .insert(path.clone(), (self.request, value.clone()));
            if let Some(p) = self.values.get_mut(path) {
                p.value = value;
            }
        }
    }
}
fn display(value: &ControlValue) -> String {
    match value {
        ControlValue::String(v) | ControlValue::AssetRef(v) => v.clone(),
        ControlValue::F64(v) => format!("{v:.2}"),
        ControlValue::U64(v) => v.to_string(),
        ControlValue::I64(v) => v.to_string(),
        ControlValue::Bool(v) => if *v { "Yes" } else { "No" }.into(),
        v => format!("{v:?}"),
    }
}
