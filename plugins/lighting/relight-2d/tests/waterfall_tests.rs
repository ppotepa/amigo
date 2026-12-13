use amigo_camera::Relight2dContribution;
use amigo_relight_2d_plugin::runtime::resolve_relight_2d_candidate;

#[test]
fn relight_2d_waterfall_contract_exists() {
    assert_eq!(
        amigo_relight_2d_plugin::plugin::PLUGIN_ID,
        "amigo.lighting.relight-2d"
    );
}

#[test]
fn relight_2d_resolves_candidate_without_contributions_and_declares_targets() {
    let candidate = resolve_relight_2d_candidate(Vec::<Relight2dContribution>::new());

    assert!(candidate.contributions.is_empty());
    let reads: Vec<&str> = candidate.reads.iter().map(|t| t.0.as_str()).collect();
    let writes: Vec<&str> = candidate.writes.iter().map(|t| t.0.as_str()).collect();
    assert_eq!(reads, ["SceneColor", "SceneNormal"]);
    assert_eq!(writes, ["SceneLighting"]);
}
