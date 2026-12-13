use amigo_plugin_api::CandidateStatus;
use amigo_scene::{
    RenderContributionsDocument, SceneVec2Document, SceneVectorShapeKindComponentDocument,
};
use amigo_vector_2d_plugin::api::Vector2dCoverage;
use amigo_vector_2d_plugin::runtime::collect_vector_2d_candidates;
use amigo_vector_2d_plugin::scene::{vector_2d_scene_descriptor, Vector2dDocument};

#[test]
fn vector_waterfall_runs_from_descriptor_and_document_to_render_candidate() {
    let descriptor = vector_2d_scene_descriptor();
    assert!(descriptor.is_valid());
    assert_eq!(descriptor.id.as_str(), "amigo.gfx.vector-2d.VectorShape2D");

    let document = Vector2dDocument {
        entity_name: "waterfall-vector".to_owned(),
        render_layer: "world".to_owned(),
        kind: SceneVectorShapeKindComponentDocument::Polyline,
        points: vec![
            SceneVec2Document { x: 0.0, y: 0.0 },
            SceneVec2Document { x: 8.0, y: 8.0 },
        ],
        closed: false,
        radius: 0.0,
        segments: 16,
        stroke_color: None,
        stroke_width: 1.0,
        fill_color: None,
        render_contributions: RenderContributionsDocument::default(),
        material: None,
        z_index: 0.0,
    };

    let candidates = collect_vector_2d_candidates(&[document]);
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].entity_name, "waterfall-vector");
    assert_eq!(candidates[0].status, CandidateStatus::Active);
    assert_eq!(
        candidates[0].coverage,
        Vector2dCoverage::VectorCoverage {
            entity_name: "waterfall-vector".to_owned(),
            render_layer: "world".to_owned(),
        }
    );
    let targets: Vec<&str> = candidates[0]
        .target_ids
        .iter()
        .map(|target| target.0.as_str())
        .collect();
    assert_eq!(targets, ["SceneColor", "SceneAlpha"]);
}
