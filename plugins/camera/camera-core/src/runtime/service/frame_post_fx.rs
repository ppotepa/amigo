use amigo_assets::AssetCatalog;
use amigo_render_api::{
    post_fx_camera_exposure, post_fx_camera_optics, post_fx_color_ramp, post_fx_film_emulsion,
    post_fx_focus_blur, post_fx_rain_glass, post_fx_scan_output, post_fx_shutter_blur,
    render_contribution_roles as roles,
};
use amigo_render_api::{
    CameraExposure2d, CameraExposureMode2d as PostFxExposureMode2d, FocusBlur2d,
    FocusBlurDebugView2d, FocusTarget2d, PostFx2dInstance, PostFxHost2dId, PostFxPipelineKind,
    PostFxScope2d, RainGlass2d, ScopedPostFx2dStack, ShutterBlur2d,
};

use crate::runtime::rig::{
    apply_camera_depth_motion_to_rig, resolve_camera_rig_2d, ResolvedCameraRig2d,
};
use amigo_camera_profiles_plugin::api::CameraQualitySettings2d;

use super::CameraService;

impl CameraService {
    pub fn frame_post_fx_stacks(&self, assets: Option<&AssetCatalog>) -> Vec<ScopedPostFx2dStack> {
        self.frame_post_fx_stacks_for_depth_space(assets, amigo_2d_spatial::DepthSpace2d::default())
    }

