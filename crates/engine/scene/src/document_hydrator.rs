use std::sync::{Arc, RwLock};

use amigo_core::{AmigoError, AmigoResult};
use amigo_runtime::ServiceRegistry;

use crate::{SceneCommand, SceneDocument, SceneDocumentResult};

/// Context handed to a document-level hydrator. It reads the document and
/// appends commands; it must not mutate the document.
pub struct SceneDocumentHydrationContext<'a> {
    pub source_mod: &'a str,
    pub document: &'a SceneDocument,
    pub commands: &'a mut Vec<SceneCommand>,
}

/// Hydrates a section of the scene document that is not tied to one entity
/// component. Runs once per scene, before the entity loop.
pub trait SceneDocumentHydrator: Send + Sync {
    /// Unique id. Duplicate ids are rejected at registration.
    fn id(&self) -> &'static str;

    /// Run position. Hydrators run in ascending `(order, id)`; the id only
    /// breaks ties between hydrators with the same order.
    fn order(&self) -> i32;

    fn hydrate_document(
        &self,
        ctx: &mut SceneDocumentHydrationContext<'_>,
    ) -> SceneDocumentResult<()>;
}

#[derive(Default)]
pub struct SceneDocumentHydratorRegistry {
    /// Kept sorted by `(order, id)`.
    hydrators: RwLock<Vec<Arc<dyn SceneDocumentHydrator>>>,
}

impl SceneDocumentHydratorRegistry {
    pub fn register<H>(&self, hydrator: H) -> AmigoResult<()>
    where
        H: SceneDocumentHydrator + 'static,
    {
        let id = hydrator.id();
        let mut hydrators = self
            .hydrators
            .write()
            .expect("scene document hydrator registry poisoned");
        if hydrators.iter().any(|existing| existing.id() == id) {
            return Err(AmigoError::Message(format!(
                "scene document hydrator `{id}` is already registered"
            )));
        }
        hydrators.push(Arc::new(hydrator));
        hydrators.sort_by_key(|hydrator| (hydrator.order(), hydrator.id()));
        Ok(())
    }

    /// Ids in run order.
    pub fn ids(&self) -> Vec<&'static str> {
        self.hydrators
            .read()
            .expect("scene document hydrator registry poisoned")
            .iter()
            .map(|hydrator| hydrator.id())
            .collect()
    }

    /// Runs every hydrator in ascending `(order, id)` order.
    pub fn hydrate(
        &self,
        source_mod: &str,
        document: &SceneDocument,
        commands: &mut Vec<SceneCommand>,
    ) -> SceneDocumentResult<()> {
        let hydrators: Vec<Arc<dyn SceneDocumentHydrator>> = self
            .hydrators
            .read()
            .expect("scene document hydrator registry poisoned")
            .clone();
        for hydrator in hydrators {
            hydrator.hydrate_document(&mut SceneDocumentHydrationContext {
                source_mod,
                document,
                commands,
            })?;
        }
        Ok(())
    }
}

/// Registers a document hydrator. The registry service is created on first
/// registration, so plugin registration order does not matter.
pub fn register_scene_document_hydrator<H>(
    registry: &mut ServiceRegistry,
    hydrator: H,
) -> AmigoResult<()>
where
    H: SceneDocumentHydrator + 'static,
{
    if registry
        .resolve::<SceneDocumentHydratorRegistry>()
        .is_none()
    {
        registry.register(SceneDocumentHydratorRegistry::default())?;
    }
    registry
        .required::<SceneDocumentHydratorRegistry>()?
        .register(hydrator)
}
