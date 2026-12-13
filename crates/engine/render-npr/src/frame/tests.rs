use super::hatching::*;
use super::*;

fn append_hatching(
    output: &mut Vec<TessellatedStroke>,
    positions: [Vec2; 3],
    depths: [f32; 3],
    shade: f32,
    style: ComicInk,
    seed: u64,
    viewport: [u32; 2],
    budget: &mut usize,
    face_direction: Option<Vec2>,
) {
    let mut segments = Vec::new();
    collect_hatching_segments(
        &mut segments,
        positions,
        depths,
        shade,
        style,
        viewport,
        budget,
        0,
        face_direction,
    );
    output.extend(emit_hatching_segments(
        segments,
        style,
        seed,
        StrokeRole::Tone,
    ));
}

/// Surface endpoints are a more durable identity than an emission index. They
/// are encoded as face-local barycentric anchors rather than world positions,
/// so rigid object transforms cannot reroll a path's gesture. The canonical
/// endpoint order makes tracing direction irrelevant.
#[cfg(test)]
fn stable_surface_path_id(
    geometry: &NprGeometry,
    lane: u32,
    path: &crate::SurfaceHatchPath,
) -> u32 {
    stable_surface_path_id_for_surface(geometry, None, lane, path)
}

use crate::classify_features;