    pub fn frame_post_fx_stacks_for_depth_space(
        &self,
        assets: Option<&AssetCatalog>,
        depth_space: amigo_2d_spatial::DepthSpace2d,
    ) -> Vec<ScopedPostFx2dStack> {
        let Some(camera) = self.main_camera2d() else {
            return Vec::new();
        };
        let quality = self.quality_profile_2d(&camera.id);
        let mut rig = resolve_camera_rig_2d(&camera, assets, depth_space, quality);
        apply_camera_depth_motion_to_rig(&mut rig, self.camera_depth_motion_2d(&camera.id));
        rig.lens_surface.rain = self.resolved_lens_rain_2d(&camera, assets);

        let mut effects = Vec::new();
        let camera_id = rig.camera_id.0.clone();
        let contributions = &rig.render_contributions;

        if contributions.enabled_or(roles::CAMERA_EXPOSURE, false) {
            effects.push(PostFx2dInstance {
                id: format!("camera:{camera_id}:0:camera_exposure").into(),
                effect: post_fx_camera_exposure(
                    CameraExposure2d {
                        mode: match rig.exposure.mode {
                            amigo_camera_optics_plugin::runtime::CameraExposureMode2d::Auto => {
                                PostFxExposureMode2d::Auto
                            }
                            amigo_camera_optics_plugin::runtime::CameraExposureMode2d::Manual => {
                                PostFxExposureMode2d::Manual
                            }
                        },
                        iso: rig.exposure.iso,
                        compensation: rig.exposure.compensation,
                        white_balance: rig.exposure.white_balance,
                        nd_stops: rig.exposure.nd_stops,
                        target_luma: rig.exposure.auto.target_luma,
                        adaptation_speed: rig.exposure.auto.adaptation_speed,
                        min_iso: rig.exposure.auto.min_iso,
                        max_iso: rig.exposure.auto.max_iso,
                        opacity: 1.0,
                    }
                    .normalized(),
                ),
            });
        }

        if contributions.enabled_or(roles::CAMERA_SHUTTER, false)
            && rig.shutter.state.enabled
            && rig.shutter.state.opacity > 0.0
            && rig.shutter.state.exposure_seconds() > 0.0
        {
            effects.push(PostFx2dInstance {
                id: format!("camera:{camera_id}:1:shutter_blur").into(),
                effect: post_fx_shutter_blur(
                    ShutterBlur2d {
                        exposure_seconds: rig.shutter.state.exposure_seconds(),
                        fps: rig.shutter.state.fps,
                        shutter_angle: rig.shutter.state.angle,
                        opacity: rig.shutter.state.opacity,
                        history_mix: rig.shutter.state.history_mix,
                        history_mix_2: rig.shutter.state.history_mix_2,
                        edge_rejection: rig.shutter.state.edge_rejection,
                        luma_threshold: rig.shutter.state.luma_threshold,
                        frame_hold: rig.shutter.state.frame_hold,
                    }
                    .normalized(),
                ),
            });
        }

        let lens = &rig.lens.profile;
        if contributions.enabled_or(roles::CAMERA_OPTICS, false) && rig.lens.intensity > 0.0 {
            effects.push(PostFx2dInstance {
                id: format!("camera:{camera_id}:2:camera_optics").into(),
                effect: post_fx_camera_optics(
                    amigo_render_api::CameraOptics2d {
                        focal_length_mm: lens.focal_length_mm,
                        aberration_px: lens.aberration_px,
                        distortion: lens.distortion,
                        vignette: lens.vignette,
                        edge_softness_px: lens.edge_softness_px,
                        glare_strength: lens.glare_strength,
                        lens_bloom: lens.lens_bloom,
                        flare_ghosts: lens.flare_ghosts,
                        anamorphic_squeeze: lens.anamorphic_squeeze,
                        coma: lens.coma,
                        dirt: lens.dirt,
                        halation_bias: lens.halation_bias,
                        opacity: rig.lens.intensity,
                    }
                    .normalized(),
                ),
            });
        }

        if contributions.enabled_or(roles::CAMERA_FOCUS_BLUR, false) && rig.aperture.state.enabled {
            effects.push(PostFx2dInstance {
                id: format!("camera:{camera_id}:3:focus_blur").into(),
                effect: post_fx_focus_blur(
                    FocusBlur2d {
                        focus: match &rig.aperture.focus {
                            amigo_camera_optics_plugin::runtime::CameraFocus2d::None => {
                                FocusTarget2d::None
                            }
                            amigo_camera_optics_plugin::runtime::CameraFocus2d::RenderLayer {
                                layer,
                            } => FocusTarget2d::RenderLayer {
                                layer: layer.clone(),
                            },
                            amigo_camera_optics_plugin::runtime::CameraFocus2d::SceneObject {
                                object,
                            } => FocusTarget2d::SceneObject {
                                object: object.clone(),
                            },
                            amigo_camera_optics_plugin::runtime::CameraFocus2d::Distance {
                                meters,
                            } => FocusTarget2d::Depth {
                                value: rig.aperture.computed_focus_z_depth.unwrap_or_else(|| {
                                    amigo_2d_spatial::distance_to_z_depth(*meters, rig.depth_space)
                                }),
                            },
                            amigo_camera_optics_plugin::runtime::CameraFocus2d::Depth { value } => {
                                FocusTarget2d::Depth { value: *value }
                            }
                        },
                        f_stop: rig.aperture.state.f_stop,
                        focus_distance_m: rig
                            .aperture
                            .effective_focus_distance_m
                            .unwrap_or(rig.aperture.focus_distance_m),
                        focus_radius: (rig
                            .aperture
                            .effective_focus_distance_m
                            .unwrap_or(rig.aperture.focus_distance_m)
                            .recip()
                            * rig.aperture.state.f_stop)
                            .clamp(0.02, 0.28),
                        blur_radius: ((8.0 - rig.aperture.state.f_stop).max(0.0) * 1.2
                            + lens.cat_eye_bokeh * 4.0
                            + lens.focus_breathing * 2.0)
                            .clamp(0.0, 18.0),
                        anamorphic_ratio: lens.anamorphic_squeeze,
                        cat_eye_bokeh: lens.cat_eye_bokeh,
                        focus_breathing: lens.focus_breathing,
                        opacity: 1.0,
                        depth_map: rig.aperture.depth_of_field.depth_map.clone(),
                        affected_layers: rig.aperture.depth_of_field.affected_layers.clone(),
                        focal_length_mm: lens.focal_length_mm,
                        max_blur_px: rig.aperture.depth_of_field.max_blur_px,
                        depth_contrast: rig.aperture.depth_of_field.depth_contrast,
                        focus_width: rig.aperture.depth_of_field.focus_width,
                        foreground_blur_boost: rig.aperture.depth_of_field.foreground_blur_boost,
                        background_blur_boost: rig.aperture.depth_of_field.background_blur_boost,
                        edge_aware: rig.aperture.depth_of_field.edge_aware,
                        invert_depth: rig.aperture.depth_of_field.invert_depth,
                        debug_view: FocusBlurDebugView2d::parse(
                            &rig.aperture.depth_of_field.debug_view,
                        ),
                        aperture_blades: rig.aperture.depth_of_field.aperture_blades,
                        aperture_roundness: rig.aperture.depth_of_field.aperture_roundness,
                        aperture_rotation_degrees: rig
                            .aperture
                            .depth_of_field
                            .aperture_rotation_degrees,
                        sample_count: ((rig.aperture.depth_of_field.sample_count as f32
                            * rig.quality_settings.dof_sample_scale)
                            .round() as u32)
                            .clamp(12, 96),
                        highlight_threshold: rig.aperture.depth_of_field.highlight_threshold,
                        highlight_knee: rig.aperture.depth_of_field.highlight_knee,
                        highlight_gain: rig.aperture.depth_of_field.highlight_gain
                            * rig.quality_settings.highlight_bokeh_scale,
                        highlight_saturation: rig.aperture.depth_of_field.highlight_saturation,
                    }
                    .normalized(),
                ),
            });
        }

        if contributions.enabled_or(roles::CAMERA_LENS_SURFACE, false) {
            if let Some(mut rain) = rig
                .lens_surface
                .rain
                .clone()
                .filter(|rain| rain.is_active())
            {
                apply_camera_focus_to_rain_glass(&mut rain, &rig);
                apply_camera_quality_to_rain_glass(&mut rain, rig.quality_settings);
                effects.push(PostFx2dInstance {
                    id: format!("camera:{camera_id}:4:rain_glass").into(),
                    effect: post_fx_rain_glass(rain),
                });
            }
        }

        let film = &rig.film.stock;
        if contributions.enabled_or(roles::CAMERA_FILM, false) && rig.film.intensity > 0.0 {
            effects.push(PostFx2dInstance {
                id: format!("camera:{camera_id}:5:film_emulsion").into(),
                effect: post_fx_film_emulsion(
                    amigo_render_api::FilmEmulsion2d {
                        color_shift: film.color_shift,
                        contrast: film.contrast,
                        saturation: film.saturation,
                        toe: film.toe,
                        shoulder: film.shoulder,
                        black_lift: film.black_lift,
                        push_pull: film.push_pull,
                        opacity: rig.film.intensity,
                    }
                    .normalized(),
                ),
            });
        }

        if contributions.enabled_or(roles::CAMERA_LOOK, false) {
            if let Some(mut look) = rig.look.profile.clone().filter(|look| look.is_active()) {
                look.opacity *= rig.look.intensity;
                effects.push(PostFx2dInstance {
                    id: format!("camera:{camera_id}:6:look").into(),
                    effect: post_fx_color_ramp(look.normalized()),
                });
            }
        }

        if contributions.enabled_or(roles::CAMERA_SCAN_OUTPUT, false) && rig.film.intensity > 0.0 {
            effects.push(PostFx2dInstance {
                id: format!("camera:{camera_id}:7:scan_output").into(),
                effect: post_fx_scan_output(
                    amigo_render_api::ScanOutput2d {
                        iso: rig.exposure.iso,
                        flicker: film.flicker,
                        vignette: film.vignette,
                        print_fade: film.print_fade,
                        dust: film.dust,
                        scratches: film.scratches,
                        gate_weave: film.gate_weave,
                        scan_softness: film.scan_softness,
                        opacity: (film.opacity * rig.film.iso_factor * rig.film.intensity)
                            .clamp(0.0, 1.0),
                        seed: rig.film.seed,
                        grain_chroma: film.grain.chroma_amount * rig.film.iso_factor,
                        grain_luma: film.grain.luma_amount,
                        shadow_grain: film.grain.shadow_amount,
                        midtone_grain: film.grain.midtone_amount,
                        highlight_grain: film.grain.highlight_amount,
                        highlight_suppression: film.grain.highlight_suppression,
                        fine_grain_px: film.grain.fine_grain_px,
                        medium_grain_px: film.grain.medium_grain_px,
                        coarse_grain_px: film.grain.coarse_grain_px,
                        clumpiness: film.grain.clumpiness,
                        grain_softness: film.grain.softness,
                        underexposure_grain_boost: film.grain.underexposure_boost,
                        push_process_boost: film.grain.push_process_boost,
                        density_pivot: film.grain.density_pivot,
                        channel_balance: film.grain.channel_balance,
                        temporal_jitter: film.grain.temporal_jitter,
                        grain_regenerate_per_frame: film.grain.regenerate_per_frame,
                    }
                    .normalized(),
                ),
            });
        }

        if effects.is_empty() {
            return Vec::new();
        }

        vec![ScopedPostFx2dStack {
            host_id: PostFxHost2dId::new(format!("camera:{camera_id}:frame")),
            scope: PostFxScope2d::Frame,
            pipeline: PostFxPipelineKind::FrameGraph,
            effects,
        }]
    }

