use amigo_plugin_api::CandidateStatus;
use amigo_scene::{RenderContributionsDocument, SceneVec2Document, Text2dStyleDocument};
use amigo_text_2d_plugin::api::Text2dCoverage;
use amigo_text_2d_plugin::runtime::collect_text_2d_candidates;
use amigo_text_2d_plugin::scene::{text_2d_scene_descriptor, Text2dDocument};

#[test]
fn text_waterfall_runs_from_descriptor_and_document_to_render_candidate() {
    let descriptor = text_2d_scene_descriptor();
    assert!(descriptor.is_valid());
    assert_eq!(descriptor.id.as_str(), "amigo.gfx.text-2d.Text2D");

    let document = Text2dDocument {
        entity_name: "waterfall-text".to_owned(),
        render_layer: "ui".to_owned(),
        content: "hello".to_owned(),
        font: "font.ttf".to_owned(),
        bounds: SceneVec2Document { x: 64.0, y: 16.0 },
        style: Text2dStyleDocument::default(),
        render_contributions: RenderContributionsDocument::default(),
        z_index: 0.5,
        material: None,
    };

    let candidates = collect_text_2d_candidates(&[document]);
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].entity_name, "waterfall-text");
    assert_eq!(candidates[0].status, CandidateStatus::Active);
    assert_eq!(
        candidates[0].coverage,
        Text2dCoverage::Glyphs {
            entity_name: "waterfall-text".to_owned(),
            render_layer: "ui".to_owned(),
        }
    );
    let targets: Vec<&str> = candidates[0]
        .target_ids
        .iter()
        .map(|target| target.0.as_str())
        .collect();
    assert_eq!(targets, ["SceneColor", "SceneAlpha"]);
}