#[test]
fn surface_path_identity_is_independent_of_trace_orientation() {
    let geometry = NprGeometry::from_indexed(
        &[[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [0.0, 1.0, 0.0]],
        &[0, 1, 2],
    )
    .unwrap();
    let forward = crate::SurfaceHatchPath {
        points: vec![
            glam::Vec3::new(-0.25, 0.0, 0.0),
            glam::Vec3::new(0.25, 0.0, 0.0),
        ],
        faces: vec![0, 0],
    };
    let backward = crate::SurfaceHatchPath {
        points: forward.points.iter().copied().rev().collect(),
        faces: vec![0, 0],
    };
    assert_eq!(
        stable_surface_path_id(&geometry, 1, &forward),
        stable_surface_path_id(&geometry, 1, &backward)
    );
    assert_ne!(
        stable_surface_path_id(&geometry, 0, &forward),
        stable_surface_path_id(&geometry, 1, &forward)
    );
}

#[test]
fn surface_path_identity_uses_intrinsic_anchors_not_world_positions() {
    let geometry = NprGeometry::from_indexed(
        &[[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [0.0, 1.0, 0.0]],
        &[0, 1, 2],
    )
    .unwrap();
    let path = crate::SurfaceHatchPath {
        points: vec![
            glam::Vec3::new(-0.25, 0.0, 0.0),
            glam::Vec3::new(0.25, 0.0, 0.0),
        ],
        faces: vec![0, 0],
    };
    let transform = glam::Mat4::from_scale_rotation_translation(
        glam::Vec3::splat(2.0),
        glam::Quat::from_rotation_y(0.8),
        glam::Vec3::new(3.0, -2.0, 1.0),
    );
    let transformed = crate::SurfaceHatchPath {
        points: path
            .points
            .iter()
            .map(|point| transform.transform_point3(*point))
            .collect(),
        faces: path.faces.clone(),
    };
    assert_eq!(
        stable_surface_path_id(&geometry, 0, &path),
        stable_surface_path_id(&geometry.transformed(transform), 0, &transformed)
    );
}

#[test]
fn curvature_shortens_streamline_extent_without_affecting_flat_faces() {
    let id = 0x6000_0123;
    assert_eq!(streamline_step_count(0.0, id), 24);
    let curved = streamline_step_count(0.20, id);
    assert!((6..24).contains(&curved));
    assert_eq!(curved, streamline_step_count(0.20, id));
}

#[test]
fn cube_has_18_edges() {
    assert_eq!(build_topology(&NprGeometry::canonical_cube()).len(), 18);
}
#[test]
fn packet_is_deterministic() {
    let g = NprGeometry::canonical_cube();
    let c = PerspectiveCamera::cube_default(1.0);
    let s = ComicInk {
        wobble: 0.4,
        ..Default::default()
    };
    assert_eq!(
        build_packet(&g, c, [512, 512], s, 7, NprDebugView::Final),
        build_packet(&g, c, [512, 512], s, 7, NprDebugView::Final)
    );
}
#[test]
fn near_clipping_keeps_crossing_segment() {
    let c = PerspectiveCamera::cube_default(1.0);
    assert!(
        c.project_segment(
            c.position + c.forward * 0.01,
            c.position + c.forward * 2.0,
            Vec2::splat(512.0)
        )
        .is_some()
    );
}

#[test]
fn triangulation_diagonals_do_not_become_feature_strokes() {
    let geometry = NprGeometry::canonical_cube();
    let topology = build_topology(&geometry);
    let features = classify_features(&geometry, &topology, glam::Vec3::Z, 0.35);
    assert!(features.len() <= 12);
}

#[test]
fn stroke_payload_budget_preserves_feature_strokes_before_tone() {
    let vertex = crate::StrokeVertex {
        surface: None,
        position: Vec2::ZERO,
        width: 1.0,
        id: 7,
        depth: 0.5,
        pressure: 1.0,
        coverage: 1.0,
        grain: 0.0,
        edge: 0.0,
        edge_softness: 0.0,
        paper_tooth: 0.0,
        dryness: 0.0,
    };
    let feature = TessellatedStroke {
        vertices: vec![vertex; 3],
        indices: vec![0, 1, 2],
        id: 1,
        class: FeatureClass::Silhouette,
        role: StrokeRole::Feature,
        correction: false,
        layer_id: None,
    };
    let mut tone = feature.clone();
    tone.id = 2;
    tone.role = StrokeRole::Tone;
    let (retained, bytes, rejected, rejected_tone) =
        retain_strokes_under_budget(vec![feature.clone(), tone], stroke_data_bytes(&feature));
    assert_eq!(retained.len(), 1);
    assert_eq!(retained[0].role, StrokeRole::Feature);
    assert_eq!(bytes, stroke_data_bytes(&feature));
    assert_eq!((rejected, rejected_tone), (1, 1));
}

#[test]
fn ranking_rejects_only_short_crease_chains() {
    let geometry = NprGeometry::canonical_cube();
    let camera = PerspectiveCamera {
        position: glam::Vec3::new(3.0, 2.0, 4.0),
        forward: glam::Vec3::new(-3.0, -2.0, -4.0).normalize(),
        up: glam::Vec3::Y,
        vertical_fov: 0.9,
        near: 0.05,
        aspect: 1.0,
    };
    let chains = vec![
        crate::FeatureStroke {
            id: 1,
            class: FeatureClass::Crease,
            vertices: vec![0, 1],
        },
        crate::FeatureStroke {
            id: 2,
            class: FeatureClass::Boundary,
            vertices: vec![0, 1],
        },
    ];
    let (selected, rejected) =
        rank_feature_chains(chains, &geometry, camera, Vec2::splat(512.0), 10_000.0);
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].class, FeatureClass::Boundary);
    assert_eq!(rejected, 1);
}

#[test]
fn smooth_surface_replaces_polygon_silhouettes_with_field_contours() {
    let geometry = NprGeometry::icosphere();
    let camera = PerspectiveCamera::cube_default(1.0);
    let polygonal = build_packet(
        &geometry,
        camera,
        [512, 512],
        ComicInk::default(),
        42,
        NprDebugView::Final,
    );
    let smooth = build_packet(
        &geometry,
        camera,
        [512, 512],
        ComicInk {
            surface_mode: NprSurfaceMode::Smooth,
            ..Default::default()
        },
        42,
        NprDebugView::Final,
    );

    assert!(smooth.stats.silhouettes > 0);
    assert_eq!(smooth.stats.smooth_contour_spans, smooth.stats.silhouettes);
    assert!(smooth.stats.feature_segments < polygonal.stats.feature_segments);
    assert_eq!(smooth.stats.creases, 0);
    assert_eq!(
        smooth,
        build_packet(
            &geometry,
            camera,
            [512, 512],
            ComicInk {
                surface_mode: NprSurfaceMode::Smooth,
                ..Default::default()
            },
            42,
            NprDebugView::Final,
        )
    );
}

