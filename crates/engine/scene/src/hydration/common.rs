use crate::*;

pub fn scene_key_from_document(document: &SceneDocument) -> SceneKey {
    SceneKey::new(document.scene.id.clone())
}

pub fn entity_selector_from_document(selector: &SceneEntitySelectorDocument) -> EntitySelector {
    match selector.kind {
        SceneEntitySelectorKindDocument::Entity => EntitySelector::Entity(selector.value.clone()),
        SceneEntitySelectorKindDocument::Tag => EntitySelector::Tag(selector.value.clone()),
        SceneEntitySelectorKindDocument::Group => EntitySelector::Group(selector.value.clone()),
        SceneEntitySelectorKindDocument::Pool => EntitySelector::Pool(selector.value.clone()),
    }
}

impl From<SceneEntitySelectorDocument> for EntitySelector {
    fn from(selector: SceneEntitySelectorDocument) -> Self {
        match selector.kind {
            SceneEntitySelectorKindDocument::Entity => Self::Entity(selector.value),
            SceneEntitySelectorKindDocument::Tag => Self::Tag(selector.value),
            SceneEntitySelectorKindDocument::Group => Self::Group(selector.value),
            SceneEntitySelectorKindDocument::Pool => Self::Pool(selector.value),
        }
    }
}

pub(super) fn lifecycle_for_entity(entity: &SceneEntityDocument) -> SceneEntityLifecycle {
    SceneEntityLifecycle {
        visible: entity.visible,
        simulation_enabled: entity.simulation_enabled,
        collision_enabled: entity.collision_enabled,
    }
}

pub(super) fn property_value_from_document(
    value: &ScenePropertyValueDocument,
) -> ScenePropertyValue {
    match value {
        ScenePropertyValueDocument::Bool(value) => ScenePropertyValue::Bool(*value),
        ScenePropertyValueDocument::Int(value) => ScenePropertyValue::Int(*value),
        ScenePropertyValueDocument::Float(value) => ScenePropertyValue::Float(*value),
        ScenePropertyValueDocument::String(value) => ScenePropertyValue::String(value.clone()),
    }
}

pub(super) fn resolve_scene_audio_clip(source_mod: &str, clip: &str) -> String {
    if clip.contains('/') {
        clip.to_owned()
    } else {
        format!("{source_mod}/audio/{clip}")
    }
}

pub(super) fn lifetime_outcome_from_document(
    outcome: SceneLifetimeExpirationOutcomeDocument,
    pool: Option<String>,
) -> LifetimeExpirationOutcome {
    match outcome {
        SceneLifetimeExpirationOutcomeDocument::Hide => LifetimeExpirationOutcome::Hide,
        SceneLifetimeExpirationOutcomeDocument::Disable => LifetimeExpirationOutcome::Disable,
        SceneLifetimeExpirationOutcomeDocument::Despawn => LifetimeExpirationOutcome::Despawn,
        SceneLifetimeExpirationOutcomeDocument::ReturnToPool => {
            LifetimeExpirationOutcome::ReturnToPool {
                pool: pool.unwrap_or_default(),
            }
        }
    }
}
