use super::*;
use amigo_render_api::RenderPrimitive2d;

#[test]
fn plate_relight_debug_mode_maps_camera_debug_views() {
    assert_eq!(
        plate_relight_debug_mode(&amigo_render_api::CameraDebugView2d::final_output()),
        0.0
    );
    assert_eq!(
        plate_relight_debug_mode(&amigo_render_api::CameraDebugView2d::new(
            "relight.plate.aux_depth"
        )),
        1.0
    );
    assert_eq!(
        plate_relight_debug_mode(&amigo_render_api::CameraDebugView2d::new(
            "relight.plate.surface_mask"
        )),
        8.0
    );
    assert_eq!(
        plate_relight_debug_mode(&amigo_render_api::CameraDebugView2d::new(
            "relight.plate.effective_depth"
        )),
        9.0
    );
    assert_eq!(
        plate_relight_debug_mode(&amigo_render_api::CameraDebugView2d::new(
            "relight.plate.normal"
        )),
        10.0
    );
    assert_eq!(
        plate_relight_debug_mode(&amigo_render_api::CameraDebugView2d::new(
            "relight.plate.contribution"
        )),
        12.0
    );
    assert_eq!(
        plate_relight_debug_mode(&amigo_render_api::CameraDebugView2d::new(
            "relight.plate.shadow"
        )),
        13.0
    );
    assert_eq!(
        plate_relight_debug_mode(&amigo_render_api::CameraDebugView2d::new(
            "relight.plate.light_mask"
        )),
        14.0
    );
    assert_eq!(
        plate_relight_debug_mode(&amigo_render_api::CameraDebugView2d::new(
            "relight.plate.lit_raw"
        )),
        18.0
    );
}

#[test]
fn plate_relight_light_z_from_distance_is_visible_for_cursor_lamp() {
    let near = relight_light_z_from_distance_m(0.2);
    let desk = relight_light_z_from_distance_m(1.2);
    let far = relight_light_z_from_distance_m(150.0);
    assert!(near > desk);
    assert!(desk > far);
    assert!((0.35..=0.62).contains(&desk));
    assert!((0.18..=0.30).contains(&far));
}

#[test]
fn plate_relight_light_uniforms_normalize_canvas_coordinates() {
    let beacon = test_beacon("cursor", 0.0, 0.0);
    let light = normalize_beacon_for_plate_relight(
        match &test_renderable_for_beacon("cursor", &beacon).primitive {
            RenderPrimitive2d::RadialLightVisual(primitive) => primitive,
            _ => unreachable!(),
        },
        Vec2::new(1672.0, 941.0),
    );
    assert!((light.pos_rad[0] - 0.5).abs() < 0.001);
    assert!((light.pos_rad[1] - 0.5).abs() < 0.001);
    assert!(light.pos_rad[3] > 0.02 && light.pos_rad[3] < 1.2);
}

#[test]
fn plate_relight_light_uniforms_use_centered_canvas_coordinates() {
    let beacon = test_beacon("cursor", 420.0, -35.0);
    let light = normalize_beacon_for_plate_relight(
        match &test_renderable_for_beacon("cursor", &beacon).primitive {
            RenderPrimitive2d::RadialLightVisual(primitive) => primitive,
            _ => unreachable!(),
        },
        Vec2::new(1672.0, 941.0),
    );
    assert!((light.pos_rad[0] - 0.751).abs() < 0.002);
    assert!((light.pos_rad[1] - 0.537).abs() < 0.002);
}

#[test]
fn plate_relight_light_uniforms_include_beam_as_spot() {
    let mut beacon = test_beacon("spot", 1244.0, 436.0);
    beacon.beam_enabled = true;
    beacon.beam_strength = 1.0;
    beacon.beam_width_degrees = 35.0;
    let light = normalize_beacon_for_plate_relight(
        match &test_renderable_for_beacon("spot", &beacon).primitive {
            RenderPrimitive2d::RadialLightVisual(primitive) => primitive,
            _ => unreachable!(),
        },
        Vec2::new(1672.0, 941.0),
    );
    assert_eq!(light.dir_type[3], 1.0);
    assert!(light.dir_type[2] > 0.0);
}

#[test]
fn plate_relight_light_uniforms_keep_cursor_probe_enabled() {
    let beacon = test_beacon("cursor", 420.0, -35.0);
    let light = normalize_beacon_for_plate_relight(
        match &test_renderable_for_beacon("cursor", &beacon).primitive {
            RenderPrimitive2d::RadialLightVisual(primitive) => primitive,
            _ => unreachable!(),
        },
        Vec2::new(1672.0, 941.0),
    );
    assert_eq!(light.extra[1], 1.0);
    assert_eq!(light.extra[2], 1.0);
    assert!(light.color_intensity[3] > 0.0);
}

