use super::frame_post_fx::apply_camera_focus_to_rain_glass;
use super::*;
use crate::api::CameraDepthMotion2d;
use crate::CameraFocusTarget2dService;
use crate::CameraFocusTargetDepth2d;
use amigo_assets::{AssetKey, AssetSourceKind, PreparedAsset, PreparedAssetKind};
use amigo_camera_optics_plugin::runtime::{
    Camera2dRuntimeState, CameraAperture2d, CameraAutoExposure2d, CameraDepthOfField2d,
    CameraExposure2d, CameraExposureMode2d, CameraFilm2d, CameraFocus2d, CameraLens2d,
    CameraLensSurface2d, CameraLook2d, CameraShutter2d,
};
use amigo_render_api::render_contribution_roles as roles;
use amigo_render_api::{FocusTarget2d, ScopedPostFx2dStack};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn camera_state_with_rain_profile(profile: Option<String>) -> Camera2dRuntimeState {
    Camera2dRuntimeState {
        id: CameraId("main".to_owned()),
        entity_name: "camera.main".to_owned(),
        mode: CameraExposureMode2d::Manual,
        exposure: CameraExposure2d {
            iso: 800.0,
            compensation: 0.0,
            white_balance: 5600.0,
            nd_stops: 0.0,
            auto: CameraAutoExposure2d {
                target_luma: 0.42,
                adaptation_speed: 0.8,
                min_iso: 100.0,
                max_iso: 3200.0,
            },
        },
        shutter: CameraShutter2d {
            enabled: false,
            speed_s: None,
            fps: 24.0,
            angle: 180.0,
            opacity: 0.0,
            history_mix: 0.0,
            history_mix_2: 0.0,
            edge_rejection: 0.35,
            luma_threshold: 0.04,
            frame_hold: false,
        },
        lens: CameraLens2d {
            profile: "clean_modern_35mm".to_owned(),
            intensity: 0.0,
            aberration_px: None,
            distortion: None,
            vignette: None,
            edge_softness_px: None,
            glare_strength: None,
            dirt: None,
            focal_length_mm: None,
            lens_bloom: None,
            flare_ghosts: None,
            anamorphic_squeeze: None,
            coma: None,
            cat_eye_bokeh: None,
            focus_breathing: None,
        },
        lens_surface: CameraLensSurface2d {
            rain_profile: profile,
        },
        film: CameraFilm2d {
            profile: "neutral_digital_400".to_owned(),
            intensity: 1.0,
            seed: 1986,
            color_shift: None,
            contrast: None,
            saturation: None,
            flicker: None,
            vignette: None,
            toe: None,
            shoulder: None,
            black_lift: None,
            print_fade: None,
            dust: None,
            scratches: None,
            push_pull: None,
            gate_weave: None,
            scan_softness: None,
        },
        look: CameraLook2d {
            profile: "mod/camera/look/custom".to_owned(),
            intensity: 0.75,
        },
        aperture: CameraAperture2d {
            enabled: false,
            f_stop: 8.0,
            focus_distance_m: 5.0,
            focus: CameraFocus2d::None,
            depth_of_field: CameraDepthOfField2d {
                depth_map: None,
                affected_layers: Vec::new(),
                max_blur_px: 28.0,
                depth_contrast: 1.0,
                focus_width: 0.055,
                foreground_blur_boost: 1.15,
                background_blur_boost: 1.0,
                edge_aware: true,
                invert_depth: false,
                debug_view: "final".to_owned(),
                aperture_blades: 7,
                aperture_roundness: 0.72,
                aperture_rotation_degrees: 0.0,
                sample_count: 64,
                highlight_threshold: 0.68,
                highlight_knee: 0.18,
                highlight_gain: 1.45,
                highlight_saturation: 1.10,
            },
        },
        render_contributions: amigo_render_api::RenderContributionSet::from_pairs([
            (roles::CAMERA_PROJECTION, true),
            (roles::CAMERA_EXPOSURE, true),
            (roles::CAMERA_SHUTTER, true),
            (roles::CAMERA_OPTICS, true),
            (roles::CAMERA_FOCUS_BLUR, true),
            (roles::CAMERA_LENS_SURFACE, true),
            (roles::CAMERA_FILM, true),
            (roles::CAMERA_LOOK, true),
            (roles::CAMERA_SCAN_OUTPUT, true),
        ]),
    }
    .normalized()
}

