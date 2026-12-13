use crate::{
    GraphiteTonePlan, NprConstructionMark, NprConstructionMarkError, NprDebugView, NprSurfaceMode,
    RankedCandidate, StrokeRole, SurfaceDirectionField,
    camera::PerspectiveCamera,
    feature::FeatureClass,
    geometry::NprGeometry,
    plan_graphite_tone, select_ranked,
    style::{ComicInk, NprToneMode},
    tessellation::{TessellatedStroke, tessellate_polyline, tessellate_polyline_variants},
    topology::{build_topology, face_normal},
    trace_parallel_surface_lines, trace_surface_streamline,
};
use glam::{Vec2, Vec4};
use std::collections::BTreeMap;

mod contour_rank;
mod hatching;
#[cfg(test)]
mod tests;

use contour_rank::*;
use hatching::*;

/// CPU-side ceiling kept below the backend's global per-view upload ceiling.
/// Feature strokes are considered first, then tonal strokes in deterministic
/// planner order. This makes quality degradation explicit and repeatable.
const MAX_STROKE_DATA_BYTES_PER_PACKET: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct NprFillTriangle {
    pub positions: [Vec2; 3],
    pub surface: [Option<crate::NprCoverageSample>; 3],
    pub color: Vec4,
    pub depths: [f32; 3],
    /// Assigned only after a source surface has been expanded into an authored
    /// compositing-layer contribution.
    pub layer_id: Option<String>,
}
/// Paint geometry is deliberately distinct from flat fill geometry. Coverage
/// is a deterministic pigment deposit, not a post-process opacity heuristic.
#[derive(Debug, Clone, PartialEq)]
pub struct NprPaintTriangle {
    pub positions: [Vec2; 3],
    pub surface: [Option<crate::NprCoverageSample>; 3],
    pub color: Vec4,
    pub depths: [f32; 3],
    pub coverage: f32,
    /// Assigned only after a source surface has been expanded into an authored
    /// compositing-layer contribution.
    pub layer_id: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NprRenderStats {
    pub geometry: usize,
    /// Vertices of the authored/source surface before an optional smooth proxy.
    pub surface_source_vertices: usize,
    /// Vertices used by the drawing packet after the selected surface policy.
    /// A lower count than `surface_source_vertices` proves that seam welding
    /// changed the topology consulted by feature extraction.
    pub surface_proxy_vertices: usize,
    /// Triangles of the authored/source surface before an optional smooth proxy.
    pub surface_source_triangles: usize,
    /// Triangles used by the drawing packet after the selected surface policy.
    pub surface_proxy_triangles: usize,
    pub topology_edges: usize,
    pub feature_segments: usize,
    /// Feature segments considered after surface policy but before chain ranking.
    pub feature_candidates: usize,
    /// Candidate segments omitted because their whole crease chain was too short.
    pub feature_rejected: usize,
    /// Smooth contour spans rejected because their projected length was below
    /// the authored screen-space threshold.
    pub smooth_contour_rejected: usize,
    /// Suggestive contour spans rejected by the same screen-space gate.
    pub suggestive_contour_rejected: usize,
    /// View-dependent contour spans generated from a smooth normal field,
    /// rather than from topology edges.
    pub smooth_contour_spans: usize,
    /// Optional interior form spans extracted from radial-curvature zero
    /// crossings, after confidence gating.
    pub suggestive_contour_spans: usize,
    pub silhouettes: usize,
    pub creases: usize,
    pub strokes: usize,
    /// Paint-medium triangles submitted to the Underpainting layer.
    pub underpainting_triangles: usize,
    pub stroke_vertices: usize,
    pub stroke_indices: usize,
    /// Number of tone strokes emitted after the per-packet hatch limit.
    pub hatching_strokes: usize,
    /// Sparse form contours emitted by the three-band planner. These are
    /// independent from hatch density and route to `FormLines`.
    pub form_line_strokes: usize,
    /// Restrained second tonal passes. They refine accepted paths rather than
    /// creating further planned hatching candidates.
    pub hatching_correction_strokes: usize,
    /// Sum of requested graphite material over eligible faces. This is a
    /// planning metric, not a physical pigment measurement.
    pub graphite_mass: f32,
    /// Paths considered by the hatching planner before its shared budget.
    pub hatching_candidates: usize,
    /// Candidates intentionally removed by the declared quality budget.
    pub hatching_rejected: usize,
    /// Tonal candidates rejected before tessellation because their local form
    /// direction was ambiguous or changed too abruptly across the path.
    pub hatching_confidence_rejected: usize,
    /// Anchored construction marks accepted after packet construction.
    pub construction_marks: usize,
    /// Construction marks omitted because they were clipped, underspecified or
    /// did not fit the remaining declared CPU packet budget.
    pub construction_rejected: usize,
    /// Stateful tonal detail tier chosen by the scene/domain owner.
    pub hatching_lod_tier: u8,
    /// The packet reached its declared hatch-line budget. This is a quality
    /// signal, not an error and must remain visible to diagnostics.
    pub hatching_budget_exhausted: bool,
    /// Strokes omitted by the packet payload budget before any WGPU upload.
    pub stroke_budget_rejected: usize,
    /// The packet reached its declared CPU stroke payload budget.
    pub stroke_budget_exhausted: bool,
    /// Strokes that retained an identity from the previous extracted frame.
    pub temporal_retained_strokes: usize,
    /// Newly appearing identities currently being eased into the drawing.
    pub temporal_entering_strokes: usize,
    /// Domain-selected seeded gesture variant for this packet. It changes only
    /// through an explicit motion policy, never as a side effect of FPS.
    pub gesture_variant_epoch: u32,
    /// CPU packet payload before backend vertex expansion or upload.
    pub stroke_data_bytes: usize,
    pub viewport: [u32; 2],
}
#[derive(Debug, Clone, PartialEq)]
pub struct NprRenderPacket {
    /// Geometry that participates in depth regardless of whether a profile
    /// chooses to paint a visible fill. This preserves hidden-line removal for
    /// pencil-on-paper profiles.
    pub occluders: Vec<NprFillTriangle>,
    /// Independent paint-medium contribution for the Underpainting layer.
    pub underpainting: Vec<NprPaintTriangle>,
    pub fills: Vec<NprFillTriangle>,
    pub strokes: Vec<TessellatedStroke>,
    pub background: Vec4,
    pub debug_view: NprDebugView,
    pub ink: Vec4,
    pub stats: NprRenderStats,
}

impl NprRenderPacket {
    /// Explicit selection annotation, independent of ink styling and feature extraction.
    /// Two windings let culling backends draw one face without a special pipeline.
    pub fn mark_selection(
        &mut self,
        geometry: &NprGeometry,
        camera: PerspectiveCamera,
        color: Vec4,
    ) {
        let viewport = Vec2::new(self.stats.viewport[0] as f32, self.stats.viewport[1] as f32);
        let mut min = Vec2::splat(f32::INFINITY);
        let mut max = Vec2::splat(f32::NEG_INFINITY);
        for point in geometry
            .vertices
            .iter()
            .filter_map(|v| camera.project(v.position, viewport))
        {
            min = min.min(point.screen);
            max = max.max(point.screen);
        }
        let center = Vec2::new((min.x + max.x) * 0.5, min.y - 10.0);
        if !center.is_finite()
            || center.x < 7.0
            || center.x > viewport.x - 7.0
            || center.y < 7.0
            || center.y > viewport.y - 7.0
        {
            return;
        }
        let positions = [
            center + Vec2::new(-6.0, -4.0),
            center + Vec2::new(6.0, -4.0),
            center + Vec2::new(0.0, 4.0),
        ];
        for positions in [positions, [positions[2], positions[1], positions[0]]] {
            self.fills.push(NprFillTriangle {
                surface: [None; 3],
                positions,
                color,
                depths: [0.0; 3],
                layer_id: None,
            });
        }
    }
    pub fn stroke_color(&self, stroke: &TessellatedStroke) -> [f32; 4] {
        match self.debug_view {
            NprDebugView::Final => self.ink.to_array(),
            NprDebugView::FeatureClasses => match stroke.role {
                StrokeRole::Tone => [0.82, 0.48, 0.10, 1.0],
                StrokeRole::FormLine => [0.18, 0.72, 0.72, 1.0],
                StrokeRole::Construction => [0.62, 0.20, 0.78, 1.0],
                StrokeRole::Feature => match stroke.class {
                    FeatureClass::Boundary => [0.9, 0.15, 0.1, 1.0],
                    FeatureClass::Silhouette => [0.1, 0.75, 0.2, 1.0],
                    FeatureClass::Crease => [0.15, 0.3, 0.95, 1.0],
                },
            },
            NprDebugView::StrokeIds => {
                let hue = (stroke.id.wrapping_mul(97) % 255) as f32 / 255.0;
                [hue, 1.0 - hue, 0.8, 1.0]
            }
        }
    }
}

pub fn build_packet(
    geometry: &NprGeometry,
    camera: PerspectiveCamera,
    viewport: [u32; 2],
    style: ComicInk,
    seed: u64,
    debug_view: NprDebugView,
) -> NprRenderPacket {
    let topology = build_topology(geometry);
    build_packet_with_topology(
        geometry, &topology, camera, viewport, style, seed, debug_view,
    )
}

pub fn build_packet_with_topology(
    geometry: &NprGeometry,
    topology: &[crate::TopologyEdge],
    camera: PerspectiveCamera,
    viewport: [u32; 2],
    style: ComicInk,
    seed: u64,
    debug_view: NprDebugView,
) -> NprRenderPacket {
    build_packet_with_identity(
        geometry, topology, camera, viewport, style, seed, debug_view, None,
    )
}

#[allow(clippy::too_many_arguments)]
fn build_packet_with_identity(
    geometry: &NprGeometry,
    topology: &[crate::TopologyEdge],
    camera: PerspectiveCamera,
    viewport: [u32; 2],
    style: ComicInk,
    seed: u64,
    debug_view: NprDebugView,
    surface: Option<&crate::NprPreparedSurface>,
) -> NprRenderPacket {
    let vp = Vec2::new(viewport[0] as f32, viewport[1] as f32);
    let edge_features = crate::feature::classify_perspective_features(
        geometry,
        topology,
        camera.position,
        style.crease_angle,
    );
    let contour_field = (style.surface_mode == NprSurfaceMode::Smooth).then(|| {
        surface
            .map(|surface| surface.contour_field(style.smooth_crease_angle))
            .unwrap_or_else(|| {
                std::sync::Arc::new(crate::contour::ContourField::build(
                    geometry,
                    style.smooth_crease_angle,
                ))
            })
    });
    let smooth_contours = contour_field
        .as_ref()
        .map(|field| crate::contour::smooth_contours_with_field(geometry, camera.position, field))
        .unwrap_or_default();
    let suggestive_contours =
        if style.surface_mode == NprSurfaceMode::Smooth && style.suggestive_contours {
            {
                crate::contour::suggestive_contours_with_field(
                    geometry,
                    camera.position,
                    style.suggestive_contour_confidence,
                    contour_field.as_ref().expect("smooth contour field"),
                )
            }
        } else {
            Default::default()
        };
    let (smooth_contours, smooth_contour_rejected) = rank_smooth_contours(
        smooth_contours,
        camera,
        vp,
        style.min_smooth_contour_length_pixels,
    );
    let (suggestive_contours, suggestive_contour_rejected) = rank_smooth_contours(
        suggestive_contours,
        camera,
        vp,
        style.min_smooth_contour_length_pixels,
    );
    // A smooth contour replaces the polygon-edge approximation. Open
    // boundaries retain their explicit meaning; topology creases must be
    // explicitly enabled because imports cannot distinguish a semantic hard
    // edge from a triangulation artifact.
    let features = if style.surface_mode == NprSurfaceMode::Smooth {
        edge_features
            .iter()
            .copied()
            .filter(|feature| match feature.class {
                FeatureClass::Silhouette => false,
                FeatureClass::Boundary => true,
                // `crease_angle` is the expressive threshold used by a
                // polygonal drawing. A smooth surface must not reinterpret
                // every coarse sampling edge as a form break; retain only a
                // dihedral which the smooth-normal policy itself treats as
                // discontinuous.
                FeatureClass::Crease => {
                    if !style.smooth_draw_creases {
                        return false;
                    }
                    let [first, second] = feature.edge.faces;
                    second != u32::MAX
                        && face_normal(geometry, first).dot(face_normal(geometry, second))
                            < style.smooth_crease_angle.cos()
                }
            })
            .collect::<Vec<_>>()
    } else {
        edge_features
    };
    let mut occluders = Vec::new();
    let mut fills = Vec::new();
    let mut underpainting = Vec::new();
    let mut hatch_segments = Vec::new();
    let mut surface_hatch_tones = vec![GraphiteTonePlan::PAPER; geometry.triangles.len()];
    let mut hatching_budget = MAX_HATCHING_LINES_PER_PACKET;
    let light_direction = style.light_direction.normalize_or_zero();
    let uncached_field;
    let direction_field = if let Some(surface) = surface {
        surface.direction_field()
    } else {
        uncached_field = SurfaceDirectionField::build(geometry, topology, 0.85);
        &uncached_field
    };
    let uncached_coverage;
    let coverage_index = if let Some(surface) = surface {
        surface.coverage_index()
    } else {
        uncached_coverage = crate::coverage::CoverageIndex::build(geometry);
        &uncached_coverage
    };
    for (face_index, tri) in geometry.triangles.iter().enumerate() {
        for clipped in camera.clip_triangle(tri.map(|i| geometry.vertices[i as usize].position)) {
            if let (Some(a), Some(b), Some(c)) = (
                camera.project(clipped[0], vp),
                camera.project(clipped[1], vp),
                camera.project(clipped[2], vp),
            ) {
                let shade = face_normal(geometry, face_index as u32).dot(light_direction);
                let color = if shade < -0.1 {
                    style.shadow
                } else if shade < 0.45 {
                    style.mid
                } else {
                    style.light
                };
                let positions = [a.screen, b.screen, c.screen];
                let depths = [a.depth, b.depth, c.depth].map(|d| camera.normalized_depth(d));
                let surface_samples = clipped.map(|point| {
                    Some(coverage_index.sample_face(
                        geometry,
                        contour_field.as_deref(),
                        face_index,
                        point,
                        light_direction,
                    ))
                });
                let occluder = NprFillTriangle {
                    positions,
                    surface: surface_samples,
                    depths,
                    // The depth pass does not read colour. Retaining it makes
                    // the primitive self-contained for neutral consumers.
                    color,
                    layer_id: None,
                };
                occluders.push(occluder.clone());
                if style.tone_mode == NprToneMode::ThreeBand {
                    let coverage = underpainting_coverage(seed, face_index as u32);
                    underpainting.push(NprPaintTriangle {
                        positions,
                        surface: surface_samples,
                        depths,
                        color,
                        coverage,
                        layer_id: None,
                    });
                    fills.push(occluder);
                }
                if style.tone_mode == NprToneMode::Hatching {
                    // Low-confidence local tangents (e.g. a cylinder cap for
                    // a longitudinal field) keep a light trace rather than a
                    // forced, arbitrary tonal direction.
                    let confidence = 0.25 + 0.75 * direction_field.face_confidence(face_index);
                    let mut tone = plan_graphite_tone(shade, style);
                    tone.mass *= confidence;
                    tone.primary_density *= confidence;
                    tone.cross_density *= confidence;
                    tone.primary_coverage *= confidence;
                    tone.cross_coverage *= confidence;
                    if tone.mass > surface_hatch_tones[face_index].mass {
                        surface_hatch_tones[face_index] = tone;
                    }
                } else {
                    collect_hatching_segments(
                        &mut hatch_segments,
                        positions,
                        depths,
                        shade,
                        style,
                        viewport,
                        &mut hatching_budget,
                        face_index as u32,
                        None,
                    );
                }
            }
        }
    }
    let feature_candidates = features.len();
    let (feature_chains, feature_rejected) = rank_feature_chains(
        crate::stroke::chain_features(&features),
        geometry,
        camera,
        vp,
        style.min_crease_length_pixels,
    );
    let mut strokes = Vec::new();
    for chain in feature_chains {
        let mut points = Vec::new();
        let flush = |points: &mut Vec<(Vec2, f32)>, strokes: &mut Vec<TessellatedStroke>| {
            if points.len() > 1 {
                let closed = points.first() == points.last();
                strokes.extend(tessellate_polyline_variants(
                    chain.id,
                    chain.class,
                    points,
                    closed,
                    style,
                    seed,
                ));
            }
            points.clear();
        };
        for edge in chain.vertices.windows(2) {
            if let Some((a, b)) = camera.project_segment(
                geometry.vertices[edge[0] as usize].position,
                geometry.vertices[edge[1] as usize].position,
                vp,
            ) {
                let a = (a.screen, camera.normalized_depth(a.depth));
                let b = (b.screen, camera.normalized_depth(b.depth));
                if points.last().is_some_and(|last| *last != a) {
                    flush(&mut points, &mut strokes);
                }
                if points.is_empty() {
                    points.push(a);
                }
                points.push(b);
            } else {
                flush(&mut points, &mut strokes);
            }
        }
        flush(&mut points, &mut strokes);
    }
    for contour in &smooth_contours {
        let points = contour
            .points
            .iter()
            .map(|point| {
                camera
                    .project(*point, vp)
                    .map(|projected| (projected.screen, camera.normalized_depth(projected.depth)))
            })
            .collect::<Option<Vec<_>>>();
        if let Some(points) = points.filter(|points| points.len() >= 2) {
            let points =
                simplify_projected_contour(points, style.smooth_contour_simplification_pixels);
            strokes.extend(tessellate_polyline_variants(
                contour.id,
                FeatureClass::Silhouette,
                &points,
                is_closed_projected_contour(&points),
                style,
                seed,
            ));
        }
    }
    for contour in &suggestive_contours {
        let points = contour
            .points
            .iter()
            .map(|point| {
                camera
                    .project(*point, vp)
                    .map(|projected| (projected.screen, camera.normalized_depth(projected.depth)))
            })
            .collect::<Option<Vec<_>>>();
        if let Some(points) = points.filter(|points| points.len() >= 2) {
            let points =
                simplify_projected_contour(points, style.smooth_contour_simplification_pixels);
            let suggestive_style = stroke_layer_style(style, style.suggestive_contour_width_scale);
            let mut contour_strokes = tessellate_polyline_variants(
                contour.id,
                FeatureClass::Crease,
                &points,
                is_closed_projected_contour(&points),
                suggestive_style,
                seed,
            );
            apply_stroke_opacity(&mut contour_strokes, style.suggestive_contour_opacity);
            strokes.extend(contour_strokes);
        }
    }
    let graphite_mass = if style.tone_mode == NprToneMode::Hatching {
        surface_hatch_tones.iter().map(|tone| tone.mass).sum()
    } else {
        0.0
    };
    let hatching = if style.tone_mode == NprToneMode::Hatching {
        emit_surface_hatching(
            geometry,
            topology,
            surface,
            direction_field,
            camera,
            viewport,
            style,
            seed,
            &surface_hatch_tones,
            &mut hatching_budget,
        )
    } else {
        let mut strokes = emit_hatching_segments(
            hatch_segments,
            stroke_layer_style(style, style.form_line_width_scale),
            seed,
            StrokeRole::FormLine,
        );
        apply_stroke_opacity(&mut strokes, style.form_line_opacity);
        HatchingOutput {
            candidates: strokes.len(),
            strokes,
            rejected: 0,
            confidence_rejected: 0,
            corrections: 0,
        }
    };
    let hatching_budget_exhausted = hatching_budget == 0;
    let mut candidates = strokes;
    candidates.extend(hatching.strokes);
    let (
        mut strokes,
        retained_stroke_data_bytes,
        stroke_budget_rejected,
        stroke_budget_rejected_tone,
    ) = retain_strokes_under_budget(candidates, MAX_STROKE_DATA_BYTES_PER_PACKET);
    for stroke in &mut strokes {
        for vertex in &mut stroke.vertices {
            vertex.surface = coverage_index.sample_screen(
                geometry,
                contour_field.as_deref(),
                camera,
                vp,
                vertex.position,
                vertex.depth,
                light_direction,
            );
        }
    }
    let silhouettes = if style.surface_mode == NprSurfaceMode::Smooth {
        smooth_contours.len()
    } else {
        features
            .iter()
            .filter(|f| f.class == FeatureClass::Silhouette)
            .count()
    };
    let creases = features
        .iter()
        .filter(|f| f.class == FeatureClass::Crease)
        .count();
    let stats = NprRenderStats {
        geometry: 1,
        surface_source_vertices: geometry.vertices.len(),
        surface_proxy_vertices: geometry.vertices.len(),
        surface_source_triangles: geometry.triangles.len(),
        surface_proxy_triangles: geometry.triangles.len(),
        topology_edges: topology.len(),
        feature_segments: features.len(),
        feature_candidates,
        feature_rejected,
        smooth_contour_rejected,
        suggestive_contour_rejected,
        smooth_contour_spans: smooth_contours.len(),
        suggestive_contour_spans: suggestive_contours.len(),
        silhouettes,
        creases,
        strokes: strokes.len(),
        underpainting_triangles: underpainting.len(),
        stroke_vertices: strokes.iter().map(|s| s.vertices.len()).sum(),
        stroke_indices: strokes.iter().map(|s| s.indices.len()).sum(),
        hatching_strokes: strokes
            .iter()
            .filter(|stroke| stroke.role == StrokeRole::Tone)
            .count(),
        form_line_strokes: strokes
            .iter()
            .filter(|stroke| stroke.role == StrokeRole::FormLine)
            .count(),
        hatching_correction_strokes: hatching.corrections,
        graphite_mass,
        hatching_candidates: hatching.candidates,
        hatching_rejected: hatching.rejected + stroke_budget_rejected_tone,
        hatching_confidence_rejected: hatching.confidence_rejected,
        construction_marks: 0,
        construction_rejected: 0,
        hatching_lod_tier: 0,
        hatching_budget_exhausted,
        stroke_budget_rejected,
        stroke_budget_exhausted: stroke_budget_rejected > 0,
        temporal_retained_strokes: 0,
        temporal_entering_strokes: 0,
        gesture_variant_epoch: 0,
        stroke_data_bytes: retained_stroke_data_bytes,
        viewport,
    };
    NprRenderPacket {
        occluders,
        underpainting,
        fills,
        strokes,
        background: style.paper,
        debug_view,
        ink: style.ink,
        stats,
    }
}

/// Builds a packet from a surface whose revision-dependent topology was already
/// prepared. This is the preferred entry point for runtime asset caches.
pub fn build_packet_for_surface(
    surface: &crate::NprPreparedSurface,
    camera: PerspectiveCamera,
    viewport: [u32; 2],
    style: ComicInk,
    seed: u64,
    debug_view: NprDebugView,
) -> NprRenderPacket {
    build_packet_with_identity(
        surface.geometry(),
        surface.topology(),
        camera,
        viewport,
        style,
        seed,
        debug_view,
        Some(surface),
    )
}

/// Appends author-owned construction marks after resolving every anchor against
/// the immutable source surface. The operation is atomic with respect to anchor
/// validity: a mismatched asset revision returns an error without mutating the
/// packet. Marks that cannot be projected or fit the remaining CPU payload
/// budget are reported in packet diagnostics instead of risking an upload.
pub fn append_construction_marks(
    packet: &mut NprRenderPacket,
    source_surface: &crate::NprPreparedSurface,
    camera: PerspectiveCamera,
    viewport: [u32; 2],
    style: ComicInk,
    seed: u64,
    marks: &[NprConstructionMark],
) -> Result<(), NprConstructionMarkError> {
    let viewport = Vec2::new(viewport[0] as f32, viewport[1] as f32);
    let mut occupied_ids = packet
        .strokes
        .iter()
        .map(|stroke| stroke.id)
        .collect::<std::collections::BTreeSet<_>>();
    for mark in marks {
        if !occupied_ids.insert(mark.id) {
            return Err(NprConstructionMarkError::DuplicateId(mark.id));
        }
    }
    let mut candidates = Vec::new();
    let mut rejected = 0usize;
    for mark in marks {
        if mark.anchors.len() < 2 {
            rejected += 1;
            continue;
        }
        let points = mark
            .anchors
            .iter()
            .map(|anchor| {
                source_surface.sample(*anchor).map(|sample| {
                    camera.project(sample.position, viewport).map(|projected| {
                        (projected.screen, camera.normalized_depth(projected.depth))
                    })
                })
            })
            .collect::<Result<Option<Vec<_>>, _>>()?;
        let Some(points) = points else {
            rejected += 1;
            continue;
        };
        let style = stroke_layer_style(style, mark.width_scale);
        let mut stroke = tessellate_polyline(
            mark.id,
            FeatureClass::Crease,
            &points,
            mark.closed,
            style,
            seed ^ u64::from(mark.id),
        );
        if stroke.vertices.is_empty() {
            rejected += 1;
            continue;
        }
        stroke.role = StrokeRole::Construction;
        let normals = (style.surface_mode == NprSurfaceMode::Smooth)
            .then(|| source_surface.contour_field(style.smooth_crease_angle));
        for vertex in &mut stroke.vertices {
            vertex.surface = source_surface.coverage_index().sample_screen(
                source_surface.geometry(),
                normals.as_deref(),
                camera,
                viewport,
                vertex.position,
                vertex.depth,
                style.light_direction,
            );
        }
        apply_stroke_opacity(std::slice::from_mut(&mut stroke), mark.opacity);
        candidates.push(stroke);
    }
    let mut bytes = packet.strokes.iter().map(stroke_data_bytes).sum::<usize>();
    for stroke in candidates {
        let stroke_bytes = stroke_data_bytes(&stroke);
        if bytes.saturating_add(stroke_bytes) <= MAX_STROKE_DATA_BYTES_PER_PACKET {
            bytes += stroke_bytes;
            packet.strokes.push(stroke);
            packet.stats.construction_marks += 1;
        } else {
            rejected += 1;
        }
    }
    packet.stats.construction_rejected += rejected;
    packet.stats.strokes = packet.strokes.len();
    packet.stats.stroke_vertices = packet
        .strokes
        .iter()
        .map(|stroke| stroke.vertices.len())
        .sum();
    packet.stats.stroke_indices = packet
        .strokes
        .iter()
        .map(|stroke| stroke.indices.len())
        .sum();
    packet.stats.stroke_data_bytes = bytes;
    packet.stats.stroke_budget_exhausted |=
        rejected > 0 && bytes >= MAX_STROKE_DATA_BYTES_PER_PACKET;
    Ok(())
}
