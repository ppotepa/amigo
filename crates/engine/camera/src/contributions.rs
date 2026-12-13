use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderContributions2dSceneCommand {
    pub roles: BTreeMap<String, bool>,
}

impl RenderContributions2dSceneCommand {
    pub fn enabled_or(&self, role: &str, default: bool) -> bool {
        self.roles.get(role).copied().unwrap_or(default)
    }
}