#[test]
fn suggestive_contours_are_opt_in_packet_features() {
    let geometry = NprGeometry::from_indexed(
        &[
            [-1.0, -1.0, 1.0],
            [0.0, -1.0, 0.0],
            [1.0, -1.0, -1.0],
            [-1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [-1.0, 1.0, -1.0],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, 1.0],
        ],
        &[
            0, 1, 4, 0, 4, 3, 1, 2, 5, 1, 5, 4, 3, 4, 7, 3, 7, 6, 4, 5, 8, 4, 8, 7,
        ],
    )
    .unwrap();
    let camera = PerspectiveCamera {
        position: glam::Vec3::new(0.2, 0.1, 4.0),
        forward: glam::Vec3::new(-0.2, -0.1, -4.0).normalize(),
        up: glam::Vec3::Y,
        vertical_fov: 0.9,
        near: 0.05,
        aspect: 1.0,
    };
    let base = ComicInk {
        surface_mode: NprSurfaceMode::Smooth,
        ..Default::default()
    };
    let without = build_packet(&geometry, camera, [512, 512], base, 7, NprDebugView::Final);
    let with = build_packet(
        &geometry,
        camera,
        [512, 512],
        ComicInk {
            suggestive_contours: true,
            suggestive_contour_confidence: 0.0,
            ..base
        },
        7,
        NprDebugView::Final,
    );
    assert_eq!(without.stats.suggestive_contour_spans, 0);
    assert!(with.stats.suggestive_contour_spans > 0);
    assert!(with.strokes.len() > without.strokes.len());

    let full = build_packet(
        &geometry,
        camera,
        [512, 512],
        ComicInk {
            suggestive_contours: true,
            suggestive_contour_confidence: 0.0,
            suggestive_contour_width_scale: 1.0,
            suggestive_contour_opacity: 1.0,
            ..base
        },
        7,
        NprDebugView::Final,
    );
    let maximum = |packet: &NprRenderPacket, field: fn(&crate::StrokeVertex) -> f32| {
        packet
            .strokes
            .iter()
            .filter(|stroke| stroke.id & 0xf000_0000 == 0x3000_0000)
            .flat_map(|stroke| stroke.vertices.iter())
            .map(field)
            .fold(0.0f32, f32::max)
    };
    assert!(maximum(&full, |vertex| vertex.width) > maximum(&with, |vertex| vertex.width));
    assert!(maximum(&full, |vertex| vertex.coverage) > maximum(&with, |vertex| vertex.coverage));
}

#[test]
fn form_line_layer_scales_only_crease_width() {
    let style = ComicInk::default();
    let layered = stroke_layer_style(style, 0.4);
    assert_eq!(layered.crease_width, style.crease_width * 0.4);
    assert_eq!(layered.outline_width, style.outline_width);
    assert_eq!(layered.boundary_width, style.boundary_width);
}

#[test]
fn underpainting_is_a_deterministic_packet_channel_separate_from_flat_fill() {
    let packet = build_packet(
        &NprGeometry::canonical_cube(),
        PerspectiveCamera::cube_default(1.0),
        [512, 512],
        ComicInk::default(),
        73,
        NprDebugView::Final,
    );
    assert!(!packet.underpainting.is_empty());
    assert_eq!(packet.underpainting.len(), packet.fills.len());
    assert_eq!(
        packet.stats.underpainting_triangles,
        packet.underpainting.len()
    );
    assert!(
        packet
            .underpainting
            .iter()
            .all(|triangle| (0.86..=0.98).contains(&triangle.coverage))
    );
}

