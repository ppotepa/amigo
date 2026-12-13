use super::*;

pub(super) fn plate_relight_uniforms(
    sources: &[WgpuPlateRelightSource],
    canvas_size: Vec2,
    depth_mode: f32,
) -> PlateRelightUniform {
    let mut uniform = PlateRelightUniform {
        canvas: [
            canvas_size.x.max(1.0),
            canvas_size.y.max(1.0),
            depth_mode,
            0.0,
        ],
        params0: [0.06, 0.16, 1.05, 0.44],
        params1: [1.00, 1.90, 0.08, 0.16],
        params2: [0.30, 3.60, 0.42, 0.62],
        params3: [1.80, 1.05, 0.016, 0.28],
        params4: [28.0, 0.0, 0.0, 0.0],
        light_pos_rad: [[0.0; 4]; MAX_PLATE_RELIGHT_LIGHTS],
        light_color_intensity: [[0.0; 4]; MAX_PLATE_RELIGHT_LIGHTS],
        light_dir_type: [[0.0; 4]; MAX_PLATE_RELIGHT_LIGHTS],
        light_extra: [[0.0; 4]; MAX_PLATE_RELIGHT_LIGHTS],
    };

    let mut count = 0usize;
    for source in sources
        .iter()
        .filter(|source| plate_relight_source_active(source))
    {
        if count >= MAX_PLATE_RELIGHT_LIGHTS {
            break;
        }
        let PlateRelightSourcePayload::BeaconContract = source.payload else {
            continue;
        };
        let Some(light) = normalize_beacon_source_for_plate_relight(&source.common, canvas_size)
        else {
            continue;
        };
        uniform.light_pos_rad[count] = light.pos_rad;
        uniform.light_color_intensity[count] = light.color_intensity;
        uniform.light_dir_type[count] = light.dir_type;
        uniform.light_extra[count] = light.extra;
        count += 1;
    }

    uniform.canvas[3] = count as f32;
    uniform
}

pub(super) fn plate_relight_sources_from_frame(
    light_sources: &[amigo_render_api::LightSource2dCommon],
) -> Vec<WgpuPlateRelightSource> {
    light_sources
        .iter()
        .map(|source| {
            let payload = beacon_payload_for_light_source(source);
            let mut common = source.clone();

            if !light_source_has_contribution(
                source,
                amigo_render_api::LightContributionKind2d::RelightPlate,
            ) {
                common.status = amigo_render_api::LightSourceStatus2d::Skipped;
                common.reason = "relight_plate_disabled".to_owned();
                return WgpuPlateRelightSource { common, payload };
            }

            if source.status == amigo_render_api::LightSourceStatus2d::Skipped {
                return WgpuPlateRelightSource { common, payload };
            }

            match payload {
                PlateRelightSourcePayload::BeaconContract => {
                    if source.effective_intensity.unwrap_or(0.0) <= 0.001 {
                        common.status = amigo_render_api::LightSourceStatus2d::Skipped;
                        common.reason = "no_visible_light_energy".to_owned();
                    } else {
                        common.status = amigo_render_api::LightSourceStatus2d::Active;
                        common.reason = "relight_plate_active".to_owned();
                    }
                }
                PlateRelightSourcePayload::Unsupported => {
                    common.status = amigo_render_api::LightSourceStatus2d::Skipped;
                    common.reason = match source.emitter_kind {
                        amigo_render_api::LightEmitterKind2d::Beacon => "missing_beacon_payload",
                        amigo_render_api::LightEmitterKind2d::GlobalLight => {
                            "non_spatial_for_plate_relight_v1"
                        }
                        _ => "unsupported_by_plate_relight_v1",
                    }
                    .to_owned();
                }
            }

            WgpuPlateRelightSource { common, payload }
        })
        .collect()
}

pub(super) fn beacon_payload_for_light_source(
    source: &amigo_render_api::LightSource2dCommon,
) -> PlateRelightSourcePayload {
    if source.emitter_kind == amigo_render_api::LightEmitterKind2d::Beacon
        && source.position_px.is_some()
        && source.color_rgba.is_some()
        && source.intensity.is_some()
        && source.effective_intensity.is_some()
        && source.radius_px.is_some()
    {
        PlateRelightSourcePayload::BeaconContract
    } else {
        PlateRelightSourcePayload::Unsupported
    }
}

pub(super) fn light_source_has_contribution(
    source: &amigo_render_api::LightSource2dCommon,
    contribution: amigo_render_api::LightContributionKind2d,
) -> bool {
    source.contributions.contains(&contribution)
}

pub(super) fn plate_relight_source_active(source: &WgpuPlateRelightSource) -> bool {
    source.common.status == amigo_render_api::LightSourceStatus2d::Active
        && matches!(source.payload, PlateRelightSourcePayload::BeaconContract)
        && light_source_has_contribution(
            &source.common,
            amigo_render_api::LightContributionKind2d::RelightPlate,
        )
}

