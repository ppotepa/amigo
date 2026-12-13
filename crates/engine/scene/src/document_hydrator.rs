use std::collections::BTreeMap;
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
    /// Unique id; hydrators run in ascending id order, so use an ordering
    /// prefix such as `10-composition`.
    fn id(&self) -> &'static str;

    fn hydrate_document(
        &self,
        ctx: &mut SceneDocumentHydrationContext<'_>,
    ) -> SceneDocumentResult<()>;
}

#[derive(Default)]
pub struct SceneDocumentHydratorRegistry {
    hydrators: RwLock<BTreeMap<&'static str, Arc<dyn SceneDocumentHydrator>>>,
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
        if hydrators.contains_key(id) {
            return Err(AmigoError::Message(format!(
                "scene document hydrator `{id}` is already registered"
            )));
        }
        hydrators.insert(id, Arc::new(hydrator));
        Ok(())
    }

    pub fn ids(&self) -> Vec<&'static str> {
        self.hydrators
            .read()
            .expect("scene document hydrator registry poisoned")
            .keys()
            .copied()
            .collect()
    }

    /// Runs every hydrator in ascending id order.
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
            .values()
            .cloned()
            .collect();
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
