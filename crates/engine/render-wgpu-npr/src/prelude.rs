pub(crate) use std::collections::{BTreeMap, BTreeSet};

pub(crate) use amigo_core::AmigoResult;
pub(crate) use amigo_math::{
    ColorRgba, Transform3, Vec2, Vec3, cross, dot, normalize, sub, transform_point_3d,
};
pub(crate) use amigo_render_wgpu::{
    ColorVertex, ProjectedTriangle, Viewport, WgpuOffscreenTarget, WgpuTriangleDecoration,
    append_mesh_triangles, project_point_with_camera, projected_triangle_is_sane, triangle_center,
};