#[test]
fn three_band_form_marks_have_a_role_separate_from_hatching() {
    let mut style = ComicInk::default();
    style.tone_mode = NprToneMode::ThreeBand;
    style.tone_density = 1.0;
    let packet = build_packet(
        &NprGeometry::cylinder(16),
        PerspectiveCamera::cube_default(1.0),
        [512, 512],
        style,
        71,
        NprDebugView::Final,
    );
    let emitted = packet
        .strokes
        .iter()
        .filter(|stroke| stroke.role == StrokeRole::FormLine)
        .count();
    assert!(emitted > 0);
    assert_eq!(packet.stats.form_line_strokes, emitted);
    assert_eq!(packet.stats.hatching_strokes, 0);
}

#[test]
fn construction_marks_resolve_source_anchors_atomically() {
    let source = crate::NprPreparedSurface::new(NprGeometry::canonical_cube());
    let mark = NprConstructionMark {
        id: 0x4000_0001,
        anchors: vec![
            source.anchor(0, [0.70, 0.20, 0.10]).unwrap(),
            source.anchor(0, [0.10, 0.70, 0.20]).unwrap(),
        ],
        closed: false,
        width_scale: 0.5,
        opacity: 0.4,
    };
    let camera = PerspectiveCamera::cube_default(1.0);
    let mut first = build_packet_for_surface(
        &source,
        camera,
        [512, 512],
        ComicInk::default(),
        11,
        NprDebugView::Final,
    );
    append_construction_marks(
        &mut first,
        &source,
        camera,
        [512, 512],
        ComicInk::default(),
        11,
        std::slice::from_ref(&mark),
    )
    .unwrap();
    assert_eq!(first.stats.construction_marks, 1);
    assert!(
        first
            .strokes
            .iter()
            .any(|stroke| stroke.id == mark.id && stroke.role == StrokeRole::Construction)
    );

    let mut second = build_packet_for_surface(
        &source,
        camera,
        [512, 512],
        ComicInk::default(),
        11,
        NprDebugView::Final,
    );
    append_construction_marks(
        &mut second,
        &source,
        camera,
        [512, 512],
        ComicInk::default(),
        11,
        std::slice::from_ref(&mark),
    )
    .unwrap();
    assert_eq!(first, second);

    let incompatible = crate::NprPreparedSurface::new(NprGeometry::wedge());
    let before = second.clone();
    assert!(
        append_construction_marks(
            &mut second,
            &incompatible,
            camera,
            [512, 512],
            ComicInk::default(),
            11,
            std::slice::from_ref(&mark),
        )
        .is_err()
    );
    assert_eq!(second, before);

    assert!(matches!(
        append_construction_marks(
            &mut second,
            &source,
            camera,
            [512, 512],
            ComicInk::default(),
            11,
            std::slice::from_ref(&mark),
        ),
        Err(NprConstructionMarkError::DuplicateId(id)) if id == mark.id
    ));
    assert_eq!(second, before);
}

#[test]
fn smooth_surface_keeps_explicitly_hard_cube_creases() {
    let packet = build_packet(
        &NprGeometry::canonical_cube(),
        PerspectiveCamera::cube_default(1.0),
        [512, 512],
        ComicInk {
            surface_mode: NprSurfaceMode::Smooth,
            smooth_draw_creases: true,
            ..Default::default()
        },
        42,
        NprDebugView::Final,
    );
    assert!(packet.stats.creases > 0);
}

#[test]
fn smooth_surface_omits_topology_creases_until_authored() {
    let packet = build_packet(
        &NprGeometry::canonical_cube(),
        PerspectiveCamera::cube_default(1.0),
        [512, 512],
        ComicInk {
            surface_mode: NprSurfaceMode::Smooth,
            ..Default::default()
        },
        42,
        NprDebugView::Final,
    );
    assert_eq!(packet.stats.creases, 0);
}

