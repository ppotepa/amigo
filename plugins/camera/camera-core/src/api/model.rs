use crate::{CameraProjection, Viewport};
use amigo_camera::CameraId;

#[derive(Debug, Clone)]
pub struct Camera {
    pub id: CameraId,
    pub projection: CameraProjection,
    pub viewport: Viewport,
}
