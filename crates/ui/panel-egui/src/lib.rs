//! External egui host for engine-declared panels.
mod assets;
mod nodes;

use amigo_panel_api::*;
use amigo_runtime_control::ControlValue;
use amigo_scene::SceneUiNodeComponentDocument as Node;
use eframe::egui;
use std::{collections::BTreeMap, sync::mpsc, time::Duration};

pub fn run() -> Result<(), String> {
    let (tx, incoming) = mpsc::sync_channel(128);
    std::thread::spawn(move || {
        let mut stdin = std::io::stdin().lock();
        loop {
            match read_message::<ServerMessage>(&mut stdin) {
                Ok(message) => {
                    if tx.send(message).is_err() {
                        break;
                    }
                }
                Err(_) => {
                    let _ = tx.send(ServerMessage::Shutdown);
                    break;
                }
            }
        }
    });
    let (outgoing, rx) = mpsc::sync_channel(128);
    let writer = std::thread::spawn(move || {
        let mut stdout = std::io::stdout().lock();
        while let Ok(message) = rx.recv() {
            if write_message(&mut stdout, &message).is_err() {
                break;
            }
        }
    });
    outgoing
        .send(ClientMessage::Hello {
            version: PROTOCOL_VERSION,
        })
        .map_err(|e| e.to_string())?;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 860.0])
            .with_min_inner_size([840.0, 640.0])
            // A scene panel must remain discoverable when monitors are added,
            // removed, or rearranged. Persisting an old physical position can
            // otherwise launch a healthy process entirely off-screen.
            .with_position([24.0, 24.0]),
        persist_window: false,
        ..Default::default()
    };
    let close_sender = outgoing.clone();
    let result = eframe::run_native(
        "Amigo scene panel",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            cc.egui_ctx.style_mut_of(egui::Theme::Dark, |style| {
                style.spacing.item_spacing = egui::vec2(10.0, 9.0);
                style.spacing.button_padding = egui::vec2(10.0, 6.0);
                style.spacing.slider_width = 165.0;
                style.visuals.selection.bg_fill = egui::Color32::from_rgb(48, 103, 128);
            });
            Ok(Box::new(PanelApp {
                incoming,
                outgoing,
                document: None,
                values: BTreeMap::new(),
                pending: BTreeMap::new(),
                preset_names: Vec::new(),
                asset_browser: None,
                selected_asset_source: None,
                selected_asset: None,
                asset_query: String::new(),
                asset_browser_expanded: true,
                confirm: None,
                generation: 0,
                revision: 0,
                request: 0,
                error: None,
                tabs: BTreeMap::new(),
            }))
        }),
    )
    .map_err(|e| e.to_string());
    if result.is_ok() {
        let _ = close_sender.send(ClientMessage::Close);
    }
    drop(close_sender);
    let _ = writer.join();
    result
}
struct PanelApp {
    incoming: mpsc::Receiver<ServerMessage>,
    outgoing: mpsc::SyncSender<ClientMessage>,
    document: Option<PanelDocument>,
    values: BTreeMap<String, PropertySnapshot>,
    pending: BTreeMap<String, (u64, ControlValue)>,
    preset_names: Vec<String>,
    asset_browser: Option<amigo_panel_api::PanelAssetBrowserSnapshot>,
    selected_asset_source: Option<String>,
    selected_asset: Option<String>,
    asset_query: String,
    asset_browser_expanded: bool,
    confirm: Option<String>,
    generation: u64,
    revision: u64,
    request: u64,
    error: Option<String>,
    tabs: BTreeMap<String, String>,
}
impl PanelApp {
    fn send(&mut self, message: ClientMessage) -> bool {
        if let Err(e) = self.outgoing.try_send(message) {
            self.error = Some(format!("connection busy/disconnected: {e}"));
            return false;
        }
        true
    }
}
impl eframe::App for PanelApp {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        while let Ok(message) = self.incoming.try_recv() {
            match message {
                ServerMessage::Document {
                    version,
                    generation,
                    revision,
                    document,
                } => {
                    if version != PROTOCOL_VERSION {
                        self.error = Some("unsupported panel protocol".into());
                        continue;
                    }
                    self.generation = generation;
                    self.revision = revision;
                    self.values.clear();
                    self.pending.clear();
                    self.confirm = None;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Title(document.title.clone()));
                    self.document = Some(document);
                    self.error = None;
                }
                ServerMessage::Snapshot {
                    generation,
                    revision,
                    acknowledged,
                    preset_names,
                    mut values,
                    asset_browser,
                } => {
                    if generation == self.generation && revision == self.revision {
                        self.preset_names = preset_names;
                        self.pending
                            .retain(|_, (request, _)| *request > acknowledged);
                        for (path, (_, value)) in &self.pending {
                            if let Some(property) = values.get_mut(path) {
                                property.value = value.clone();
                            }
                        }
                        self.values = values;
                        self.asset_browser = asset_browser;
                        if self.selected_asset_source.is_none() {
                            self.selected_asset_source = self
                                .asset_browser
                                .as_ref()
                                .and_then(|browser| browser.selected_source.clone());
                        }
                    }
                }
                ServerMessage::Result { request, error } => {
                    if error.is_some() {
                        self.pending.retain(|_, (r, _)| *r != request);
                    }
                    self.error = error;
                }
                ServerMessage::Diagnostic(error) => {
                    self.error = (!error.is_empty()).then_some(error)
                }
                ServerMessage::Shutdown => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            }
        }
        if let Some(action) = self.confirm.clone() {
            egui::Window::new("Potwierdzenie")
                .collapsible(false)
                .resizable(false)
                .show(&ctx, |ui| {
                    let label = self
                        .document
                        .as_ref()
                        .and_then(|d| {
                            d.nodes()
                                .into_iter()
                                .find(|n| n.id.as_ref() == Some(&action))
                        })
                        .and_then(|n| n.text.as_deref())
                        .unwrap_or(&action);
                    ui.label(format!("Wykonać: {label}?"));
                    ui.horizontal(|ui| {
                        if ui.button("Potwierdź").clicked() {
                            self.click(&action);
                            self.confirm = None;
                        }
                        if ui.button("Anuluj").clicked() {
                            self.confirm = None;
                        }
                    });
                });
        }
        if self.asset_browser.is_some() {
            if self.asset_browser_expanded {
                egui::Panel::left("asset-browser")
                    .default_size(270.0)
                    .min_size(210.0)
                    .max_size(360.0)
                    .resizable(true)
                    .show(root, |ui| {
                        ui.horizontal(|ui| {
                            ui.heading("Asset Browser");
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("Hide").clicked() {
                                        self.asset_browser_expanded = false;
                                    }
                                },
                            );
                        });
                        self.asset_browser(ui);
                    });
            } else {
                egui::Panel::left("asset-browser-toggle")
                    .default_size(42.0)
                    .min_size(32.0)
                    .max_size(60.0)
                    .resizable(false)
                    .show(root, |ui| {
                        if ui.button("Assets ›").clicked() {
                            self.asset_browser_expanded = true;
                        }
                    });
            }
        }
        egui::CentralPanel::default().show(root, |ui| {
            if let Some(error) = &self.error {
                ui.colored_label(egui::Color32::LIGHT_RED, error);
                ui.separator();
            }
            if let Some(doc) = self.document.clone() {
                ui.heading(&doc.title);
                if doc.presentation.values().all(|p| p.pin.is_none()) {
                    egui::ScrollArea::vertical().show(ui, |ui| self.node(ui, &doc.root));
                    return;
                }
                let pin = |node: &Node| {
                    node.id
                        .as_ref()
                        .and_then(|id| doc.presentation.get(id))
                        .and_then(|p| p.pin)
                };
                for node in &doc.root.children {
                    if pin(node) == Some(PanelPin::Top) {
                        self.node(ui, node);
                    }
                }
                ui.separator();
                // Bottom-up footer stays visible; the remaining body owns scrolling.
                let footer_height = if doc
                    .root
                    .children
                    .iter()
                    .any(|n| pin(n) == Some(PanelPin::Bottom))
                {
                    42.0
                } else {
                    0.0
                };
                let body_height = (ui.available_height() - footer_height).max(80.0);
                ui.allocate_ui(egui::vec2(ui.available_width(), body_height), |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if doc.root.children.is_empty() {
                                self.node(ui, &doc.root);
                            } else {
                                for node in &doc.root.children {
                                    if pin(node).is_none() {
                                        self.node(ui, node);
                                    }
                                }
                            }
                        });
                });
                for node in &doc.root.children {
                    if pin(node) == Some(PanelPin::Bottom) {
                        self.node(ui, node);
                    }
                }
            } else {
                ui.label("Connecting to scene…");
            }
        });
        ctx.request_repaint_after(Duration::from_millis(33));
    }
}
