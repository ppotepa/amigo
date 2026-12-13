#[derive(Clone, Debug, PartialEq)]
pub struct Relight2dContribution {
    pub source_id: String,
    pub intensity: f32,
    pub color_rgba: [f32; 4],
}
