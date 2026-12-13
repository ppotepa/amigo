use super::*;

pub(super) const MAX_HATCHING_LINES_PER_PACKET: usize = 32_000;

#[derive(Debug, Clone)]
pub(super) struct HatchSegment {
    points: [(Vec2, f32); 2],
    group: u32,
    lane: u8,
    line: i64,
    coverage: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct HatchKey {
    group: u32,
    lane: u8,
    line: i64,
}

#[derive(Debug, Default)]
pub(super) struct HatchingOutput {
    pub(super) strokes: Vec<TessellatedStroke>,
    pub(super) candidates: usize,
    pub(super) rejected: usize,
    pub(super) confidence_rejected: usize,
    pub(super) corrections: usize,
}

#[derive(Debug, Default)]
struct SurfaceHatchLaneOutput {
    candidates: Vec<SurfaceHatchCandidate>,
    confidence_rejected: usize,
}

/// A projected path that has passed surface analysis but has not yet allocated
/// tessellation vertices. The shared budget ranks these first.
#[derive(Debug)]
struct SurfaceHatchCandidate {
    id: u32,
    points: Vec<(Vec2, f32)>,
    coverage: f32,
}

/// Collect raw hatch segments before tessellation. This makes the shared edge
/// between coplanar triangles an internal path sample rather than a pair of
/// caps and a reset gesture.
#[allow(clippy::too_many_arguments)]
pub(super) fn collect_hatching_segments(
    output: &mut Vec<HatchSegment>,
    positions: [Vec2; 3],
    depths: [f32; 3],
    shade: f32,
    style: ComicInk,
    viewport: [u32; 2],
    budget: &mut usize,
    group: u32,
    face_direction: Option<Vec2>,
) {
    let density = hatching_density(shade, style);
    if density <= 0.001 || *budget == 0 || viewport.contains(&0) {
        return;
    }
    let spacing = (style.hatching_spacing / (0.35 + density * 0.95)).clamp(1.0, 40.0);
    let angle = style.hatching_angle.to_radians();
    let direction = face_direction
        .map(|direction| {
            let (sin, cos) = angle.sin_cos();
            Vec2::new(
                direction.x * cos - direction.y * sin,
                direction.x * sin + direction.y * cos,
            )
        })
        .unwrap_or_else(|| Vec2::new(angle.cos(), angle.sin()));
    let mut collect_direction = |direction: Vec2, lane: u8, coverage_scale: f32| {
        let normal = Vec2::new(-direction.y, direction.x);
        let coordinates = positions.map(|p| p.dot(normal));
        let min = coordinates.iter().copied().fold(f32::INFINITY, f32::min);
        let max = coordinates
            .iter()
            .copied()
            .fold(f32::NEG_INFINITY, f32::max);
        let viewport_corners = [
            Vec2::ZERO,
            Vec2::new(viewport[0] as f32, 0.0),
            Vec2::new(0.0, viewport[1] as f32),
            Vec2::new(viewport[0] as f32, viewport[1] as f32),
        ];
        let viewport_min = viewport_corners
            .iter()
            .map(|point| point.dot(normal))
            .fold(f32::INFINITY, f32::min);
        let viewport_max = viewport_corners
            .iter()
            .map(|point| point.dot(normal))
            .fold(f32::NEG_INFINITY, f32::max);
        let min = min.max(viewport_min);
        let max = max.min(viewport_max);
        if !min.is_finite() || !max.is_finite() || min > max {
            return;
        }
        let mut offset = (min / spacing).ceil() * spacing;
        while offset <= max && *budget > 0 {
            let intersections = triangle_line_intersections(positions, depths, normal, offset);
            if intersections.len() >= 2 {
                let mut line = intersections;
                line.sort_by(|a, b| a.0.dot(direction).total_cmp(&b.0.dot(direction)));
                if let Some(line) = clip_segment_to_viewport([line[0], line[1]], viewport) {
                    output.push(HatchSegment {
                        points: line,
                        group,
                        lane,
                        line: (offset / spacing).round() as i64,
                        coverage: coverage_scale,
                    });
                    *budget -= 1;
                }
            }
            offset += spacing;
        }
    };
    collect_direction(direction, 0, 1.0);
    if style.hatching_cross > 0.001 {
        collect_direction(
            Vec2::new(-direction.y, direction.x),
            1,
            style.hatching_cross.clamp(0.0, 1.0),
        );
    }
}

fn hatching_density(shade: f32, style: ComicInk) -> f32 {
    style.tone_density.clamp(0.0, 1.0) * ((0.5 - shade) / 1.25).clamp(0.0, 1.0)
}

/// Produces a plane family in surface space and projects completed paths only
/// after they have crossed all eligible smooth edges. It is deliberately a
/// separate representation from the screen-space ThreeBand hatch fallback.
#[allow(clippy::too_many_arguments)]
pub(super) fn emit_surface_hatching(
    geometry: &NprGeometry,
    topology: &[crate::TopologyEdge],
    surface: Option<&crate::NprPreparedSurface>,
    direction_field: &SurfaceDirectionField,
    camera: PerspectiveCamera,
    viewport: [u32; 2],
    style: ComicInk,
    seed: u64,
    face_tones: &[GraphiteTonePlan],
    budget: &mut usize,
) -> HatchingOutput {
    let primary_faces = face_tones
        .iter()
        .map(|tone| tone.is_visible())
        .collect::<Vec<_>>();
    if *budget == 0 || !primary_faces.iter().any(|selected| *selected) {
        return HatchingOutput::default();
    }
    let primary_density = face_tones
        .iter()
        .map(|tone| tone.primary_density)
        .collect::<Vec<_>>();
    let primary_coverage = face_tones
        .iter()
        .map(|tone| tone.primary_coverage)
        .collect::<Vec<_>>();
    let form_axis = direction_field.form_axis();
    // A tonal path is a mark on the object, not a new random screen pattern.
    // Keep its plane family in object space so orbiting the camera only
    // reprojects established paths. The selection/visibility of the path still
    // reacts to the current view later in the pipeline.
    let reference = if form_axis.y.abs() < 0.9 {
        glam::Vec3::Y
    } else {
        glam::Vec3::X
    };
    let transverse = (reference - form_axis * reference.dot(form_axis)).normalize_or_zero();
    let side = form_axis.cross(transverse).normalize_or_zero();
    let (sin, cos) = style.hatching_angle.to_radians().sin_cos();
    let plane_normal = (transverse * cos + side * sin).normalize_or_zero();
    if plane_normal.length_squared() <= 1e-8 {
        return HatchingOutput::default();
    }
    let available = *budget;
    let primary = emit_surface_hatching_lane(
        geometry,
        topology,
        surface,
        direction_field,
        camera,
        viewport,
        style,
        &primary_faces,
        &primary_density,
        &primary_coverage,
        plane_normal,
        0,
        1.0,
        available,
    );
    let mut output = primary.candidates;
    let mut confidence_rejected = primary.confidence_rejected;
    let cross_faces = face_tones
        .iter()
        .map(|tone| tone.cross_density > 0.001)
        .collect::<Vec<_>>();
    let cross_density = face_tones
        .iter()
        .map(|tone| tone.cross_density)
        .collect::<Vec<_>>();
    let cross_coverage = face_tones
        .iter()
        .map(|tone| tone.cross_coverage)
        .collect::<Vec<_>>();
    if style.hatching_cross > 0.001 && cross_faces.iter().any(|selected| *selected) {
        // Give the second plane family a vertical component. On a vertical
        // surface this produces a true diagonal cross-hatch instead of another
        // parallel longitudinal set.
        let cross_normal = (side + form_axis * 0.72).normalize_or_zero();
        if cross_normal.length_squared() > 1e-8 {
            let cross = emit_surface_hatching_lane(
                geometry,
                topology,
                surface,
                direction_field,
                camera,
                viewport,
                style,
                &cross_faces,
                &cross_density,
                &cross_coverage,
                cross_normal,
                1,
                style.hatching_cross.clamp(0.0, 1.0),
                available,
            );
            confidence_rejected += cross.confidence_rejected;
            output.extend(cross.candidates);
        }
    }
    let candidates = output
        .into_iter()
        .map(|candidate| {
            (
                RankedCandidate {
                    priority: candidate.coverage,
                    stable_id: u64::from(candidate.id),
                },
                candidate,
            )
        })
        .collect::<Vec<_>>();
    let candidate_count = candidates.len() + confidence_rejected;
    let (candidates, report) = select_ranked(available, candidates);
    let mut strokes = Vec::new();
    let mut corrections = 0;
    let form_style = stroke_layer_style(style, style.form_line_width_scale);
    for candidate in candidates {
        // A correction is a distinct, low-coverage gesture with a stable ID.
        // It refines an accepted hatch, so it never consumes another planned
        // line slot or changes LOD candidate accounting.
        for mut stroke in tessellate_polyline_variants(
            candidate.id,
            FeatureClass::Crease,
            &candidate.points,
            false,
            form_style,
            seed ^ u64::from(candidate.id),
        ) {
            stroke.role = StrokeRole::Tone;
            if candidate.coverage < 1.0 {
                for vertex in &mut stroke.vertices {
                    vertex.coverage *= candidate.coverage * style.form_line_opacity.clamp(0.0, 1.0);
                }
            } else if style.form_line_opacity < 1.0 {
                for vertex in &mut stroke.vertices {
                    vertex.coverage *= style.form_line_opacity.clamp(0.0, 1.0);
                }
            }
            if stroke.correction {
                corrections += 1;
            }
            if !stroke.vertices.is_empty() {
                strokes.push(stroke);
            }
        }
    }
    *budget = budget.saturating_sub(report.accepted);
    HatchingOutput {
        strokes,
        candidates: candidate_count,
        rejected: report.rejected + confidence_rejected,
        confidence_rejected,
        corrections,
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_surface_hatching_lane(
    geometry: &NprGeometry,
    topology: &[crate::TopologyEdge],
    surface: Option<&crate::NprPreparedSurface>,
    direction_field: &SurfaceDirectionField,
    camera: PerspectiveCamera,
    viewport: [u32; 2],
    style: ComicInk,
    selected_faces: &[bool],
    face_density: &[f32],
    face_coverage: &[f32],
    plane_normal: glam::Vec3,
    lane: u32,
    coverage_scale: f32,
    max_paths: usize,
) -> SurfaceHatchLaneOutput {
    let vp = Vec2::new(viewport[0] as f32, viewport[1] as f32);
    let (min, max) = geometry
        .vertices
        .iter()
        .map(|vertex| plane_normal.dot(vertex.position))
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(min, max), value| {
            (min.min(value), max.max(value))
        });
    if !min.is_finite() || !max.is_finite() || max - min <= 1e-6 {
        return SurfaceHatchLaneOutput::default();
    }
    let density = face_density.iter().copied().fold(0.0f32, f32::max);
    let pixel_spacing = (style.hatching_spacing / (0.35 + density * 0.95)).clamp(1.0, 40.0);
    // This is a surface-layout spacing, not the final pixel width of a mark.
    // Deriving it from the current camera projected an entirely new plane grid
    // whenever an object rotated. A fixed local reference scale preserves the
    // generated paths; view-dependent LOD may later select a nested subset.
    const LAYOUT_REFERENCE_PIXELS: f32 = 128.0;
    let world_spacing = ((max - min) * pixel_spacing / LAYOUT_REFERENCE_PIXELS).max(1e-4);
    let first = (min / world_spacing).ceil() * world_spacing;
    let offsets = std::iter::successors(Some(first), |offset| {
        Some(*offset + world_spacing).filter(|next| *next <= max + 1e-6)
    })
    .take(max_paths)
    .collect::<Vec<_>>();
    let paths = trace_parallel_surface_lines(
        geometry,
        topology,
        plane_normal,
        offsets,
        selected_faces,
        0.85,
        max_paths,
    );
    let mut output = SurfaceHatchLaneOutput::default();
    for seed_path in paths {
        let Some(start_face) = seed_path.faces.first().copied() else {
            continue;
        };
        let seed_id = stable_surface_path_id_for_surface(geometry, surface, lane, &seed_path);
        let curvature = seed_path
            .faces
            .iter()
            .map(|face| direction_field.face_curvature(*face as usize))
            .fold(0.0f32, f32::max);
        let max_steps = streamline_step_count(curvature, seed_id);
        // Plane intersections distribute the seeds evenly. The final line is
        // then integrated in the local surface field, which lets graphite flow
        // around smooth curvature instead of reading as a screen-space overlay.
        let traced = trace_surface_streamline(
            geometry,
            topology,
            direction_field,
            selected_faces,
            start_face,
            seed_path.points[seed_path.points.len() / 2],
            (world_spacing * 0.8).max(1e-4),
            max_steps,
            0.85,
        );
        let path = if traced.points.len() >= 2 {
            traced
        } else {
            seed_path
        };
        let form_confidence = surface_path_form_confidence(direction_field, &path);
        if form_confidence < style.min_form_line_confidence.clamp(0.0, 1.0) {
            output.confidence_rejected += 1;
            continue;
        }
        let points = path
            .points
            .iter()
            .map(|point| {
                camera
                    .project(*point, vp)
                    .map(|projected| (projected.screen, camera.normalized_depth(projected.depth)))
            })
            .collect::<Option<Vec<_>>>();
        let Some(points) = points else { continue };
        if points.len() < 2 {
            continue;
        }
        let id = stable_surface_path_id_for_surface(geometry, surface, lane, &path);
        let path_density = path
            .faces
            .iter()
            .filter_map(|face| face_density.get(*face as usize).copied())
            .fold(0.0f32, f32::max);
        let path_coverage = path
            .faces
            .iter()
            .filter_map(|face| face_coverage.get(*face as usize).copied())
            .fold(0.0f32, f32::max);
        // The primary family must retain a visible graphite base even in a
        // light form region; otherwise a continuous value map degenerates into
        // nearly invisible geometry. Cross-hatching still uses its authored
        // low lane coverage on top of this form response.
        let form_coverage = 0.42 + 0.58 * (path_density / density.max(1e-4)).clamp(0.0, 1.0);
        let coverage_scale =
            coverage_scale * form_coverage * path_coverage * form_confidence.sqrt();
        output.candidates.push(SurfaceHatchCandidate {
            id,
            points,
            coverage: coverage_scale,
        });
    }
    output
}

/// A reliable form line needs both an unambiguous tangent and a locally smooth
/// normal field. Curvature does not make a form invalid by itself; it simply
/// lowers trust when a short, irregular triangle fan would otherwise imprint
/// its sampling pattern into a graphite stroke.
fn surface_path_form_confidence(
    direction_field: &SurfaceDirectionField,
    path: &crate::SurfaceHatchPath,
) -> f32 {
    let mut count = 0usize;
    let mut tangent_confidence = 0.0f32;
    let mut curvature_penalty = 0.0f32;
    for face in &path.faces {
        let face = *face as usize;
        tangent_confidence += direction_field.face_confidence(face);
        curvature_penalty += direction_field.face_curvature(face).sqrt();
        count += 1;
    }
    if count == 0 {
        return 0.0;
    }
    let tangent_confidence = tangent_confidence / count as f32;
    let curvature_penalty = curvature_penalty / count as f32;
    // Square-rooted normal turn preserves broad, smooth bends but strongly
    // discounts abrupt one-ring changes caused by coarse or noisy sampling.
    tangent_confidence * (1.0 - curvature_penalty).clamp(0.0, 1.0)
}

pub(super) fn stable_surface_path_id_for_surface(
    geometry: &NprGeometry,
    surface: Option<&crate::NprPreparedSurface>,
    lane: u32,
    path: &crate::SurfaceHatchPath,
) -> u32 {
    let (Some(first), Some(first_face)) = (path.points.first(), path.faces.first()) else {
        return 0x6000_0000 ^ lane;
    };
    let last = path.points.last().unwrap_or(first);
    let last_face = path.faces.last().unwrap_or(first_face);
    let first = surface_path_anchor_key(geometry, surface, *first_face, *first);
    let last = surface_path_anchor_key(geometry, surface, *last_face, *last);
    let (first, last) = if first > last {
        (last, first)
    } else {
        (first, last)
    };
    let mut hash = 0xcbf2_9ce4_8422_2325u64 ^ u64::from(lane);
    for value in first.into_iter().chain(last) {
        hash ^= u64::from(value);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    0x6000_0000 | ((hash ^ (hash >> 32)) as u32 & 0x1fff_ffff)
}

fn surface_path_anchor_key(
    geometry: &NprGeometry,
    surface: Option<&crate::NprPreparedSurface>,
    face: u32,
    point: glam::Vec3,
) -> Vec<u32> {
    if let Some(anchor) =
        surface.and_then(|surface| surface.source_anchor_at_point(face, point).ok())
    {
        return vec![
            anchor.content_id.0 as u32,
            (anchor.content_id.0 >> 32) as u32,
            anchor.triangle,
            quantize_surface_anchor(anchor.barycentric[0]),
            quantize_surface_anchor(anchor.barycentric[1]),
            quantize_surface_anchor(anchor.barycentric[2]),
        ];
    }
    let triangle = geometry.triangles[face as usize];
    let a = geometry.vertices[triangle[0] as usize].position;
    let b = geometry.vertices[triangle[1] as usize].position;
    let c = geometry.vertices[triangle[2] as usize].position;
    let ab = b - a;
    let ac = c - a;
    let ap = point - a;
    let dot_ab_ab = ab.dot(ab);
    let dot_ab_ac = ab.dot(ac);
    let dot_ac_ac = ac.dot(ac);
    let denominator = dot_ab_ab * dot_ac_ac - dot_ab_ac * dot_ab_ac;
    let barycentric = if denominator.abs() <= 1e-10 {
        [1.0, 0.0, 0.0]
    } else {
        let v = (dot_ac_ac * ap.dot(ab) - dot_ab_ac * ap.dot(ac)) / denominator;
        let w = (dot_ab_ab * ap.dot(ac) - dot_ab_ac * ap.dot(ab)) / denominator;
        [1.0 - v - w, v, w]
    };
    vec![
        face,
        quantize_surface_anchor(barycentric[0]),
        quantize_surface_anchor(barycentric[1]),
        quantize_surface_anchor(barycentric[2]),
    ]
}

fn quantize_surface_anchor(value: f32) -> u32 {
    (value.clamp(-1.0, 1.0) * 65_535.0).round() as i32 as u32
}

fn stable_hatch_noise(id: u32) -> f32 {
    let mut value = u64::from(id) ^ 0x9e37_79b9_7f4a_7c15;
    value ^= value >> 30;
    value = value.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value ^= value >> 27;
    ((value >> 32) as u32) as f32 / u32::MAX as f32
}

pub(super) fn underpainting_coverage(seed: u64, face: u32) -> f32 {
    // One value per source face prevents a clipped face from gaining a seam.
    // Keep the range restrained: it should read as uneven pigment, not noise.
    let mixed = seed
        .wrapping_add(u64::from(face).wrapping_mul(0x9e37_79b9))
        .rotate_left(19);
    0.86 + stable_hatch_noise((mixed ^ (mixed >> 32)) as u32) * 0.12
}

pub(super) fn streamline_step_count(curvature: f32, id: u32) -> usize {
    // The one-ring normal turn is small for a well-tessellated cylinder, so
    // normalize its useful range before it influences stroke extent.
    let curve_weight = (curvature * 8.0).clamp(0.0, 1.0);
    let step_variation = 0.18 + stable_hatch_noise(id) * 0.28;
    (24.0 * (1.0 - curve_weight * step_variation))
        .round()
        .clamp(6.0, 24.0) as usize
}

pub(super) fn emit_hatching_segments(
    segments: Vec<HatchSegment>,
    style: ComicInk,
    seed: u64,
    role: StrokeRole,
) -> Vec<TessellatedStroke> {
    let mut buckets: BTreeMap<HatchKey, Vec<HatchSegment>> = BTreeMap::new();
    for segment in segments {
        buckets
            .entry(HatchKey {
                group: segment.group,
                lane: segment.lane,
                line: segment.line,
            })
            .or_default()
            .push(segment);
    }
    let mut output = Vec::new();
    for (key, mut segments) in buckets {
        while let Some(first) = segments.pop() {
            let mut path = vec![first.points[0], first.points[1]];
            let coverage = first.coverage;
            loop {
                let tail = *path.last().unwrap();
                let head = path[0];
                let mut next = None;
                for (index, segment) in segments.iter().enumerate() {
                    if tail.0.distance_squared(segment.points[0].0) <= 1e-4 {
                        next = Some((index, false, false));
                        break;
                    }
                    if tail.0.distance_squared(segment.points[1].0) <= 1e-4 {
                        next = Some((index, true, false));
                        break;
                    }
                    if head.0.distance_squared(segment.points[1].0) <= 1e-4 {
                        next = Some((index, false, true));
                        break;
                    }
                    if head.0.distance_squared(segment.points[0].0) <= 1e-4 {
                        next = Some((index, true, true));
                        break;
                    }
                }
                let Some((index, reverse, prepend)) = next else {
                    break;
                };
                let segment = segments.swap_remove(index);
                let (a, b) = if reverse {
                    (segment.points[1], segment.points[0])
                } else {
                    (segment.points[0], segment.points[1])
                };
                if prepend {
                    path.insert(0, a);
                } else {
                    path.push(b);
                }
            }
            let id = key.group.wrapping_mul(73_856_093)
                ^ (key.line as u32).wrapping_mul(19_349_663)
                ^ u32::from(key.lane).wrapping_mul(83_492_791);
            let mut stroke = tessellate_polyline(
                id,
                crate::feature::FeatureClass::Crease,
                &path,
                false,
                style,
                seed ^ u64::from(id),
            );
            stroke.role = role;
            if coverage < 1.0 {
                for vertex in &mut stroke.vertices {
                    vertex.coverage *= coverage;
                }
            }
            if !stroke.vertices.is_empty() {
                output.push(stroke);
            }
        }
    }
    output
}

fn clip_segment_to_viewport(
    segment: [(Vec2, f32); 2],
    viewport: [u32; 2],
) -> Option<[(Vec2, f32); 2]> {
    let start = segment[0].0;
    let delta = segment[1].0 - start;
    let max = Vec2::new(viewport[0] as f32, viewport[1] as f32);
    let mut lower: f32 = 0.0;
    let mut upper: f32 = 1.0;
    for (origin, step, lower_bound, upper_bound) in [
        (start.x, delta.x, 0.0, max.x),
        (start.y, delta.y, 0.0, max.y),
    ] {
        if step.abs() <= f32::EPSILON {
            if origin < lower_bound || origin > upper_bound {
                return None;
            }
            continue;
        }
        let mut first = (lower_bound - origin) / step;
        let mut second = (upper_bound - origin) / step;
        if first > second {
            std::mem::swap(&mut first, &mut second);
        }
        lower = lower.max(first);
        upper = upper.min(second);
        if lower > upper {
            return None;
        }
    }
    let make = |t: f32| {
        (
            start + delta * t,
            segment[0].1 + (segment[1].1 - segment[0].1) * t,
        )
    };
    Some([make(lower), make(upper)])
}

fn triangle_line_intersections(
    positions: [Vec2; 3],
    depths: [f32; 3],
    normal: Vec2,
    offset: f32,
) -> Vec<(Vec2, f32)> {
    let mut intersections = Vec::with_capacity(3);
    for i in 0..3 {
        let j = (i + 1) % 3;
        let a = positions[i];
        let b = positions[j];
        let da = a.dot(normal) - offset;
        let db = b.dot(normal) - offset;
        if da.abs() <= 1e-4 {
            intersections.push((a, depths[i]));
        }
        if da * db < 0.0 {
            let t = da / (da - db);
            intersections.push((a.lerp(b, t), depths[i] + (depths[j] - depths[i]) * t));
        }
    }
    intersections.sort_by(|a, b| {
        a.0.x
            .total_cmp(&b.0.x)
            .then_with(|| a.0.y.total_cmp(&b.0.y))
    });
    intersections.dedup_by(|a, b| a.0.distance_squared(b.0) < 1e-4);
    intersections
}