#[test]
fn plate_relight_light_uniforms_prefer_explicit_z_depth() {
    let mut beacon = test_beacon("cursor", 420.0, -35.0);
    beacon.distance_m = Some(150.0);
    beacon.z_depth = Some(0.66);
    let light = normalize_beacon_for_plate_relight(
        match &test_renderable_for_beacon("cursor", &beacon).primitive {
            RenderPrimitive2d::RadialLightVisual(primitive) => primitive,
            _ => unreachable!(),
        },
        Vec2::new(1672.0, 941.0),
    );
    assert!((light.pos_rad[2] - 0.66).abs() < 0.001);
}

#[test]
fn plate_relight_status_lists_first_lights() {
    let beacon = test_beacon("cursor", 0.0, 0.0);
    let beacons = [beacon];
    let light_sources = [test_light_source_for_beacon(
        "cursor",
        "lighting.beacons",
        &beacons[0],
        true,
    )];
    let sources = plate_relight_sources_from_frame(&light_sources);
    let summary = light_list_summary(&sources);
    assert!(summary.contains("light_list=cursor:point"));
    assert!(summary.contains("uv=(0.500,0.500)"));
    assert!(summary.contains("radius="));
}

#[test]
fn plate_relight_sources_use_light_source_contract_for_gating() {
    let beacon = test_beacon("disabled", 0.0, 0.0);
    let beacons = [beacon];
    let light_sources = [test_light_source_for_beacon(
        "disabled",
        "lighting.beacons",
        &beacons[0],
        false,
    )];
    let sources = plate_relight_sources_from_frame(&light_sources);

    assert_eq!(sources.len(), 1);
    assert_eq!(
        sources[0].common.status,
        amigo_render_api::LightSourceStatus2d::Skipped
    );
    assert_eq!(sources[0].common.reason, "relight_plate_disabled");
}

#[test]
fn plate_relight_sources_report_zero_energy_as_skipped() {
    let mut beacon = test_beacon("dark", 0.0, 0.0);
    beacon.intensity = 0.0;
    let beacons = [beacon];
    let light_sources = [test_light_source_for_beacon(
        "dark",
        "lighting.beacons",
        &beacons[0],
        true,
    )];
    let sources = plate_relight_sources_from_frame(&light_sources);

    assert_eq!(
        sources[0].common.status,
        amigo_render_api::LightSourceStatus2d::Skipped
    );
    assert_eq!(sources[0].common.reason, "no_visible_light_energy");
}

#[test]
fn plate_relight_sources_report_unsupported_light_kinds() {
    let source = amigo_render_api::LightSource2dCommon::active(
        amigo_render_api::LightSource2dCommonParams {
            owner: "ambient".to_owned(),
            component_kind: "GlobalLight2D".to_owned(),
            emitter_kind: amigo_render_api::LightEmitterKind2d::GlobalLight,
            emitter_id: Some("ambient".to_owned()),
            render_layer: None,
            color_rgba: Some([1.0, 1.0, 1.0, 1.0]),
            intensity: Some(1.0),
            effective_intensity: Some(1.0),
            response: Some(1.0),
            camera_response: None,
            bloom: None,
            radius_px: None,
            falloff: None,
            distance_m: None,
            z_depth: None,
            contributions: vec![amigo_render_api::LightContributionKind2d::RelightPlate],
            reason: "global_light_command".to_owned(),
            position_px: None,
        },
    );
    let light_sources = [source];
    let sources = plate_relight_sources_from_frame(&light_sources);

    assert_eq!(
        sources[0].common.status,
        amigo_render_api::LightSourceStatus2d::Skipped
    );
    assert_eq!(sources[0].common.reason, "non_spatial_for_plate_relight_v1");
}

#[test]
fn direct_asset_candidates_include_mod_root_and_workspace_paths() {
    let aux_asset = AssetKey::new("rotten-club/visual-maps/office-desk/depth_aux_rgba.png");
    let asset = AssetKey::new("rotten-club/visual-maps/office-desk/surface_mask.png");
    let candidates = direct_asset_candidates(&aux_asset, &asset);
    let rendered = candidates
        .iter()
        .map(|path| path.to_string_lossy().replace('\\', "/"))
        .collect::<Vec<_>>();
    assert!(
        rendered
            .iter()
            .any(|path| path.ends_with("visual-maps/office-desk/surface_mask.png"))
    );
    assert!(rendered.iter().any(|path| {
        path.ends_with("mods/rotten-club/visual-maps/office-desk/surface_mask.png")
    }));
    assert!(
        rendered
            .iter()
            .any(|path| path.ends_with("../rotten-club/visual-maps/office-desk/surface_mask.png"))
    );
    assert!(rendered.iter().any(|path| {
        path.ends_with("../../mods/rotten-club/visual-maps/office-desk/surface_mask.png")
    }));
}

