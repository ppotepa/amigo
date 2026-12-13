use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SceneUiModelBindingDocument {
    pub path: String,
    pub state: String,
    pub kind: SceneUiModelBindingKindDocument,
    #[serde(default)]
    pub format: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SceneUiModelBindingKindDocument {
    Text,
    Value,
    Height,
    Visible,
    Enabled,
    Selected,
    Options,
    Color,
    Background,
    Theme,
}