fn test_asset_catalog_with_rain_profile() -> AssetCatalog {
    let assets = AssetCatalog::default();
    assets.mark_prepared(PreparedAsset {
        key: AssetKey::new("rotten-club/camera/rain/test-rain"),
        source: AssetSourceKind::Generated,
        resolved_path: PathBuf::from("mod/camera/rain/test-rain.yml"),
        byte_len: 0,
        kind: PreparedAssetKind::Unknown("camera-rain-glass-profile-2d".to_owned()),
        label: Some("Test Rain".to_owned()),
        format: Some("yaml".to_owned()),
        metadata: BTreeMap::from([
            ("spawn.spawn_rate".to_owned(), "4.0".to_owned()),
            ("compose.opacity".to_owned(), "0.25".to_owned()),
        ]),
    });
    assets
}

fn find_first_rain_glass(stacks: &[ScopedPostFx2dStack]) -> Option<RainGlass2d> {
    stacks.iter().find_map(|stack| {
        stack
            .effects
            .iter()
            .find_map(|instance| instance.effect.as_rain_glass().cloned())
    })
}

#[test]
fn frame_post_fx_stack_inserts_look_between_film_emulsion_and_scan_output() {
    let assets = AssetCatalog::default();
    assets.mark_prepared(PreparedAsset {
        key: AssetKey::new("mod/camera/look/custom"),
        source: AssetSourceKind::Generated,
        resolved_path: PathBuf::from("mod/camera/look/custom.yml"),
        byte_len: 0,
        kind: PreparedAssetKind::Unknown("camera-look-profile-2d".to_owned()),
        label: Some("Custom Look".to_owned()),
        format: Some("yaml".to_owned()),
        metadata: BTreeMap::from([
            ("id".to_owned(), "custom_look".to_owned()),
            ("palette_size".to_owned(), "24".to_owned()),
            ("opacity".to_owned(), "0.8".to_owned()),
        ]),
    });

    let service = CameraService::default();
    service.upsert_2d(camera_state_with_rain_profile(None));

    let stacks = service.frame_post_fx_stacks(Some(&assets));
    let effects = &stacks[0].effects;
    let kinds = effects
        .iter()
        .map(|effect| effect.effect.kind())
        .collect::<Vec<_>>();

    assert_eq!(
        kinds,
        vec![
            "camera_exposure",
            "film_emulsion",
            "color_ramp",
            "scan_output"
        ]
    );
    assert_eq!(effects[2].id.as_str(), "camera:main:6:look");
    assert_eq!(effects[3].id.as_str(), "camera:main:7:scan_output");

    let Some(effect) = effects[2].effect.as_color_ramp() else {
        panic!("expected color_ramp look effect");
    };
    assert_eq!(effect.palette_size, 24);
    assert!((effect.opacity - 0.6).abs() < f32::EPSILON);
}

#[test]
fn bare_camera_render_contributions_do_not_emit_camera_post_fx() {
    let service = CameraService::default();
    let mut camera = camera_state_with_rain_profile(None);

    camera.render_contributions = amigo_render_api::RenderContributionSet::from_pairs([
        (roles::CAMERA_PROJECTION, true),
        (roles::CAMERA_EXPOSURE, false),
        (roles::CAMERA_SHUTTER, false),
        (roles::CAMERA_OPTICS, false),
        (roles::CAMERA_FOCUS_BLUR, false),
        (roles::CAMERA_LENS_SURFACE, false),
        (roles::CAMERA_FILM, false),
        (roles::CAMERA_LOOK, false),
        (roles::CAMERA_SCAN_OUTPUT, false),
    ]);
    camera.shutter.enabled = true;
    camera.shutter.opacity = 0.72;
    camera.lens.intensity = 1.0;
    camera.film.intensity = 1.0;
    camera.aperture.enabled = true;

    service.upsert_2d(camera);

    assert!(service.frame_post_fx_stacks(None).is_empty());
}