#[test]
fn plate_relight_skip_reason_names_are_stable() {
    assert_eq!(
        PlateRelightSkipReason::NoAuxCommand.as_str(),
        "no_aux_command"
    );
    assert_eq!(
        PlateRelightSkipReason::MissingSurfaceTexture.as_str(),
        "missing_surface_texture"
    );
    assert_eq!(
        PlateRelightSkipReason::MissingAuxTexture.as_str(),
        "missing_aux_texture"
    );
}

fn test_beacon(_name: &str, x: f32, y: f32) -> amigo_render_api::BeaconLight2dPrimitive {
    amigo_render_api::BeaconLight2dPrimitive {
        center: Vec2::new(x, y),
        color: ColorRgba::new(1.0, 0.8, 0.5, 1.0),
        intensity: 2.0,
        pulse: 0.0,
        core_radius_px: 18.0,
        halo_radius_px: 520.0,
        glow_strength: 0.85,
        rotation_radians: 0.0,
        beam_enabled: false,
        beam_length_px: 0.0,
        beam_width_degrees: 1.0,
        beam_strength: 0.0,
        aberration_px: 0.0,
        bloom: 0.0,
        camera_intensity: 1.0,
        camera_glare: 1.0,
        overlay_visible: true,
        distance_m: Some(1.2),
        z_depth: None,
        viewport_fit: amigo_render_api::LayeredImageViewportFit2dPrimitive::Cover,
        viewport_canvas_size: Some(Vec2::new(1672.0, 941.0)),
    }
}

fn test_light_source_for_beacon(
    owner: &str,
    render_layer: &str,
    beacon: &amigo_render_api::BeaconLight2dPrimitive,
    relight_enabled: bool,
) -> amigo_render_api::LightSource2dCommon {
    let mut contributions = Vec::new();
    if relight_enabled {
        contributions.push(amigo_render_api::LightContributionKind2d::RelightPlate);
    }
    if beacon.bloom > 0.0 {
        contributions.push(amigo_render_api::LightContributionKind2d::BloomSource);
    }
    if beacon.camera_intensity > 0.0 || beacon.camera_glare > 0.0 {
        contributions.push(amigo_render_api::LightContributionKind2d::CameraFxSource);
    }
    amigo_render_api::LightSource2dCommon::active(amigo_render_api::LightSource2dCommonParams {
        owner: owner.to_owned(),
        component_kind: "BeaconLight2D".to_owned(),
        emitter_kind: amigo_render_api::LightEmitterKind2d::Beacon,
        emitter_id: None,
        render_layer: Some(render_layer.to_owned()),
        color_rgba: Some([
            beacon.color.r,
            beacon.color.g,
            beacon.color.b,
            beacon.color.a,
        ]),
        intensity: Some(beacon.intensity),
        effective_intensity: Some(beacon.intensity * beacon.color.a),
        response: Some(1.0),
        camera_response: Some(amigo_camera::CameraOpticalResponse2d {
            enabled: true,
            intensity: beacon.camera_intensity,
            glare: beacon.camera_glare,
            ..amigo_camera::CameraOpticalResponse2d::default()
        }),
        bloom: Some(beacon.bloom),
        radius_px: Some(beacon.halo_radius_px.max(beacon.core_radius_px)),
        falloff: None,
        distance_m: beacon.distance_m,
        z_depth: beacon.z_depth,
        contributions,
        reason: "active_light_emitter".to_owned(),
        position_px: Some([beacon.center.x, beacon.center.y]),
    })
}

fn test_renderable_for_beacon(
    owner: &str,
    beacon: &amigo_render_api::BeaconLight2dPrimitive,
) -> amigo_render_api::Renderable2dItem {
    amigo_render_api::Renderable2dItem::new(
        amigo_render_api::Renderable2dCommon::world(
            owner.to_owned(),
            "BeaconLight2D".to_owned(),
            "lighting.beacons".to_owned(),
            0.0,
            amigo_render_api::Renderable2dKind::Beacon,
        ),
        amigo_render_api::RenderPrimitive2d::RadialLightVisual(beacon.clone()),
    )
}
