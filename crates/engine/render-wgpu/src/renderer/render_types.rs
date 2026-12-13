use amigo_math::{ColorRgba, Vec2};
use amigo_render_api::{ParticleBlendMode2dPrimitive, ParticleLineAnchor2dPrimitive};

use crate::renderer::vertices::{ColorVertex, TextureVertex};

pub type ParticleBlendMode2d = ParticleBlendMode2dPrimitive;
pub(crate) type ParticleLineAnchor2d = ParticleLineAnchor2dPrimitive;

#[derive(Clone, Copy)]
pub struct ProjectedPoint {
    pub position: Vec2,
    pub depth: f32,
}

/// Marks a projected triangle as carrying per-triangle data owned by a world
/// pass extension. `slot` indexes the side table that extension keeps for the
/// frame; the renderer core never interprets it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WgpuTriangleDecoration {
    pub owner: &'static str,
    pub slot: u32,
}

#[derive(Clone)]
pub struct ProjectedTriangle {
    pub depths: [f32; 3],
    pub points: [Vec2; 3],
    pub color: ColorRgba,
    pub depth: f32,
    pub render_order: i32,
    pub decoration: Option<WgpuTriangleDecoration>,
}

#[derive(Clone, Copy)]
pub(crate) struct TextureUvRect {
    pub(crate) u0: f32,
    pub(crate) v0: f32,
    pub(crate) u1: f32,
    pub(crate) v1: f32,
}

#[derive(Clone)]
pub(crate) struct TextureBatch {
    pub(crate) blend_mode: TextureBlendMode,
    pub(crate) bind_group: wgpu::BindGroup,
    pub(crate) _owned_sampler: Option<wgpu::Sampler>,
    pub(crate) vertices: Vec<TextureVertex>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TextureBlendMode {
    Opaque,
    Alpha,
    Additive,
    Screen,
    Multiply,
    Lighten,
}

#[derive(Clone)]
pub struct ColorBatch {
    pub world_depth: bool,
    pub depth_write: bool,
    pub blend_mode: ParticleBlendMode2d,
    pub pencil: bool,
    pub vertices: Vec<ColorVertex>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SpriteSheet {
    pub columns: u32,
    pub rows: u32,
    pub frame_count: u32,
    pub frame_size: Vec2,
    pub fps: f32,
    pub looping: bool,
}

impl SpriteSheet {
    pub(crate) fn visible_frame_count(&self) -> u32 {
        self.frame_count
            .max(1)
            .min(self.columns.max(1).saturating_mul(self.rows.max(1)))
    }
}
