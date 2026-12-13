use super::catalog::{
    available_looks, load_drafts, load_looks, load_model_defaults, resolve_preview_look,
};
use super::*;

impl NprPlaygroundService {
    pub fn attach_runtime(
        &self,
        assets: Arc<amigo_assets::AssetCatalog>,
        render: Arc<crate::NprPlaygroundRenderService>,
    ) {
        *self.assets.lock().unwrap() = Some(assets);
        *self.render.lock().unwrap() = Some(render);
    }

    pub fn open_scene(&self, root: &Path, relative: &Path) -> Result<(), String> {
        let path = authored_path(root, relative)?;
        let tracked = NprTrackedDocument::open(path, true)?;
        let profile: NprSceneProfileDocument =
            serde_yaml::from_slice(&tracked.pending).map_err(|e| e.to_string())?;
        let looks = load_looks(root, profile.active_look.as_deref())?;
        let settings = profile.resolve(
            &looks,
            &load_model_defaults(root, &profile)?,
            &NprLookPatch::default(),
        )?;
        let mut restored_variants = BTreeMap::new();
        for (id, patch) in &profile.variants {
            let resolved = resolve_look(
                &BTreeMap::new(),
                &NprLookPatch::default(),
                None,
                patch,
                &NprLookPatch::default(),
                &NprLookPatch::default(),
            )?;
            let mut variant = settings.clone();
            variant.global = resolved.style;
            variant.style_layers = resolved.layers;
            restored_variants.insert(id.clone(), variant);
        }
        let look = profile
            .active_look
            .as_deref()
            .map(|id| {
                NprTrackedDocument::open(
                    authored_path(root, Path::new(&format!("npr/looks/{id}.npr-look.yml")))?,
                    true,
                )
            })
            .transpose()?;
        let catalog_path = authored_path(root, Path::new("npr/catalogs.yml"))?;
        let catalogs: crate::sources::NprCatalogsDocument = if catalog_path.exists() {
            serde_yaml::from_slice(&std::fs::read(catalog_path).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?
        } else {
            Default::default()
        };
        *self.catalogs.lock().unwrap() = catalogs
            .catalogs
            .into_iter()
            .map(|endpoint| NprCatalogSource {
                endpoint,
                state: "unloaded".into(),
                models: vec![],
                error: None,
            })
            .collect();
        self.catalog_updates.lock().unwrap().clear();
        self.imports.lock().unwrap().clear();
        self.thumbnails.lock().unwrap().clear();
        self.thumbnail_updates.lock().unwrap().clear();
        self.look_thumbnails.lock().unwrap().clear();
        self.look_thumbnail_errors.lock().unwrap().clear();
        self.look_thumbnail_retries.lock().unwrap().clear();
        self.look_thumbnail_updates.lock().unwrap().clear();
        self.brush_thumbnails.lock().unwrap().clear();
        self.brush_thumbnail_errors.lock().unwrap().clear();
        self.brush_thumbnail_retries.lock().unwrap().clear();
        self.brush_thumbnail_updates.lock().unwrap().clear();
        if let (Some(assets), Some(render)) = (
            self.assets.lock().unwrap().clone(),
            self.render.lock().unwrap().clone(),
        ) {
            // Register the built-in catalog before the companion handshake.
            // Scene activation and the transport can complete in the same host
            // frame; waiting for the next Update would otherwise expose only
            // asynchronously rediscovered mod assets in the initial snapshot.
            crate::asset_browser::register_models(&assets, root);
            for model in crate::sources::imported_models(root)? {
                let key =
                    amigo_assets::AssetKey::new(format!("npr-playground/models/{}", model.id));
                assets.register_manifest(amigo_assets::AssetManifest {
                    key: key.clone(),
                    source: amigo_assets::AssetSourceKind::Mod(
                        root.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                    ),
                    tags: vec!["mesh-3d".into(), "npr-model".into()],
                });
                assets.begin_external_load(key.clone());
                let (tx, rx) = std::sync::mpsc::channel();
                self.imports.lock().unwrap().push(rx);
                let root = root.to_owned();
                let assets = assets.clone();
                let render = render.clone();
                std::thread::spawn(move || {
                    let result = render.load_model(&model.id, &model.path).map(|_| {
                        crate::asset_browser::register_imported(&assets, &root, &model);
                        model
                    });
                    if let Err(error) = &result {
                        assets.mark_failed(key, error);
                    }
                    let _ = tx.send(result);
                });
            }
        }
        let mut session = self.session.lock().unwrap();
        session.revision += 1;
        session.authored = settings.clone();
        session.baseline = settings.clone();
        session.undo.clear();
        session.redo.clear();
        session.root = Some(root.to_owned());
        session.profile = Some(tracked);
        session.look = look;
        session.baseline_look = profile.active_look.clone();
        session.active_look = profile.active_look;
        session.look_baselines.clear();
        if let Some(id) = session.active_look.clone() {
            session
                .look_baselines
                .insert(id.clone(), resolve_preview_look(root, &id)?);
        }
        session.preview_layer = None;
        session.events.clear();
        session.locked_layers.clear();
        session.available_looks = available_looks(root)?;
        session.model_fingerprint = None;
        session.variants = restored_variants;
        session.drafts = load_drafts(root)?;
        session.camera_gesture = None;
        *self.zoom.lock().unwrap() = Default::default();
        *self.state.settings.lock().unwrap() = settings;
        self.state.set_build_up(1.0);
        self.state.set_solo_layer(None);
        Ok(())
    }

    pub fn domain_snapshot(&self) -> NprPlaygroundSnapshot {
        let s = self.session.lock().unwrap();
        let metadata = Self::metadata();
        NprPlaygroundSnapshot {
            revision: s.revision,
            settings: s.authored.clone(),
            dirty: s.authored != s.baseline || s.active_look != s.baseline_look,
            look_dirty: s
                .active_look
                .as_ref()
                .and_then(|id| s.look_baselines.get(id))
                .is_some_and(|saved| {
                    saved.style != s.authored.global || saved.layers != s.authored.style_layers
                }),
            preview_layer: s.preview_layer.as_ref().map(|layer| layer.id.clone()),
            can_undo: !s.undo.is_empty(),
            can_redo: !s.redo.is_empty(),
            scene: s
                .profile
                .as_ref()
                .and_then(|p| p.path.parent())
                .and_then(|p| p.file_name())
                .map(|p| p.to_string_lossy().into_owned()),
            active_look: s.active_look.clone(),
            available_looks: s.available_looks.clone(),
            included_looks: s
                .look
                .as_ref()
                .and_then(|doc| serde_yaml::from_slice::<NprLookDocument>(&doc.pending).ok())
                .map(|look| look.includes)
                .unwrap_or_default(),
            locked_layers: s.locked_layers.clone(),
            metadata,
            brushes: s.authored.brushes.clone(),
            variants: s.variants.clone(),
            drafts: s.drafts.clone(),
            layer_diagnostics: self
                .render
                .lock()
                .unwrap()
                .as_ref()
                .map(|render| render.layer_diagnostics())
                .unwrap_or_default(),
            build_up: (*self.state.build_up.lock().unwrap()).clamp(0.0, 1.0),
            solo_layer: self.state.solo_layer.lock().unwrap().clone(),
        }
    }

    pub fn advance_camera(&self, seconds: f32) {
        let session = self.session.lock().unwrap();
        if session.profile.is_none() {
            return;
        }
        let mut runtime = self.state.settings.lock().unwrap();
        let distance = runtime.camera_distance;
        let next = self.zoom.lock().unwrap().advance(distance, 0.0, seconds);
        // Interpolation is presentation state. The authored target/revision
        // changes only for a user action, so easing cannot reject queued input.
        runtime.camera_distance = next;
    }
}
