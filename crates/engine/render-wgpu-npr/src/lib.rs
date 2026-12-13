//! NPR execution on top of `amigo-render-wgpu`. The renderer core knows nothing
//! about NPR; this crate registers itself as a world pass extension and owns the
//! NPR GPU pipelines, stroke tessellation and per-frame stroke history.

mod extension;
mod mesh;
mod npr;
mod prelude;
mod strokes;

pub use extension::WgpuNprWorldPass;
pub use npr::{NprGpuSurface, WgpuNprRenderer};
