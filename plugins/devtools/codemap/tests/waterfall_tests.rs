use amigo_plugin_api::{scene_color, scene_depth};

#[test]
fn codemap_plugin_declares_diagnostics_snapshot_target_and_descriptor() {
    let manifest = include_str!("../plugin.toml");
    assert!(manifest.contains("id = \"amigo.devtools.codemap\""));
    assert!(manifest.contains("reads = [\"DiagnosticsSnapshot\"]"));
    assert!(manifest.contains("writes = [\"DiagnosticsSnapshot\"]"));
    assert!(manifest.contains("channels = [\"devtools.codemap.index\"]"));
    assert!(manifest.contains("renderable = false"));
    // Codemap is a tooling plugin: it never registers a render target, so the
    // shared render targets must not appear among its declared targets.
    assert!(!manifest.contains(scene_color().0.as_str()));
    assert!(!manifest.contains(scene_depth().0.as_str()));
}