#[test]
fn explicit_camera_render_contributions_emit_only_enabled_camera_effects() {
    let service = CameraService::default();
    let mut camera = camera_state_with_rain_profile(None);

    camera.render_contributions = amigo_render_api::RenderContributionSet::from_pairs([
        (roles::CAMERA_PROJECTION, true),
        (roles::CAMERA_EXPOSURE, true),
        (roles::CAMERA_SHUTTER, false),
        (roles::CAMERA_OPTICS, false),
        (roles::CAMERA_FOCUS_BLUR, true),
        (roles::CAMERA_LENS_SURFACE, false),
        (roles::CAMERA_FILM, false),
        (roles::CAMERA_LOOK, false),
        (roles::CAMERA_SCAN_OUTPUT, false),
    ]);
    camera.aperture.enabled = true;
    camera.aperture.focus = CameraFocus2d::Distance { meters: 6.0 };

    service.upsert_2d(camera);

    let stacks = service.frame_post_fx_stacks(None);
    let kinds = stacks
        .iter()
        .flat_map(|stack| &stack.effects)
        .map(|effect| effect.effect.kind())
        .collect::<Vec<_>>();

    assert_eq!(kinds, vec!["camera_exposure", "focus_blur"]);
}

#[test]
fn lens_rain_override_replaces_profile_in_camera_stack() {
    let service = CameraService::default();
    let camera =
        camera_state_with_rain_profile(Some("rotten-club/camera/rain/test-rain".to_owned()));
    service.upsert_2d(camera.clone());

    let assets = test_asset_catalog_with_rain_profile();

    let before = service.frame_post_fx_stacks(Some(&assets));
    let before_rain = find_first_rain_glass(&before).expect("rain profile should resolve");
    assert_eq!(before_rain.spawn_rate, 4.0);
    assert_eq!(before_rain.opacity, 0.25);

    assert!(
        service.update_lens_rain_2d(&camera.id, Some(&assets), |rain| {
            rain.spawn_rate = 22.0;
            rain.opacity = 0.7;
        })
    );

    let after = service.frame_post_fx_stacks(Some(&assets));
    let after_rain = find_first_rain_glass(&after).expect("rain override should resolve");
    assert_eq!(after_rain.spawn_rate, 22.0);
    assert_eq!(after_rain.opacity, 0.7);
}

#[test]
fn clearing_lens_rain_override_restores_profile() {
    let service = CameraService::default();
    let camera =
        camera_state_with_rain_profile(Some("rotten-club/camera/rain/test-rain".to_owned()));
    service.upsert_2d(camera.clone());

    let assets = test_asset_catalog_with_rain_profile();

    assert!(
        service.update_lens_rain_2d(&camera.id, Some(&assets), |rain| {
            rain.spawn_rate = 22.0;
        })
    );
    assert!(service.clear_lens_rain_override_2d(&camera.id));

    let stacks = service.frame_post_fx_stacks(Some(&assets));
    let rain = find_first_rain_glass(&stacks).expect("rain profile should resolve");
    assert_eq!(rain.spawn_rate, 4.0);
}

