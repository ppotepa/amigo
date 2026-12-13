use super::*;
use crate::state::MODELS;

impl NprPlaygroundService {
    pub fn metadata() -> Value {
        static METADATA: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
        METADATA.get_or_init(Self::build_metadata).clone()
    }
    fn build_metadata() -> Value {
        // Drawing Studio owns the authoring surface. These controls describe
        // real document operations; generic clients must not recreate a second
        // global style editor from renderer implementation fields.
        json!({
            "views": [
                "Sources", "Brushes", "Drawing", "Layers", "Layer Inspector",
                "Paper & Palette", "Drafts & Variants"
            ],
            "presentation_modes": ["native_gpu", "local_rgba", "jpeg"],
            "transient_preview": ["build_up", "solo_layer"],
            "controls": [
                {"id":"source.select","label":"Select source model","readonly":false,"disabled":false},
                {"id":"layer.add","label":"Add layer","readonly":false,"disabled":false},
                {"id":"layer.edit","label":"Replace selected layer","readonly":false,"disabled":false},
                {"id":"layer.enabled","label":"Enable or disable layer","readonly":false,"disabled":false},
                {"id":"layer.duplicate","label":"Duplicate layer","readonly":false,"disabled":false},
                {"id":"layer.delete","label":"Delete layer","readonly":false,"disabled":false},
                {"id":"layer.move","label":"Move layer","readonly":false,"disabled":false},
                {"id":"layer.solo","label":"Solo selected layer","readonly":false,"disabled":false},
                {"id":"layer.build-up","label":"Preview layer build-up","readonly":false,"disabled":false},
                {"id":"brush.assign","label":"Assign pinned brush version","readonly":false,"disabled":false},
                {"id":"brush.save","label":"Save brush version","readonly":false,"disabled":false},
                {"id":"look.apply","label":"Apply saved preset","readonly":false,"disabled":false},
                {"id":"drawing.reset-view","label":"Reset view","readonly":false,"disabled":false}
            ]
        })
    }

    /// Keep every source-changing intent on the same validation path.  The
    /// companion has both the source picker and typed object updates;
    /// accepting an arbitrary model through the latter would bypass the former.
    pub(super) fn validate_source_model(&self, model: &str) -> Result<(), String> {
        if let Some(assets) = self.assets.lock().unwrap().as_ref() {
            if !crate::asset_browser::model_descriptors(assets)
                .iter()
                .any(|candidate| candidate.id == model && candidate.state == "ready")
            {
                return Err("model is not ready".into());
            }
        } else if !MODELS.contains(&model) {
            return Err(format!("unknown built-in source model `{model}`"));
        }
        Ok(())
    }
}

pub(super) fn tracked_look(
    root: Option<&Path>,
    id: Option<&str>,
) -> Result<Option<NprTrackedDocument>, String> {
    id.map(|id| {
        NprTrackedDocument::open(
            authored_path(
                root.ok_or("no active mod")?,
                Path::new(&format!("npr/looks/{id}.npr-look.yml")),
            )?,
            true,
        )
    })
    .transpose()
}

pub(super) fn load_model_defaults(
    root: &Path,
    profile: &NprSceneProfileDocument,
) -> Result<BTreeMap<String, NprLookPatch>, String> {
    let mut defaults = BTreeMap::new();
    for object in profile.objects.values() {
        validate_document_id(&object.model)?;
        if defaults.contains_key(&object.model) {
            continue;
        }
        let path = authored_path(
            root,
            Path::new(&format!("assets/models/{}/npr.model.yml", object.model)),
        )?;
        if path.exists() {
            let document: NprModelOverrideDocument =
                serde_yaml::from_slice(&std::fs::read(path).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
            defaults.insert(object.model.clone(), document.look);
        }
    }
    Ok(defaults)
}

pub(super) fn load_drafts(
    root: &Path,
) -> Result<BTreeMap<String, crate::documents::NprDrawingDraft>, String> {
    let folder = authored_path(root, Path::new("npr/drafts"))?;
    if !folder.exists() {
        return Ok(BTreeMap::new());
    }
    let mut drafts = BTreeMap::new();
    for entry in std::fs::read_dir(&folder).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("yml") {
            continue;
        }
        let draft: crate::documents::NprDrawingDraft =
            serde_yaml::from_slice(&std::fs::read(&path).map_err(|error| error.to_string())?)
                .map_err(|error| format!("{}: {error}", path.display()))?;
        draft.validate()?;
        if drafts.insert(draft.source_model.clone(), draft).is_some() {
            return Err(format!(
                "duplicate NPR drawing draft in {}",
                folder.display()
            ));
        }
    }
    Ok(drafts)
}