    pub fn camera_render_contributions_summary_for_depth_space(
        &self,
        assets: Option<&AssetCatalog>,
        depth_space: amigo_2d_spatial::DepthSpace2d,
    ) -> String {
        let Some(camera) = self.main_camera2d() else {
            return "render.contributions:\ncomponent=Camera2D skipped reason=no_main_camera"
                .to_owned();
        };
        let quality = self.quality_profile_2d(&camera.id);
        let mut rig = resolve_camera_rig_2d(&camera, assets, depth_space, quality);
        rig.lens_surface.rain = self.resolved_lens_rain_2d(&camera, assets);
        let contributions = &rig.render_contributions;
        let mut lines = Vec::new();
        lines.push("render.contributions:".to_owned());
        lines.push(format!("entity={} component=Camera2D", rig.entity_name));
        push_camera_role_line(
            &mut lines,
            roles::CAMERA_PROJECTION,
            contributions.enabled_or(roles::CAMERA_PROJECTION, true),
            "main_camera",
            "disabled_by_authoring",
        );
        push_camera_role_line(
            &mut lines,
            roles::CAMERA_EXPOSURE,
            contributions.enabled_or(roles::CAMERA_EXPOSURE, false),
            "enabled_by_authoring",
            "disabled_by_authoring_or_default",
        );
        push_camera_role_line(
            &mut lines,
            roles::CAMERA_SHUTTER,
            contributions.enabled_or(roles::CAMERA_SHUTTER, false) && rig.shutter.state.enabled,
            "enabled_by_authoring+shutter_enabled",
            "disabled_by_authoring_or_shutter_disabled",
        );
        push_camera_role_line(
            &mut lines,
            roles::CAMERA_OPTICS,
            contributions.enabled_or(roles::CAMERA_OPTICS, false) && rig.lens.intensity > 0.0,
            "enabled_by_authoring+lens_intensity",
            "disabled_by_authoring_or_zero_intensity",
        );
        push_camera_role_line(
            &mut lines,
            roles::CAMERA_FOCUS_BLUR,
            contributions.enabled_or(roles::CAMERA_FOCUS_BLUR, false) && rig.aperture.state.enabled,
            "enabled_by_authoring+aperture_enabled",
            "disabled_by_authoring_or_aperture_disabled",
        );
        push_camera_role_line(
            &mut lines,
            roles::CAMERA_LENS_SURFACE,
            contributions.enabled_or(roles::CAMERA_LENS_SURFACE, false)
                && rig
                    .lens_surface
                    .rain
                    .as_ref()
                    .is_some_and(|rain| rain.is_active()),
            "enabled_by_authoring+active_lens_surface",
            "disabled_by_authoring_or_no_active_lens_surface",
        );
        push_camera_role_line(
            &mut lines,
            roles::CAMERA_FILM,
            contributions.enabled_or(roles::CAMERA_FILM, false) && rig.film.intensity > 0.0,
            &format!(
                "enabled_by_authoring+film_profile profile={} intensity={} black_lift={}",
                rig.film.state.profile, rig.film.intensity, rig.film.stock.black_lift
            ),
            "disabled_by_authoring_or_zero_intensity",
        );
        push_camera_role_line(
            &mut lines,
            roles::CAMERA_LOOK,
            contributions.enabled_or(roles::CAMERA_LOOK, false)
                && rig
                    .look
                    .profile
                    .as_ref()
                    .is_some_and(|look| look.is_active()),
            "enabled_by_authoring+active_look",
            "disabled_by_authoring_or_no_active_look",
        );
        push_camera_role_line(
            &mut lines,
            roles::CAMERA_SCAN_OUTPUT,
            contributions.enabled_or(roles::CAMERA_SCAN_OUTPUT, false) && rig.film.intensity > 0.0,
            &format!(
                "enabled_by_authoring+film_profile print_fade={} grain_luma={}",
                rig.film.stock.print_fade, rig.film.stock.grain.luma_amount
            ),
            "disabled_by_authoring_or_zero_film_intensity",
        );
        lines.join("\n")
    }
}

