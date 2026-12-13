use amigo_math::{Transform3, Vec2, Vec3};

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

pub(super) fn transform3_for_entity(entity: &SceneEntityDocument) -> Transform3 {
    entity
        .transform3
        .map(transform3_from_document)
        .or_else(|| entity.transform2.map(transform3_from_transform2_document))
        .unwrap_or_default()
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

pub(super) fn transform3_from_document(document: SceneTransform3Document) -> Transform3 {
    Transform3 {
        translation: vec3_from_document(document.translation),
        rotation_euler: vec3_from_document(document.rotation_euler),
        scale: vec3_from_document(document.scale),
    }
}

pub(super) fn transform3_from_transform2_document(document: SceneTransform2Document) -> Transform3 {
    Transform3 {
        translation: Vec3::new(document.translation.x, document.translation.y, 0.0),
        rotation_euler: Vec3::new(0.0, 0.0, document.rotation_radians),
        scale: Vec3::new(document.scale.x, document.scale.y, 1.0),
    }
}

pub(super) fn vec2_from_document(value: crate::SceneVec2Document) -> Vec2 {
    Vec2::new(value.x, value.y)
}

pub(super) fn vec3_from_document(value: crate::SceneVec3Document) -> Vec3 {
    Vec3::new(value.x, value.y, value.z)
}
