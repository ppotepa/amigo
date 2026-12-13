use super::*;

pub(super) fn validate_epoch(g: u64, r: u64, actual_g: u64, actual_r: u64) -> Result<(), String> {
    if g != actual_g || r != actual_r {
        Err("stale scene or layout".into())
    } else {
        Ok(())
    }
}
pub(super) fn refresh_asset_source_from_snapshot(
    generation: u64,
    revision: u64,
    actual_generation: u64,
    actual_revision: u64,
    source_id: &str,
    source_revision: u64,
    assets: &amigo_assets::AssetCatalog,
) -> Result<(), String> {
    if generation != actual_generation || revision != actual_revision {
        return Err("panel layout changed; refresh before refreshing assets".into());
    }
    let source = assets
        .asset_sources()
        .into_iter()
        .find(|source| source.id.as_str() == source_id)
        .ok_or_else(|| format!("unknown asset source {source_id}"))?;
    let snapshot = assets
        .asset_source_snapshot(&source.id)
        .ok_or_else(|| format!("unknown asset source {source_id}"))?;
    if snapshot.revision != source_revision {
        return Err("asset catalog changed; refresh before refreshing assets".into());
    }
    if !snapshot.source.refreshable {
        return Err(format!("asset source {source_id} is not refreshable"));
    }
    if !assets.refresh_asset_source(&source.id) {
        return Err(format!("asset source {source_id} has no assets"));
    }
    Ok(())
}

