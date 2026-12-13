pub(crate) use std::collections::{BTreeMap, BTreeSet};

pub(crate) use amigo_core::AmigoResult;
pub(crate) use amigo_math::{ColorRgba, Transform3, Vec2, Vec3};
pub(crate) use amigo_render_wgpu::{
    ColorVertex, ProjectedTriangle, Viewport, WgpuOffscreenTarget, WgpuTriangleDecoration,
    append_mesh_triangles, cross, dot, normalize, project_point_with_camera,
    projected_triangle_is_sane, sub, transform_point_3d, triangle_center,
};
