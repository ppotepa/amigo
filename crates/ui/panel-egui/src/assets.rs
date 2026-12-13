use amigo_panel_api::*;
use eframe::egui;

use super::PanelApp;

impl PanelApp {
    fn send_asset_intent(&mut self, usage: String) {
        let Some(document) = self.document.as_ref() else {
            return;
        };
        let Some(browser) = self.asset_browser.as_ref() else {
            return;
        };
        let Some(source_id) = self.selected_asset_source.as_ref() else {
            return;
        };
        let Some(source) = browser
            .sources
            .iter()
            .find(|source| &source.id == source_id)
        else {
            return;
        };
        let Some(asset_id) = self
            .selected_asset
            .as_ref()
            .filter(|id| source.entries.iter().any(|entry| &entry.id == *id))
        else {
            return;
        };
        self.request += 1;
        self.send(ClientMessage::AssetIntent {
            request: self.request,
            intent: amigo_panel_api::PanelAssetIntent {
                panel_id: document.id.clone(),
                generation: self.generation,
                revision: self.revision,
                source_id: source.id.clone(),
                source_revision: source.revision,
                asset_id: asset_id.clone(),
                usage,
            },
        });
    }
    fn refresh_selected_asset_source(&mut self) {
        let Some(panel_id) = self.document.as_ref().map(|document| document.id.clone()) else {
            return;
        };
        let Some(browser) = self.asset_browser.as_ref() else {
            return;
        };
        let Some(source_id) = self.selected_asset_source.as_ref() else {
            return;
        };
        let Some(source) = browser
            .sources
            .iter()
            .find(|source| &source.id == source_id)
        else {
            return;
        };
        self.request += 1;
        self.send(ClientMessage::RefreshAssetSource {
            request: self.request,
            panel_id,
            generation: self.generation,
            revision: self.revision,
            source_id: source.id.clone(),
            source_revision: source.revision,
        });
    }
    pub(super) fn asset_browser(&mut self, ui: &mut egui::Ui) {
        let Some(browser) = self.asset_browser.clone() else {
            return;
        };
        let source_id = self
            .selected_asset_source
            .clone()
            .filter(|id| browser.sources.iter().any(|source| source.id == *id))
            .or(browser.selected_source.clone())
            .or_else(|| browser.sources.first().map(|source| source.id.clone()));
        let Some(source_id) = source_id else {
            return;
        };
        self.selected_asset_source = Some(source_id.clone());
        let Some(source) = browser.sources.iter().find(|source| source.id == source_id) else {
            return;
        };
        let selected_source_before = self.selected_asset_source.clone();
        ui.small("Choose a source, then use the selected asset in the scene.");
        ui.separator();
        {
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("asset-source")
                    .selected_text(&source.label)
                    .show_ui(ui, |ui| {
                        for choice in &browser.sources {
                            ui.selectable_value(
                                &mut self.selected_asset_source,
                                Some(choice.id.clone()),
                                &choice.label,
                            );
                        }
                    });
                match source.state {
                    amigo_panel_api::PanelAssetSourceState::Empty => {
                        ui.label("No assets");
                    }
                    amigo_panel_api::PanelAssetSourceState::Loading => {
                        ui.label("Loading…");
                    }
                    amigo_panel_api::PanelAssetSourceState::Ready => {
                        ui.label("Ready");
                    }
                    amigo_panel_api::PanelAssetSourceState::Failed { failed_assets } => {
                        ui.colored_label(
                            egui::Color32::LIGHT_RED,
                            format!("{failed_assets} failed"),
                        );
                    }
                }
                if source.refreshable && ui.small_button("Refresh").clicked() {
                    self.refresh_selected_asset_source();
                }
            });
            ui.text_edit_singleline(&mut self.asset_query)
                .on_hover_text("Filter assets in this source");
            let query = self.asset_query.to_lowercase();
            egui::ScrollArea::vertical()
                .max_height(220.0)
                .show(ui, |ui| {
                    for entry in source.entries.iter().filter(|entry| {
                        query.is_empty()
                            || entry.label.to_lowercase().contains(&query)
                            || entry
                                .tags
                                .iter()
                                .any(|tag| tag.to_lowercase().contains(&query))
                    }) {
                        let selected = self.selected_asset.as_deref() == Some(&entry.id);
                        let glyph = if entry.kind.is_some() { "◇" } else { "·" };
                        if ui
                            .add_sized(
                                [ui.available_width(), 36.0],
                                egui::Button::selectable(
                                    selected,
                                    format!("{glyph}  {}", entry.label),
                                ),
                            )
                            .clicked()
                        {
                            self.selected_asset = Some(entry.id.clone());
                        }
                        ui.small(format!("{} · {:?}", entry.tags.join(", "), entry.state));
                    }
                });
            let selected_ready = self.selected_asset.as_ref().is_some_and(|id| {
                source.entries.iter().any(|entry| {
                    entry.id == *id
                        && matches!(entry.state, amigo_panel_api::PanelAssetEntryState::Ready)
                })
            });
            let actions = self
                .document
                .as_ref()
                .and_then(|document| document.asset_browser.clone());
            if let Some(actions) = actions {
                ui.horizontal(|ui| {
                    if let Some(usage) = actions.add_usage {
                        if ui
                            .add_enabled(selected_ready, egui::Button::new("Add to scene"))
                            .clicked()
                        {
                            self.send_asset_intent(usage);
                        }
                    }
                    if let Some(usage) = actions.replace_usage {
                        if ui
                            .add_enabled(selected_ready, egui::Button::new("Replace selected"))
                            .clicked()
                        {
                            self.send_asset_intent(usage);
                        }
                    }
                });
            }
        }
        if self.selected_asset_source != selected_source_before {
            self.selected_asset = None;
        }
    }
}
