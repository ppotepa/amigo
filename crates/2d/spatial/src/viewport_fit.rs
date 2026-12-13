#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayeredImageViewportFit2dSceneCommand {
    Fixed,
    Stretch,
    Contain,
    Cover,
}