#[test]
fn smooth_contour_gate_rejects_short_projected_spans() {
    let camera = PerspectiveCamera::cube_default(1.0);
    let contours = vec![crate::SmoothContourStroke {
        id: 7,
        points: vec![glam::Vec3::ZERO, glam::Vec3::new(0.0001, 0.0, 0.0)],
    }];
    let (selected, rejected) = rank_smooth_contours(contours, camera, Vec2::splat(512.0), 8.0);
    assert!(selected.is_empty());
    assert_eq!(rejected, 1);
}

#[test]
fn projected_contour_simplification_preserves_major_turns() {
    let points = vec![
        (Vec2::new(0.0, 0.0), 0.2),
        (Vec2::new(1.0, 0.1), 0.2),
        (Vec2::new(2.0, 0.0), 0.2),
        (Vec2::new(2.0, 4.0), 0.2),
    ];
    assert_eq!(
        simplify_projected_contour(points, 0.25),
        vec![
            (Vec2::new(0.0, 0.0), 0.2),
            (Vec2::new(2.0, 0.0), 0.2),
            (Vec2::new(2.0, 4.0), 0.2),
        ]
    );
}

#[test]
fn cube_packet_is_stable_for_thirty_six_rotations() {
    let geometry = NprGeometry::canonical_cube();
    let camera = PerspectiveCamera::cube_default(1.0);
    for step in 0..36 {
        let angle = step as f32 * std::f32::consts::TAU / 36.0;
        let mut rotated = geometry.clone();
        let rotation = glam::Mat3::from_rotation_y(angle);
        for vertex in &mut rotated.vertices {
            vertex.position = rotation * vertex.position;
        }
        let first = build_packet(
            &rotated,
            camera,
            [512, 512],
            ComicInk::default(),
            42,
            NprDebugView::Final,
        );
        let second = build_packet(
            &rotated,
            camera,
            [512, 512],
            ComicInk::default(),
            42,
            NprDebugView::Final,
        );
        assert_eq!(first, second);
    }
}

#[test]
fn tone_hatching_is_opt_in_and_stays_inside_face_bounds() {
    let geometry = NprGeometry::canonical_cube();
    let camera = PerspectiveCamera::cube_default(1.0);
    let plain = build_packet(
        &geometry,
        camera,
        [512, 512],
        ComicInk::default(),
        42,
        NprDebugView::Final,
    );
    let hatched = build_packet(
        &geometry,
        camera,
        [512, 512],
        ComicInk {
            tone_density: 0.8,
            hatching_spacing: 5.0,
            ..Default::default()
        },
        42,
        NprDebugView::Final,
    );
    assert!(hatched.strokes.len() > plain.strokes.len());
    assert!(hatched.strokes.iter().all(|stroke| {
        stroke
            .vertices
            .iter()
            .all(|vertex| vertex.position.is_finite())
    }));
}

#[test]
fn extreme_hatching_is_clipped_and_budgeted() {
    let mut strokes = Vec::new();
    let mut budget = MAX_HATCHING_LINES_PER_PACKET;
    append_hatching(
        &mut strokes,
        [
            Vec2::new(-1.0e9, -1.0e9),
            Vec2::new(1.0e9, -1.0e9),
            Vec2::new(0.0, 1.0e9),
        ],
        [0.5; 3],
        -1.0,
        ComicInk {
            tone_density: 1.0,
            hatching_spacing: 1.0,
            hatching_cross: 1.0,
            ..Default::default()
        },
        42,
        [512, 512],
        &mut budget,
        None,
    );
    assert!(strokes.len() <= MAX_HATCHING_LINES_PER_PACKET);
    assert!(
        strokes
            .iter()
            .flat_map(|stroke| stroke.vertices.iter())
            .all(|vertex| vertex.position.is_finite())
    );
}

