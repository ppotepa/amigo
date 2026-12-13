#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderDepthMode2dSceneCommand {
    DepthMap,
    Distance,
    ZDepth,
    Infinity,
    Overlay,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RenderDepth2dSceneCommand {
    pub mode: RenderDepthMode2dSceneCommand,
    pub distance_m: Option<f32>,
    pub z_depth: f32,
    pub blur_scale: f32,
}
