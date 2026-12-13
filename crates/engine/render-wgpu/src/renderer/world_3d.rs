use crate::renderer::*;

#[allow(clippy::too_many_arguments)]
pub fn append_mesh_triangles(
    triangles: &mut Vec<ProjectedTriangle>,
    viewport: &Viewport,
    camera: Transform3,
    camera_settings: amigo_render_api::Camera3dRenderSettings,
    light_settings: amigo_render_api::Light3dRenderSettings,
    transform: Transform3,
    geometry: Option<&amigo_render_api::MeshGeometry3d>,
    base_color: ColorRgba,
    render_order: i32,
) {
    if let Some(geometry) = geometry {
        for indices in geometry.indices.as_chunks::<3>().0 {
            let Some(points) = indices
                .iter()
                .map(|index| geometry.positions.get(*index as usize).copied())
                .collect::<Option<Vec<_>>>()
            else {
                continue;
            };
            append_world_triangle(
                triangles,
                viewport,
                camera,
                camera_settings,
                light_settings,
                [
                    transform_point_3d(
                        Vec3::new(points[0][0], points[0][1], points[0][2]),
                        transform,
                    ),
                    transform_point_3d(
                        Vec3::new(points[1][0], points[1][1], points[1][2]),
                        transform,
                    ),
                    transform_point_3d(
                        Vec3::new(points[2][0], points[2][1], points[2][2]),
                        transform,
                    ),
                ],
                base_color,
                render_order,
            );
        }
        return;
    }
    let corners = [
        Vec3::new(-0.5, -0.5, -0.5),
        Vec3::new(0.5, -0.5, -0.5),
        Vec3::new(0.5, 0.5, -0.5),
        Vec3::new(-0.5, 0.5, -0.5),
        Vec3::new(-0.5, -0.5, 0.5),
        Vec3::new(0.5, -0.5, 0.5),
        Vec3::new(0.5, 0.5, 0.5),
        Vec3::new(-0.5, 0.5, 0.5),
    ]
    .map(|point| transform_point_3d(point, transform));
    let faces = [
        [[0usize, 2usize, 1usize], [0usize, 3usize, 2usize]],
        [[4usize, 5usize, 6usize], [4usize, 6usize, 7usize]],
        [[0usize, 1usize, 5usize], [0usize, 5usize, 4usize]],
        [[2usize, 3usize, 7usize], [2usize, 7usize, 6usize]],
        [[1usize, 2usize, 6usize], [1usize, 6usize, 5usize]],
        [[3usize, 0usize, 4usize], [3usize, 4usize, 7usize]],
    ];

    for face_triangles in faces {
        for [a, b, c] in face_triangles {
            append_world_triangle(
                triangles,
                viewport,
                camera,
                camera_settings,
                light_settings,
                [corners[a], corners[b], corners[c]],
                base_color,
                render_order,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn append_world_triangle(
    triangles: &mut Vec<ProjectedTriangle>,
    viewport: &Viewport,
    camera: Transform3,
    camera_settings: amigo_render_api::Camera3dRenderSettings,
    light_settings: amigo_render_api::Light3dRenderSettings,
    world: [Vec3; 3],
    base_color: ColorRgba,
    render_order: i32,
) {
    let projected = world.map(|point| {
        project_point_with_camera(
            point,
            camera,
            *viewport,
            camera_settings.fov_y_degrees,
            camera_settings.near_clip,
            camera_settings.far_clip,
        )
    });
    let [Some(a), Some(b), Some(c)] = projected else {
        return;
    };
    let normal = normalize(cross(sub(world[1], world[0]), sub(world[2], world[0])));
    let center = triangle_center(world);
    if dot(normal, sub(camera.translation, center)) <= 0.0
        || !projected_triangle_is_sane([a.position, b.position, c.position])
    {
        return;
    }
    let light_dir = normalize(Vec3::new(
        -light_settings.direction.x,
        -light_settings.direction.y,
        -light_settings.direction.z,
    ));
    let lit = dot(normal, light_dir).max(0.0) * light_settings.intensity.max(0.0);
    let brightness: f32 = (light_settings.ambient.max(0.0) + lit).clamp(0.0, 1.25);
    let shaded = force_opaque(modulate_color(base_color, brightness));
    triangles.push(ProjectedTriangle {
        depths: [a.depth, b.depth, c.depth],
        points: [a.position, b.position, c.position],
        color: multiply_color(shaded, light_settings.color),
        depth: (a.depth + b.depth + c.depth) / 3.0,
        render_order,
        decoration: None,
    });
}

pub fn triangle_center(points: [Vec3; 3]) -> Vec3 {
    Vec3::new(
        (points[0].x + points[1].x + points[2].x) / 3.0,
        (points[0].y + points[1].y + points[2].y) / 3.0,
        (points[0].z + points[1].z + points[2].z) / 3.0,
    )
}

pub fn projected_triangle_is_sane(points: [Vec2; 3]) -> bool {
    points.iter().all(|point| {
        point.x.is_finite() && point.y.is_finite() && point.x.abs() < 8.0 && point.y.abs() < 8.0
    })
}

pub fn force_opaque(color: ColorRgba) -> ColorRgba {
    ColorRgba::new(color.r, color.g, color.b, 1.0)
}

pub(crate) fn append_text_3d_vertices(
    vertices: &mut Vec<ColorVertex>,
    viewport: &Viewport,
    camera: Transform3,
    content: &str,
    transform: Transform3,
    size: f32,
    color: ColorRgba,
) {
    let pixel_size = (size * 0.18).max(0.05);
    let advance = 6.0 * pixel_size;
    let text_width = content.chars().count() as f32 * advance;
    let start_x = -text_width * 0.5;
    let start_y = -3.5 * pixel_size;

    for (index, ch) in content.chars().enumerate() {
        let rows = glyph_rows(ch);
        let glyph_origin_x = start_x + index as f32 * advance;
        for (row_index, row_bits) in rows.iter().enumerate() {
            for column in 0..5 {
                if row_bits & (1 << (4 - column)) == 0 {
                    continue;
                }

                let min = Vec3::new(
                    glyph_origin_x + column as f32 * pixel_size,
                    start_y + (6 - row_index) as f32 * pixel_size,
                    0.0,
                );
                let max = Vec3::new(min.x + pixel_size, min.y + pixel_size, 0.0);
                let quad = [
                    transform_point_3d(min, transform),
                    transform_point_3d(Vec3::new(max.x, min.y, 0.0), transform),
                    transform_point_3d(max, transform),
                    transform_point_3d(Vec3::new(min.x, max.y, 0.0), transform),
                ];
                let [Some(a), Some(b), Some(c), Some(d)] = quad.map(|point| {
                    project_point(point, camera, *viewport).map(|projected| projected.position)
                }) else {
                    continue;
                };
                push_quad(vertices, a, b, c, d, color);
            }
        }
    }
}

pub fn world_depth_vertices(
    batches: &mut Vec<ColorBatch>,
    pencil: bool,
    depth_write: bool,
) -> &mut Vec<ColorVertex> {
    if batches
        .last()
        .is_none_or(|b| !b.world_depth || b.pencil != pencil || b.depth_write != depth_write)
    {
        batches.push(ColorBatch {
            world_depth: true,
            depth_write,
            pencil,
            blend_mode: ParticleBlendMode2d::Alpha,
            vertices: Vec::new(),
        });
    }
    &mut batches.last_mut().unwrap().vertices
}