#[test]
fn builtin_camera_preset_updates_main_camera_state() {
    let service = CameraService::default();
    service.upsert_2d(camera_state_with_rain_profile(None));

    assert!(service.apply_builtin_preset_2d(&CameraId::new("main"), "anamorphic_rain"));

    let updated = service
        .main_camera2d()
        .expect("main camera should exist after preset apply");
    assert_eq!(updated.lens.profile, "anamorphic_rain_streak");
    assert_eq!(updated.film.profile, "cinestill_800t_halation");
    assert_eq!(updated.film.seed, 7007);
    assert_eq!(updated.look.profile, "rotten_noir_print");
    assert!((updated.look.intensity - 0.35).abs() < f32::EPSILON);
    assert_eq!(
        updated.lens_surface.rain_profile.as_deref(),
        Some("thin_neon_drizzle")
    );
    assert!(!updated.shutter.enabled);
    assert!((updated.shutter.fps - 24.0).abs() < f32::EPSILON);
    assert!((updated.shutter.angle - 180.0).abs() < f32::EPSILON);
    assert!((updated.shutter.opacity - 0.0).abs() < f32::EPSILON);
    assert_eq!(updated.aperture.f_stop, 2.0);
    assert_eq!(updated.aperture.depth_of_field.sample_count, 64);
    assert!(matches!(
        updated.aperture.focus,
        CameraFocus2d::Distance { meters } if (meters - 5.0).abs() < f32::EPSILON
    ));
}

#[test]
fn camera_focus_distance_is_normalized_to_positive_meters() {
    let mut camera = camera_state_with_rain_profile(None);
    camera.aperture.focus_distance_m = f32::NAN;
    camera.aperture.focus = CameraFocus2d::Distance { meters: -10.0 };

    let normalized = camera.normalized();

    assert!(matches!(
        normalized.aperture.focus,
        CameraFocus2d::Distance { meters } if meters >= 0.2
    ));
    assert!(normalized.aperture.focus_distance_m >= 0.2);
}

fn focus_target_service_with(
    id: &str,
    depth: CameraFocusTargetDepth2d,
) -> CameraFocusTarget2dService {
    let service = CameraFocusTarget2dService::default();
    service.replace_all([crate::CameraFocusTarget2d {
        id: id.to_owned(),
        aliases: ["title".to_owned()].into_iter().collect(),
        kind: crate::CameraFocusTarget2dKind::SceneObject,
        entity_name: Some("title".to_owned()),
        render_layer: Some("title.depth2d".to_owned()),
        source_component: Some("Text2D".to_owned()),
        world_position: None,
        depth,
        visible: true,
    }]);
    service
}

#[test]
fn camera_focus_transition_reaches_distance_target() {
    let service = CameraService::default();
    let mut camera = camera_state_with_rain_profile(None);
    camera.aperture.focus_distance_m = 6.0;
    camera.aperture.focus = CameraFocus2d::Distance { meters: 6.0 };
    service.upsert_2d(camera);
    let targets = focus_target_service_with(
        "entity:title",
        CameraFocusTargetDepth2d::Distance {
            meters: 1.0,
            z_depth: 0.8,
        },
    );

    assert!(service.focus_2d_on_target(&CameraId::main(), "title", &targets, 2.0));
    service.tick_focus_transitions_2d(2.0);

    let camera = service
        .get_2d(&CameraId::main())
        .expect("camera should exist");
    assert!(matches!(
        camera.aperture.focus,
        CameraFocus2d::Distance { meters } if (meters - 1.0).abs() < 0.001
    ));
    assert!(service
        .active_focus_transition_2d(&CameraId::main())
        .is_none());
}

#[test]
fn camera_focus_transition_reaches_depth_target() {
    let service = CameraService::default();
    let mut camera = camera_state_with_rain_profile(None);
    camera.aperture.focus = CameraFocus2d::Depth { value: 0.2 };
    service.upsert_2d(camera);
    let targets = focus_target_service_with(
        "entity:title",
        CameraFocusTargetDepth2d::Depth { z_depth: 0.66 },
    );

    assert!(service.focus_2d_on_target(&CameraId::main(), "title", &targets, 1.0));
    service.tick_focus_transitions_2d(1.0);

    let camera = service
        .get_2d(&CameraId::main())
        .expect("camera should exist");
    assert!(matches!(
        camera.aperture.focus,
        CameraFocus2d::Depth { value } if (value - 0.66).abs() < 0.001
    ));
}