pub(super) fn normalize_beacon_source_for_plate_relight(
    source: &amigo_render_api::LightSource2dCommon,
    aux_size: Vec2,
) -> Option<PlateRelightLight> {
    let position = source.position_px?;
    let color = source.color_rgba?;
    let intensity = source.intensity?;
    let effective_intensity = source.effective_intensity?;
    let radius_px = source.radius_px?;
    let canvas_w = aux_size.x.max(1.0);
    let canvas_h = aux_size.y.max(1.0);
    let uv = [
        (0.5 + position[0] / canvas_w).clamp(0.0, 1.0),
        (0.5 - position[1] / canvas_h).clamp(0.0, 1.0),
    ];
    let radius_uv = (radius_px / canvas_w.min(canvas_h).max(1.0)).clamp(0.015, 0.85);
    let distance_m = source.distance_m.unwrap_or(1.2).max(0.05);
    let z = source
        .z_depth
        .unwrap_or_else(|| relight_light_z_from_distance_m(distance_m))
        .clamp(0.02, 0.98);
    let spec = source
        .camera_response
        .as_ref()
        .map(|response| response.glare.max(response.intensity))
        .unwrap_or(0.7)
        .max(0.7);

    Some(PlateRelightLight {
        pos_rad: [uv[0], uv[1], z, radius_uv],
        color_intensity: [color[0], color[1], color[2], effective_intensity],
        dir_type: [1.0, 0.0, 0.0, 0.0],
        extra: [
            distance_m,
            if effective_intensity > 0.001 && color[3] > 0.001 {
                1.0
            } else {
                0.0
            },
            if intensity > 0.001 { 1.0 } else { 0.0 },
            spec,
        ],
    })
}

#[cfg(test)]
pub(super) fn normalize_beacon_for_plate_relight(
    beacon: &amigo_render_api::BeaconLight2dPrimitive,
    aux_size: Vec2,
) -> PlateRelightLight {
    let canvas = beacon.viewport_canvas_size.unwrap_or(aux_size);
    let canvas_w = canvas.x.max(1.0);
    let canvas_h = canvas.y.max(1.0);
    let center_uv = Vec2::new(
        (0.5 + beacon.center.x / canvas_w).clamp(0.0, 1.0),
        (0.5 - beacon.center.y / canvas_h).clamp(0.0, 1.0),
    );
    let radius_uv = (beacon.halo_radius_px.max(beacon.core_radius_px * 2.0)
        / canvas_w.max(canvas_h))
    .clamp(0.02, 1.2);
    let distance_m = beacon.distance_m.unwrap_or(1.2).max(0.05);
    let z = beacon
        .z_depth
        .unwrap_or_else(|| relight_light_z_from_distance_m(distance_m))
        .clamp(0.0, 1.0);
    let strength =
        beacon.intensity * beacon.glow_strength.max(0.45) * (1.0 + beacon.pulse.max(0.0) * 0.35);
    let is_spot = beacon.beam_enabled && beacon.beam_strength > 0.001;
    let kind = if is_spot { 1.0 } else { 0.0 };
    let dir = Vec2::new(beacon.rotation_radians.cos(), beacon.rotation_radians.sin());
    let cone = if is_spot {
        beacon
            .beam_width_degrees
            .to_radians()
            .cos()
            .clamp(-1.0, 1.0)
    } else {
        -1.0
    };
    let casts_shadow = if beacon.intensity > 0.001 { 1.0 } else { 0.0 };
    let spec = beacon.camera_glare.max(beacon.camera_intensity).max(0.7);
    PlateRelightLight {
        pos_rad: [center_uv.x, center_uv.y, z, radius_uv],
        color_intensity: [beacon.color.r, beacon.color.g, beacon.color.b, strength],
        dir_type: [dir.x, dir.y, cone, kind],
        extra: [
            1.0,
            if beacon.intensity > 0.001 && beacon.color.a > 0.001 {
                1.0
            } else {
                0.0
            },
            casts_shadow,
            spec,
        ],
    }
}

pub(super) fn plate_relight_debug_mode(view: &amigo_render_api::CameraDebugView2d) -> f32 {
    match view.as_str() {
        "relight.plate.aux_depth" => 1.0,
        "relight.plate.aux_height" => 2.0,
        "relight.plate.aux_occluder" => 3.0,
        "relight.plate.aux_valid" => 4.0,
        "relight.plate.surface_reflect" => 5.0,
        "relight.plate.surface_rough" => 6.0,
        "relight.plate.surface_glass" => 7.0,
        "relight.plate.surface_mask" => 8.0,
        "relight.plate.effective_depth" => 9.0,
        "relight.plate.normal" => 10.0,
        "relight.plate.occlusion" => 11.0,
        "relight.plate.contribution" => 12.0,
        "relight.plate.shadow" => 13.0,
        "relight.plate.light_mask" => 14.0,
        "relight.plate.ndl" => 15.0,
        "relight.plate.specular" => 16.0,
        "relight.plate.material_gate" => 17.0,
        "relight.plate.lit_raw" => 18.0,
        _ => 0.0,
    }
}

pub(super) fn relight_light_z_from_distance_m(distance_m: f32) -> f32 {
    let distance = if distance_m.is_finite() {
        distance_m.max(0.05)
    } else {
        1.2
    };
    (0.18 + 0.62 / (1.0 + distance * 0.85)).clamp(0.18, 0.80)
}
