use amigo_math::{Transform3, Vec3};
use amigo_scene::SceneEntityDocument;

pub(super) const MESH_3D_PLUGIN_ID: &str = "amigo.3d.mesh";

/// Entity transform as authored: the 3D transform when present, otherwise the
/// 2D transform lifted into 3D, otherwise identity.
pub(super) fn transform3_for_entity(entity: &SceneEntityDocument) -> Transform3 {
    entity
        .transform3
        .map(|transform| Transform3 {
            translation: vec3(transform.translation),
            rotation_euler: vec3(transform.rotation_euler),
            scale: vec3(transform.scale),
        })
        .or_else(|| {
            entity.transform2.map(|transform| Transform3 {
                translation: Vec3::new(transform.translation.x, transform.translation.y, 0.0),
                rotation_euler: Vec3::new(0.0, 0.0, transform.rotation_radians),
                scale: Vec3::new(transform.scale.x, transform.scale.y, 1.0),
            })
        })
        .unwrap_or_default()
}

fn vec3(value: amigo_scene::SceneVec3Document) -> Vec3 {
    Vec3::new(value.x, value.y, value.z)
}
