#[derive(Debug, Clone, PartialEq)]
pub struct TileMapMarker2dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub tilemap_entity: Option<String>,
    pub symbol: String,
    pub index: usize,
    pub offset: Vec2,
}

pub const TILEMAP_MARKER_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.gfx.tilemap-2d.scene-command.TileMapMarker2d";

#[derive(Debug, Clone, PartialEq)]
pub struct TileMapMarker2dPluginSceneCommandPayload(pub TileMapMarker2dSceneCommand);

impl crate::PluginSceneCommandPayload for TileMapMarker2dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        TILEMAP_MARKER_2D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn crate::PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<TileMapMarker2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn tilemap_marker_2d_plugin_scene_command(
    command: TileMapMarker2dSceneCommand,
) -> crate::PluginSceneCommand {
    crate::PluginSceneCommand::new(std::sync::Arc::new(
        TileMapMarker2dPluginSceneCommandPayload(command),
    ))
}

impl TileMapMarker2dSceneCommand {
    pub fn new(
        source_mod: impl Into<String>,
        entity_name: impl Into<String>,
        tilemap_entity: Option<String>,
        symbol: impl Into<String>,
        index: usize,
        offset: Vec2,
    ) -> Self {
        Self {
            source_mod: source_mod.into(),
            entity_name: entity_name.into(),
            tilemap_entity,
            symbol: symbol.into(),
            index,
            offset,
        }
    }
}