pub(super) fn available_looks(root: &Path) -> Result<Vec<String>, String> {
    let folder = authored_path(root, Path::new("npr/looks"))?;
    if !folder.exists() {
        return Ok(vec![]);
    }
    let mut ids = Vec::new();
    for file in std::fs::read_dir(folder).map_err(|e| e.to_string())? {
        let file = file.map_err(|e| e.to_string())?;
        if let Some(id) = file
            .file_name()
            .to_str()
            .and_then(|name| name.strip_suffix(".npr-look.yml"))
        {
            validate_document_id(id)?;
            ids.push(id.to_owned());
        }
    }
    ids.sort();
    Ok(ids)
}

pub(super) fn load_looks(
    root: &Path,
    active: Option<&str>,
) -> Result<BTreeMap<String, NprLookDocument>, String> {
    fn visit(
        root: &Path,
        id: &str,
        looks: &mut BTreeMap<String, NprLookDocument>,
    ) -> Result<(), String> {
        validate_document_id(id)?;
        if looks.contains_key(id) {
            return Ok(());
        }
        if looks.len() >= 256 {
            return Err("too many included looks".into());
        }
        let path = authored_path(root, Path::new(&format!("npr/looks/{id}.npr-look.yml")))?;
        let look: NprLookDocument =
            serde_yaml::from_slice(&std::fs::read(path).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
        let includes = look.includes.clone();
        looks.insert(id.into(), look);
        for include in includes {
            visit(root, &include, looks)?;
        }
        Ok(())
    }
    let mut looks = BTreeMap::new();
    if let Some(id) = active {
        visit(root, id, &mut looks)?;
    }
    Ok(looks)
}

/// Resolves a reusable Look without a scene document.  Preview generation uses
/// this exact authoring path, so includes, pinned brushes and layer ordering
/// cannot diverge between a card and the drawing viewport.
pub(crate) fn resolve_preview_look(
    root: &Path,
    id: &str,
) -> Result<crate::documents::NprResolvedLook, String> {
    let looks = load_looks(root, Some(id))?;
    resolve_look(
        &looks,
        &NprLookPatch::default(),
        Some(id),
        &NprLookPatch::default(),
        &NprLookPatch::default(),
        &NprLookPatch::default(),
    )
}

pub(crate) fn resolve_preview_brushes(
    root: &Path,
    id: &str,
    base: &amigo_render_npr::BrushLibrary,
) -> Result<amigo_render_npr::BrushLibrary, String> {
    let mut library = base.clone();
    for look in load_looks(root, Some(id))?.values() {
        library.merge(&look.look.brushes)?;
    }
    Ok(library)
}

pub(super) fn look_catalog_entry(
    root: &Path,
    id: &str,
    preview: Option<String>,
    preview_error: Option<String>,
) -> Result<LookCatalogEntry, String> {
    let looks = load_looks(root, Some(id))?;
    let includes = looks
        .get(id)
        .ok_or_else(|| format!("missing look: {id}"))?
        .includes
        .clone();
    let resolved_layers = resolve_preview_look(root, id)?.layers;
    let mut brush_references = Vec::new();
    for layer in &resolved_layers.layers {
        let Some(reference) = layer.brush.as_ref().map(|instance| instance.brush.clone()) else {
            continue;
        };
        if !brush_references
            .iter()
            .any(|existing| existing == &reference)
        {
            brush_references.push(reference);
        }
    }
    Ok(LookCatalogEntry {
        id: id.into(),
        includes,
        preview,
        preview_error,
        resolved_layers,
        brush_references,
    })
}