fn push_camera_role_line(
    lines: &mut Vec<String>,
    role: &str,
    active: bool,
    active_reason: &str,
    skipped_reason: &str,
) {
    if active {
        lines.push(format!("role {role}: active reason={active_reason}"));
    } else {
        lines.push(format!("role {role}: skipped reason={skipped_reason}"));
    }
}

pub(super) fn apply_camera_focus_to_rain_glass(rain: &mut RainGlass2d, rig: &ResolvedCameraRig2d) {
    let Some(_) = rain.z_depth else {
        rain.camera_focus_enabled = false;
        return;
    };
    let value = rig
        .aperture
        .computed_focus_z_depth
        .or_else(|| match &rig.aperture.focus {
            amigo_camera_optics_plugin::runtime::CameraFocus2d::Distance { meters } => Some(
                amigo_2d_spatial::distance_to_z_depth(*meters, rig.depth_space),
            ),
            amigo_camera_optics_plugin::runtime::CameraFocus2d::Depth { value } => {
                Some(value.clamp(0.0, 1.0))
            }
            _ => None,
        });
    let Some(value) = value else {
        rain.camera_focus_enabled = false;
        return;
    };
    rain.camera_focus_enabled = rig.aperture.state.enabled;
    rain.camera_focus_depth = value;
    rain.camera_focus_width = rig.aperture.depth_of_field.focus_width;
}

fn apply_camera_quality_to_rain_glass(rain: &mut RainGlass2d, quality: CameraQualitySettings2d) {
    let blur_scale = quality.blur_pass_scale.clamp(0.35, 1.5);
    rain.background_blur_px *= blur_scale;
    rain.background_blur_steps = ((rain.background_blur_steps as f32 * blur_scale).round() as u32)
        .clamp(1, rain.background_blur_steps.max(1));

    let mut resolution_scale = quality.rain_glass_resolution_scale.clamp(0.35, 1.0);
    if quality.debug_buffers {
        resolution_scale = 1.0;
    }
    rain.quality_scale = resolution_scale;
}