pub(super) fn apply_asset_intent_to_document(
    document: &PanelDocument,
    generation: u64,
    revision: u64,
    intent: PanelAssetIntent,
    assets: &amigo_assets::AssetCatalog,
    handlers: &[Arc<dyn PanelAssetIntentHandler>],
) -> Result<(), String> {
    if intent.generation != generation || intent.revision != revision {
        return Err("panel layout changed; refresh before using an asset".into());
    }
    let browser = document
        .asset_browser
        .as_ref()
        .ok_or_else(|| "this panel does not declare asset browser actions".to_owned())?;
    if browser.add_usage.as_deref() != Some(intent.usage.as_str())
        && browser.replace_usage.as_deref() != Some(intent.usage.as_str())
    {
        return Err(format!(
            "asset usage `{}` is not declared by this panel",
            intent.usage
        ));
    }
    let source = assets
        .asset_sources()
        .into_iter()
        .find(|source| source.id.as_str() == intent.source_id)
        .and_then(|source| assets.asset_source_snapshot(&source.id))
        .ok_or_else(|| format!("unknown asset source {}", intent.source_id))?;
    if source.revision != intent.source_revision {
        return Err("asset catalog changed; refresh before using an asset".into());
    }
    let entry = source
        .entries
        .iter()
        .find(|entry| entry.key.as_str() == intent.asset_id)
        .ok_or_else(|| format!("unknown asset {}", intent.asset_id))?;
    if !matches!(entry.state, amigo_assets::AssetBrowserEntryState::Ready) {
        return Err(format!("asset {} is not ready", intent.asset_id));
    }
    for handler in handlers {
        if let Some(result) = handler.handle_asset_intent(&intent) {
            return result;
        }
    }
    Err(format!(
        "no domain handler accepts asset usage `{}`",
        intent.usage
    ))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn apply_edit(
    doc: &PanelDocument,
    g: u64,
    r: u64,
    actual_g: u64,
    actual_r: u64,
    id: &str,
    value: amigo_runtime_control::ControlValue,
    controls: &RuntimeControlService,
    events: &ScriptEventQueue,
) -> Result<(), String> {
    validate_epoch(g, r, actual_g, actual_r)?;
    doc.validate_bindings(&controls.registry_snapshot())?;
    validate_enabled(doc, id, controls)?;
    let node = doc
        .nodes()
        .into_iter()
        .find(|n| n.id.as_deref() == Some(id))
        .ok_or("unknown control")?;
    let path = node
        .value_bind
        .as_ref()
        .ok_or("control has no value binding")?;
    if let Some(number) = value.as_f64()
        && (!number.is_finite()
            || node.min.is_some_and(|min| number < f64::from(min))
            || node.max.is_some_and(|max| number > f64::from(max)))
    {
        return Err("value outside control range".into());
    }
    let options = runtime_options(node, controls)?;
    if !options.is_empty()
        && !value
            .as_string()
            .is_some_and(|v| options.iter().any(|o| o == v))
    {
        return Err("unknown option".into());
    }
    controls.set(path, value).map_err(|e| e.to_string())?;
    if let Some(binding) = &node.on_change {
        let mut payload = binding.payload.clone();
        payload.push(path.clone());
        events.publish(ScriptEvent::new(binding.event.clone(), payload));
    }
    Ok(())
}

pub(super) fn runtime_options(
    node: &amigo_scene::SceneUiNodeComponentDocument,
    controls: &RuntimeControlService,
) -> Result<Vec<String>, String> {
    let Some(path) = &node.options_bind else {
        return Ok(node.options.clone());
    };
    let options = controls
        .get(path)
        .map_err(|error| error.to_string())?
        .as_string()
        .unwrap_or_default()
        .split('\n')
        .filter(|option| !option.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    Ok(options)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn apply_reset(
    doc: &PanelDocument,
    generation: u64,
    revision: u64,
    actual_generation: u64,
    actual_revision: u64,
    id: &str,
    controls: &RuntimeControlService,
    events: &ScriptEventQueue,
) -> Result<(), String> {
    validate_epoch(generation, revision, actual_generation, actual_revision)?;
    doc.validate_bindings(&controls.registry_snapshot())?;
    validate_enabled(doc, id, controls)?;
    let node = doc
        .nodes()
        .into_iter()
        .find(|node| node.id.as_deref() == Some(id))
        .ok_or("unknown control")?;
    let path = node
        .value_bind
        .as_ref()
        .ok_or("control has no value binding")?;
    controls.reset(path).map_err(|error| error.to_string())?;
    if let Some(binding) = &node.on_change {
        let mut payload = binding.payload.clone();
        payload.push(path.clone());
        events.publish(ScriptEvent::new(binding.event.clone(), payload));
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
pub(super) fn apply_click(
    doc: &PanelDocument,
    generation: u64,
    revision: u64,
    actual_generation: u64,
    actual_revision: u64,
    id: &str,
    controls: &RuntimeControlService,
    events: &ScriptEventQueue,
) -> Result<(), String> {
    validate_epoch(generation, revision, actual_generation, actual_revision)?;
    validate_enabled(doc, id, controls)?;
    let node = doc
        .nodes()
        .into_iter()
        .find(|node| node.id.as_deref() == Some(id))
        .ok_or("unknown control")?;
    let binding = node
        .on_click
        .as_ref()
        .ok_or("control has no click action")?;
    events.publish(ScriptEvent::new(
        binding.event.clone(),
        binding.payload.clone(),
    ));
    Ok(())
}
pub(super) fn snapshot_panel(
    generation: u64,
    revision: u64,
    document: &PanelDocument,
    controls: &RuntimeControlService,
    presets: &crate::PresetService,
    assets: Option<&amigo_assets::AssetCatalog>,
) -> Result<PanelSnapshot, String> {
    let registry = controls.registry_snapshot();
    document.validate_bindings(&registry)?;
    let paths = document.binding_paths().into_iter().collect::<Vec<_>>();
    let batch = controls
        .get_many(&paths)
        .map_err(|error| error.to_string())?;
    let mut values = BTreeMap::new();
    for path in paths {
        let property = registry
            .property(&path)
            .ok_or_else(|| format!("unknown binding {path}"))?;
        let value = batch
            .get(&path)
            .cloned()
            .ok_or_else(|| format!("missing value {path}"))?;
        values.insert(
            path.clone(),
            PropertySnapshot {
                path,
                value,
                value_type: property.value_type,
                writable: property.writable,
                range: property.range.clone(),
                description: property.description.clone(),
            },
        );
    }
    let preset_names = document
        .preset_domain_bind
        .as_ref()
        .and_then(|path| batch.get(path))
        .and_then(|value| value.as_string())
        .map(|domain| presets.list_for(domain))
        .unwrap_or_else(|| presets.list());
    Ok(PanelSnapshot {
        generation,
        revision,
        document: document.clone(),
        preset_names,
        values,
        asset_browser: document
            .asset_browser
            .as_ref()
            .and_then(|browser| assets.map(|assets| asset_browser_snapshot(assets, browser))),
    })
}

pub(super) fn asset_browser_snapshot(
    assets: &amigo_assets::AssetCatalog,
    browser: &PanelAssetBrowserDocument,
) -> PanelAssetBrowserSnapshot {
    let sources = assets
        .asset_sources()
        .into_iter()
        .filter_map(|source| {
            let snapshot = assets.asset_source_snapshot(&source.id)?;
            Some(PanelAssetSourceSnapshot {
                id: snapshot.source.id.as_str().to_owned(),
                label: snapshot.source.label,
                refreshable: snapshot.source.refreshable,
                revision: snapshot.revision,
                state: match snapshot.state {
                    amigo_assets::AssetSourceCatalogState::Empty => PanelAssetSourceState::Empty,
                    amigo_assets::AssetSourceCatalogState::Loading => {
                        PanelAssetSourceState::Loading
                    }
                    amigo_assets::AssetSourceCatalogState::Ready => PanelAssetSourceState::Ready,
                    amigo_assets::AssetSourceCatalogState::Failed { failed_assets } => {
                        PanelAssetSourceState::Failed { failed_assets }
                    }
                },
                entries: snapshot
                    .entries
                    .into_iter()
                    .map(|entry| PanelAssetEntrySnapshot {
                        id: entry.key.as_str().to_owned(),
                        label: entry
                            .key
                            .as_str()
                            .rsplit('/')
                            .next()
                            .unwrap_or(entry.key.as_str())
                            .to_owned(),
                        tags: entry.tags,
                        kind: entry.kind.map(|kind| format!("{kind:?}")),
                        state: match entry.state {
                            amigo_assets::AssetBrowserEntryState::Unloaded => {
                                PanelAssetEntryState::Unloaded
                            }
                            amigo_assets::AssetBrowserEntryState::Loading => {
                                PanelAssetEntryState::Loading
                            }
                            amigo_assets::AssetBrowserEntryState::Ready => {
                                PanelAssetEntryState::Ready
                            }
                            amigo_assets::AssetBrowserEntryState::Failed { message } => {
                                PanelAssetEntryState::Failed { message }
                            }
                        },
                    })
                    .collect(),
            })
        })
        .collect::<Vec<_>>();
    PanelAssetBrowserSnapshot {
        selected_source: browser
            .preferred_source
            .as_ref()
            .filter(|preferred| sources.iter().any(|source| &source.id == *preferred))
            .cloned()
            .or_else(|| sources.first().map(|source| source.id.clone())),
        sources,
    }
}
pub(super) fn validate_enabled(
    doc: &PanelDocument,
    id: &str,
    controls: &RuntimeControlService,
) -> Result<(), String> {
    fn visit(
        node: &amigo_scene::SceneUiNodeComponentDocument,
        id: &str,
        controls: &RuntimeControlService,
        parents_enabled: bool,
    ) -> Result<Option<bool>, String> {
        let mut enabled = parents_enabled;
        for path in [&node.visible_bind, &node.enabled_bind]
            .into_iter()
            .flatten()
        {
            enabled &= controls
                .get(path)
                .map_err(|e| e.to_string())?
                .as_bool()
                .ok_or("enable/visibility binding must be boolean")?;
        }
        if node.id.as_deref() == Some(id) {
            return Ok(Some(enabled));
        }
        for child in &node.children {
            if let Some(found) = visit(child, id, controls, enabled)? {
                return Ok(Some(found));
            }
        }
        Ok(None)
    }
    match visit(&doc.root, id, controls, true)? {
        Some(true) => Ok(()),
        Some(false) => Err("control is disabled or hidden".into()),
        None => Err("unknown control".into()),
    }
}