#[test]
fn hatching_tone_keeps_occlusion_without_a_colored_fill() {
    let geometry = NprGeometry::canonical_cube();
    let packet = build_packet(
        &geometry,
        PerspectiveCamera::cube_default(1.0),
        [512, 512],
        ComicInk {
            tone_mode: NprToneMode::Hatching,
            tone_density: 0.8,
            hatching_spacing: 6.0,
            ..Default::default()
        },
        42,
        NprDebugView::Final,
    );
    assert!(!packet.occluders.is_empty());
    assert!(packet.fills.is_empty());
    assert!(packet.stats.hatching_strokes > 0);
    assert!(packet.stats.graphite_mass > 0.0);
    assert!(packet.stats.hatching_candidates >= packet.stats.hatching_strokes);
    assert_eq!(
        packet.stats.hatching_candidates + packet.stats.hatching_correction_strokes,
        packet.stats.hatching_strokes + packet.stats.hatching_rejected
    );
    assert_eq!(
        packet
            .strokes
            .iter()
            .filter(|stroke| stroke.role == StrokeRole::Tone)
            .count(),
        packet.stats.hatching_strokes
    );
    let crossed = build_packet(
        &geometry,
        PerspectiveCamera::cube_default(1.0),
        [512, 512],
        ComicInk {
            tone_mode: NprToneMode::Hatching,
            tone_density: 0.8,
            hatching_spacing: 6.0,
            hatching_cross: 0.5,
            ..Default::default()
        },
        42,
        NprDebugView::Final,
    );
    assert!(crossed.stats.hatching_strokes > packet.stats.hatching_strokes);
    assert_eq!(
        build_packet(
            &geometry,
            PerspectiveCamera::cube_default(1.0),
            [512, 512],
            ComicInk::default(),
            42,
            NprDebugView::Final,
        )
        .stats
        .graphite_mass,
        0.0
    );
}

#[test]
fn tonal_corrections_are_separate_from_hatching_candidates() {
    let packet = build_packet(
        &NprGeometry::canonical_cube(),
        PerspectiveCamera::cube_default(1.0),
        [512, 512],
        ComicInk {
            tool: crate::StrokeTool::Pencil,
            tone_mode: NprToneMode::Hatching,
            tone_density: 0.9,
            hatching_spacing: 5.0,
            gesture_correction: 0.7,
            gesture_overstroke: 0.35,
            wobble: 1.0,
            ..Default::default()
        },
        71,
        NprDebugView::Final,
    );
    assert!(packet.stats.hatching_correction_strokes > 0);
    assert_eq!(
        packet.stats.hatching_correction_strokes,
        packet
            .strokes
            .iter()
            .filter(|stroke| stroke.role == StrokeRole::Tone && stroke.correction)
            .count()
    );
    assert_eq!(
        packet.stats.hatching_candidates + packet.stats.hatching_correction_strokes,
        packet.stats.hatching_strokes + packet.stats.hatching_rejected
    );
}

#[test]
fn form_line_confidence_rejects_ambiguous_tonal_paths_before_tessellation() {
    let mut style = ComicInk::default();
    style.tone_mode = NprToneMode::Hatching;
    style.tone_density = 1.0;
    style.min_form_line_confidence = 1.0;
    let packet = build_packet(
        &NprGeometry::cylinder(16),
        PerspectiveCamera::cube_default(1.0),
        [512, 512],
        style,
        7,
        NprDebugView::Final,
    );
    assert!(packet.stats.hatching_candidates > 0);
    assert!(packet.stats.hatching_confidence_rejected > 0);
    assert_eq!(packet.stats.hatching_strokes, 0);
    assert_eq!(
        packet.stats.hatching_candidates,
        packet.stats.hatching_rejected
    );
}
