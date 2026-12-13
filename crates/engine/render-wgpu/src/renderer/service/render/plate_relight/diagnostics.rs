use super::*;

pub(super) fn first_light_summary(sources: &[WgpuPlateRelightSource]) -> String {
    let Some(source) = sources
        .iter()
        .find(|source| plate_relight_source_active(source))
    else {
        return "first_light=-".to_owned();
    };
    let PlateRelightSourcePayload::BeaconContract = source.payload else {
        return "first_light=-".to_owned();
    };
    let Some(light) =
        normalize_beacon_source_for_plate_relight(&source.common, Vec2::new(1672.0, 941.0))
    else {
        return "first_light=-".to_owned();
    };
    let kind = if light.dir_type[3] > 0.5 {
        "spot"
    } else {
        "point"
    };
    format!(
        "first_light={} kind={} uv=({:.3},{:.3}) z={:.3} radius={:.3} intensity={:.3} enabled={:.0} casts_shadow={:.0} spec={:.3}",
        source.common.owner,
        kind,
        light.pos_rad[0],
        light.pos_rad[1],
        light.pos_rad[2],
        light.pos_rad[3],
        light.color_intensity[3],
        light.extra[1],
        light.extra[2],
        light.extra[3],
    )
}

pub(super) fn light_list_summary(sources: &[WgpuPlateRelightSource]) -> String {
    let lights = sources
        .iter()
        .filter(|source| plate_relight_source_active(source))
        .take(4)
        .map(|source| {
            let PlateRelightSourcePayload::BeaconContract = source.payload else {
                return "-".to_owned();
            };
            let Some(light) =
                normalize_beacon_source_for_plate_relight(&source.common, Vec2::new(1672.0, 941.0))
            else {
                return "-".to_owned();
            };
            let kind = if light.dir_type[3] > 0.5 {
                "spot"
            } else {
                "point"
            };
            format!(
                "{}:{} uv=({:.3},{:.3}) z={:.3} radius={:.3} intensity={:.3} shadow={:.0} spec={:.2}",
                source.common.owner,
                kind,
                light.pos_rad[0],
                light.pos_rad[1],
                light.pos_rad[2],
                light.pos_rad[3],
                light.color_intensity[3],
                light.extra[2],
                light.extra[3],
            )
        })
        .collect::<Vec<_>>();
    if lights.is_empty() {
        "light_list=-".to_owned()
    } else {
        format!("light_list={}", lights.join(";"))
    }
}

pub(super) fn is_plate_relight_debug(request: &WgpuFrameRenderRequest<'_>) -> bool {
    request
        .camera_debug_view
        .as_str()
        .starts_with("relight.plate.")
}

#[allow(clippy::too_many_arguments)]
pub(super) fn set_status(
    renderer: &mut WgpuSceneRenderer,
    request: &WgpuFrameRenderRequest<'_>,
    reason: PlateRelightSkipReason,
    drawn: bool,
    diagnostic_drawn: bool,
    aux_count: usize,
    light_count: usize,
    selected_aux: Option<&RenderDepthAuxMap2d>,
    surface_asset: Option<&AssetKey>,
    surface_loaded: bool,
    aux_loaded: bool,
    depth_loaded: bool,
) {
    let relight_sources = plate_relight_sources_from_frame(request.world_2d.light_sources);
    let target_overwrite_hint = if is_plate_relight_debug(request) && (drawn || diagnostic_drawn) {
        "if_image_plain_check_post_world_overwrite"
    } else {
        "-"
    };
    renderer.set_plate_relight_last_summary(format!(
        "plate_relight status={} reason={} debug_view={} debug_mode={} drawn={} diagnostic_drawn={} aux_commands={} lights={} selected_aux={} aux_asset={} surface_asset={} surface_loaded={} aux_loaded={} depth_loaded={} target_overwrite_hint={} {} {}",
        if drawn { "drawn" } else { "skipped" },
        reason.as_str(),
        request.camera_debug_view.as_str(),
        plate_relight_debug_mode(&request.camera_debug_view),
        drawn,
        diagnostic_drawn,
        aux_count,
        light_count,
        selected_aux.map(|c| c.owner_entity.as_str()).unwrap_or("-"),
        selected_aux.map(|c| c.asset.as_str()).unwrap_or("-"),
        surface_asset.map(|a| a.as_str()).unwrap_or("-"),
        surface_loaded,
        aux_loaded,
        depth_loaded,
        target_overwrite_hint,
        first_light_summary(relight_sources.as_slice()),
        light_list_summary(relight_sources.as_slice()),
    ));
}

pub(super) fn same_canvas_size(a: Vec2, b: Vec2) -> bool {
    (a.x - b.x).abs() <= 1.0 && (a.y - b.y).abs() <= 1.0
}

pub(super) fn draw_plate_relight_debug_skip(
    renderer: &WgpuSceneRenderer,
    target: &mut WgpuOffscreenTarget,
    color: ColorRgba,
) -> AmigoResult<()> {
    let vertices = vec![
        ColorVertex::new(Vec2::new(-1.0, -1.0), color),
        ColorVertex::new(Vec2::new(1.0, -1.0), color),
        ColorVertex::new(Vec2::new(1.0, 1.0), color),
        ColorVertex::new(Vec2::new(-1.0, -1.0), color),
        ColorVertex::new(Vec2::new(1.0, 1.0), color),
        ColorVertex::new(Vec2::new(-1.0, 1.0), color),
    ];
    let batch = ColorBatch {
        world_depth: false,
        depth_write: false,
        blend_mode: ParticleBlendMode2d::Alpha,
        pencil: false,
        vertices,
    };
    renderer.render_offscreen_batches(
        target,
        wgpu::LoadOp::Clear(wgpu::Color::BLACK),
        &[],
        &[batch],
        &[],
    )
}
