use amigo_assets::AssetKey;
use amigo_core::AmigoResult;
use amigo_math::Vec2;
use amigo_runtime::Runtime;
use amigo_scene::{SceneCommand, SceneCommandQueue};

use crate::scene::Sprite2dSceneCommand;
use amigo_scripting_api::{RuntimeScriptCommandHandler, ScriptCommand};

pub struct Sprite2dScriptCommandHandler;

impl RuntimeScriptCommandHandler for Sprite2dScriptCommandHandler {
    fn name(&self) -> &'static str {
        "2d.sprite"
    }

    fn can_handle(&self, command: &ScriptCommand) -> bool {
        command.namespace == "2d.sprite" && command.name == "spawn" && command.arguments.len() == 5
    }

    fn handle(&self, runtime: &Runtime, command: ScriptCommand) -> AmigoResult<()> {
        let scene_command_queue = runtime.required::<SceneCommandQueue>()?;
        if let Some(scene_command) = parse_sprite_spawn(command) {
            scene_command_queue.submit(scene_command);
        }
        Ok(())
    }
}

fn parse_sprite_spawn(command: ScriptCommand) -> Option<SceneCommand> {
    let [source_mod, entity_name, texture_key, width, height] = command.arguments.as_slice() else {
        return None;
    };
    let size = parse_vec2(width, height)?;
    Some(SceneCommand::Plugin {
        command: super::scene_command::sprite_plugin_scene_command(Sprite2dSceneCommand::new(
            source_mod.clone(),
            entity_name.clone(),
            AssetKey::new(texture_key.clone()),
            size,
        )),
    })
}

fn parse_vec2(x: &str, y: &str) -> Option<Vec2> {
    let x = x.parse::<f32>().ok()?;
    let y = y.parse::<f32>().ok()?;
    Some(Vec2::new(x, y))
}
