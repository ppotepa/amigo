use super::*;

pub(super) fn stroke_data_bytes(stroke: &TessellatedStroke) -> usize {
    stroke
        .vertices
        .len()
        .saturating_mul(std::mem::size_of::<crate::StrokeVertex>())
        + stroke
            .indices
            .len()
            .saturating_mul(std::mem::size_of::<u32>())
}

pub(super) fn stroke_layer_style(mut style: ComicInk, width_scale: f32) -> ComicInk {
    style.crease_width *= width_scale.clamp(0.0, 2.0);
    style
}

pub(super) fn apply_stroke_opacity(strokes: &mut [TessellatedStroke], opacity: f32) {
    let opacity = opacity.clamp(0.0, 1.0);
    for stroke in strokes {
        for vertex in &mut stroke.vertices {
            vertex.coverage *= opacity;
        }
    }
}

pub(super) fn rank_feature_chains(
    chains: Vec<crate::FeatureStroke>,
    geometry: &NprGeometry,
    camera: PerspectiveCamera,
    viewport: Vec2,
    min_crease_length_pixels: f32,
) -> (Vec<crate::FeatureStroke>, usize) {
    let mut rejected = 0usize;
    let selected = chains
        .into_iter()
        .filter(|chain| {
            if chain.class != FeatureClass::Crease {
                return true;
            }
            let length = chain
                .vertices
                .windows(2)
                .filter_map(|edge| {
                    camera
                        .project_segment(
                            geometry.vertices[edge[0] as usize].position,
                            geometry.vertices[edge[1] as usize].position,
                            viewport,
                        )
                        .map(|(a, b)| a.screen.distance(b.screen))
                })
                .sum::<f32>();
            let keep = length >= min_crease_length_pixels.max(0.0);
            if !keep {
                rejected += chain.vertices.len().saturating_sub(1);
            }
            keep
        })
        .collect();
    (selected, rejected)
}

pub(super) fn rank_smooth_contours(
    contours: Vec<crate::SmoothContourStroke>,
    camera: PerspectiveCamera,
    viewport: Vec2,
    min_length_pixels: f32,
) -> (Vec<crate::SmoothContourStroke>, usize) {
    let minimum = min_length_pixels.max(0.0);
    let mut rejected = 0;
    let selected = contours
        .into_iter()
        .filter(|contour| {
            let length = contour
                .points
                .windows(2)
                .filter_map(|segment| camera.project_segment(segment[0], segment[1], viewport))
                .map(|(a, b)| a.screen.distance(b.screen))
                .sum::<f32>();
            let keep = length >= minimum;
            if !keep {
                rejected += 1;
            }
            keep
        })
        .collect();
    (selected, rejected)
}

pub(super) fn is_closed_projected_contour(points: &[(Vec2, f32)]) -> bool {
    points.len() >= 3
        && points
            .first()
            .zip(points.last())
            .is_some_and(|(first, last)| first.0.distance_squared(last.0) <= 1.0e-6)
}

pub(super) fn simplify_projected_contour(
    points: Vec<(Vec2, f32)>,
    tolerance_pixels: f32,
) -> Vec<(Vec2, f32)> {
    let tolerance = tolerance_pixels.max(0.0);
    if tolerance <= f32::EPSILON || points.len() <= 2 {
        return points;
    }
    if !is_closed_projected_contour(&points) {
        return simplify_open_projected_contour(&points, tolerance);
    }
    let ring = &points[..points.len() - 1];
    if ring.len() < 3 {
        return points;
    }
    // A lexicographic anchor makes the treatment of an otherwise cyclic path
    // independent of the triangle at which extraction happened to start.
    let anchor = ring
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            a.0.x
                .total_cmp(&b.0.x)
                .then_with(|| a.0.y.total_cmp(&b.0.y))
                .then_with(|| a.1.total_cmp(&b.1))
        })
        .map(|(index, _)| index)
        .expect("non-empty contour ring has an anchor");
    let mut rotated = ring
        .iter()
        .cycle()
        .skip(anchor)
        .take(ring.len())
        .copied()
        .collect::<Vec<_>>();
    let split = rotated
        .iter()
        .enumerate()
        .skip(1)
        .max_by(|(_, a), (_, b)| {
            a.0.distance_squared(rotated[0].0)
                .total_cmp(&b.0.distance_squared(rotated[0].0))
        })
        .map(|(index, _)| index)
        .unwrap_or(1);
    if split >= rotated.len() - 1 {
        rotated.push(rotated[0]);
        return simplify_open_projected_contour(&rotated, tolerance);
    }
    let mut first = simplify_open_projected_contour(&rotated[..=split], tolerance);
    let mut second = rotated[split..].to_vec();
    second.push(rotated[0]);
    let second = simplify_open_projected_contour(&second, tolerance);
    first.pop();
    first.extend(second);
    first
}

fn simplify_open_projected_contour(points: &[(Vec2, f32)], tolerance: f32) -> Vec<(Vec2, f32)> {
    if points.len() <= 2 {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    mark_rdp_points(
        points,
        0,
        points.len() - 1,
        tolerance * tolerance,
        &mut keep,
    );
    points
        .iter()
        .zip(keep)
        .filter_map(|(point, keep)| keep.then_some(*point))
        .collect()
}

fn mark_rdp_points(
    points: &[(Vec2, f32)],
    start: usize,
    end: usize,
    tolerance_squared: f32,
    keep: &mut [bool],
) {
    if end <= start + 1 {
        return;
    }
    let a = points[start].0;
    let b = points[end].0;
    let direction = b - a;
    let direction_squared = direction.length_squared();
    let (index, distance_squared) = ((start + 1)..end)
        .map(|index| {
            let offset = points[index].0 - a;
            let distance_squared = if direction_squared <= f32::EPSILON {
                offset.length_squared()
            } else {
                let t = (offset.dot(direction) / direction_squared).clamp(0.0, 1.0);
                (offset - direction * t).length_squared()
            };
            (index, distance_squared)
        })
        .max_by(|(_, left), (_, right)| left.total_cmp(right))
        .expect("non-empty RDP interior");
    if distance_squared > tolerance_squared {
        keep[index] = true;
        mark_rdp_points(points, start, index, tolerance_squared, keep);
        mark_rdp_points(points, index, end, tolerance_squared, keep);
    }
}

pub(super) fn retain_strokes_under_budget(
    candidates: Vec<TessellatedStroke>,
    byte_budget: usize,
) -> (Vec<TessellatedStroke>, usize, usize, usize) {
    let mut retained_bytes = 0usize;
    let mut rejected = 0usize;
    let mut rejected_tone = 0usize;
    let mut retained = Vec::new();
    for stroke in candidates {
        let bytes = stroke_data_bytes(&stroke);
        if retained_bytes.saturating_add(bytes) <= byte_budget {
            retained_bytes += bytes;
            retained.push(stroke);
        } else {
            rejected += 1;
            if stroke.role == StrokeRole::Tone {
                rejected_tone += 1;
            }
        }
    }
    (retained, retained_bytes, rejected, rejected_tone)
}