#[test]
fn camera_depth_motion_modulates_distance_focus() {
    let mut camera = camera_state_with_rain_profile(None);
    camera.aperture.focus_distance_m = 8.0;
    camera.aperture.focus = CameraFocus2d::Distance { meters: 8.0 };
    let mut rig = resolve_camera_rig_2d(
        &camera,
        None,
        amigo_2d_spatial::DepthSpace2d::default(),
        CameraQualityProfile2d::default(),
    );

    apply_camera_depth_motion_to_rig(
        &mut rig,
        CameraDepthMotion2d {
            camera_z_m: 2.0,
            ..Default::default()
        },
    );

    assert_eq!(rig.aperture.base_focus_distance_m, Some(8.0));
    assert_eq!(rig.aperture.effective_focus_distance_m, Some(6.0));
}

#[test]
fn previous_z_offset_does_not_directly_change_computed_focus_z_depth() {
    let mut camera = camera_state_with_rain_profile(None);
    camera.aperture.focus_distance_m = 8.0;
    camera.aperture.focus = CameraFocus2d::Distance { meters: 8.0 };
    let mut rig = resolve_camera_rig_2d(
        &camera,
        None,
        amigo_2d_spatial::DepthSpace2d::default(),
        CameraQualityProfile2d::default(),
    );
    let base_focus_z_depth = rig.aperture.computed_focus_z_depth;

    apply_camera_depth_motion_to_rig(
        &mut rig,
        CameraSway2d {
            z_offset: 0.10,
            affects_focus: true,
            ..Default::default()
        }
        .depth_motion(),
    );

    assert_eq!(rig.aperture.computed_focus_z_depth, base_focus_z_depth);
}

#[test]
fn frame_post_fx_stack_maps_distance_focus_to_computed_depth() {
    let service = CameraService::default();
    let mut camera = camera_state_with_rain_profile(None);
    camera.aperture.enabled = true;
    camera.aperture.focus_distance_m = 6.0;
    camera.aperture.focus = CameraFocus2d::Distance { meters: 6.0 };
    service.upsert_2d(camera);

    let stacks = service.frame_post_fx_stacks(None);
    let focus = stacks
        .iter()
        .flat_map(|stack| &stack.effects)
        .find_map(|instance| instance.effect.as_focus_blur().map(|effect| &effect.focus))
        .expect("focus blur should be present");

    let expected =
        amigo_2d_spatial::distance_to_z_depth(6.0, amigo_2d_spatial::DepthSpace2d::default());
    assert!(matches!(
        focus,
        FocusTarget2d::Depth { value } if (*value - expected).abs() < 0.0001
    ));
}

#[test]
fn rain_glass_focus_uses_resolved_rig_depth_space() {
    let mut camera =
        camera_state_with_rain_profile(Some("rotten-club/camera/rain/test-rain".to_owned()));
    camera.aperture.enabled = true;
    camera.aperture.focus_distance_m = 75.0;
    camera.aperture.focus = CameraFocus2d::Distance { meters: 75.0 };
    let custom_space = amigo_2d_spatial::DepthSpace2d {
        near_m: 1.0,
        far_m: 1500.0,
        curve: amigo_2d_spatial::DepthCurve2d::Logarithmic,
    };
    let rig = crate::runtime::rig::resolve_camera_rig_2d(
        &camera,
        None,
        custom_space,
        CameraQualityProfile2d::Gameplay,
    );
    let mut rain = RainGlass2d {
        enabled: true,
        opacity: 0.5,
        spawn_limit: 8,
        z_depth: Some(0.5),
        ..RainGlass2d::default()
    };
    apply_camera_focus_to_rain_glass(&mut rain, &rig);

    let expected = amigo_2d_spatial::distance_to_z_depth(75.0, custom_space);
    assert!(rain.camera_focus_enabled);
    assert!((rain.camera_focus_depth - expected).abs() < 0.0001);
}

#[test]
fn preview_quality_reduces_dof_samples_without_changing_style() {
    let service = CameraService::default();
    let mut camera =
        camera_state_with_rain_profile(Some("rotten-club/camera/rain/test-rain".to_owned()));
    camera.aperture.enabled = true;
    camera.aperture.depth_of_field.sample_count = 64;
    camera.aperture.depth_of_field.highlight_gain = 1.45;
    camera.aperture.focus = CameraFocus2d::Distance { meters: 6.0 };
    let camera_id = camera.id.clone();
    let lens_profile = camera.lens.profile.clone();
    let film_profile = camera.film.profile.clone();
    service.upsert_2d(camera);

    assert!(service.set_quality_profile_2d(&camera_id, CameraQualityProfile2d::Preview));

    let assets = test_asset_catalog_with_rain_profile();
    let stacks = service.frame_post_fx_stacks(Some(&assets));
    let focus_blur = stacks
        .iter()
        .flat_map(|stack| &stack.effects)
        .find_map(|instance| instance.effect.as_focus_blur())
        .expect("focus blur should be present");
    let rain = find_first_rain_glass(&stacks).expect("rain glass should be present");

    assert_eq!(focus_blur.sample_count, 32);
    assert!((focus_blur.highlight_gain - 1.16).abs() < 0.0001);
    assert!(rain.quality_scale < 1.0);
    let camera = service.get_2d(&camera_id).expect("camera should exist");
    assert_eq!(camera.lens.profile, lens_profile);
    assert_eq!(camera.film.profile, film_profile);
}

#[test]
fn debug_quality_keeps_rain_buffers_full_resolution() {
    let service = CameraService::default();
    let mut camera =
        camera_state_with_rain_profile(Some("rotten-club/camera/rain/test-rain".to_owned()));
    camera.aperture.enabled = true;
    let camera_id = camera.id.clone();
    service.upsert_2d(camera);

    assert!(service.set_quality_profile_2d(&camera_id, CameraQualityProfile2d::Debug));

    let assets = test_asset_catalog_with_rain_profile();
    let stacks = service.frame_post_fx_stacks(Some(&assets));
    let rain = find_first_rain_glass(&stacks).expect("rain glass should be present");

    assert_eq!(rain.quality_scale, 1.0);
}

#[test]
fn builtin_camera_presets_keep_expected_feature_separation() {
    let service = CameraService::default();
    service.upsert_2d(camera_state_with_rain_profile(None));

    assert!(service.apply_builtin_preset_2d(&CameraId::new("main"), "default"));
    let default_camera = service
        .main_camera2d()
        .expect("default camera should resolve");
    assert_eq!(default_camera.look.profile, "");
    assert_eq!(
        default_camera.lens_surface.rain_profile.as_deref(),
        Some("realistic_lens_rain")
    );
    assert!((default_camera.film.intensity - 0.42).abs() < f32::EPSILON);

    assert!(service.apply_builtin_preset_2d(&CameraId::new("main"), "cctv"));
    let cctv = service.main_camera2d().expect("cctv camera should resolve");
    assert!(cctv.shutter.enabled);
    assert!((cctv.shutter.fps - 12.0).abs() < f32::EPSILON);

    assert!(service.apply_builtin_preset_2d(&CameraId::new("main"), "anamorphic_rain"));
    let anamorphic = service
        .main_camera2d()
        .expect("anamorphic camera should resolve");
    assert_eq!(
        anamorphic.lens_surface.rain_profile.as_deref(),
        Some("thin_neon_drizzle")
    );

    assert!(service.apply_builtin_preset_2d(&CameraId::new("main"), "noir"));
    let noir = service.main_camera2d().expect("noir camera should resolve");
    assert_eq!(noir.film.profile, "noir_mono_soft");
    assert_eq!(noir.look.profile, "rotten_noir_print");
}
