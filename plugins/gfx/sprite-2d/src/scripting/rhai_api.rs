use std::sync::Arc;

use amigo_core::LaunchSelection;
use amigo_runtime::ServiceRegistry;
use amigo_scripting_api::{ScriptCommand, ScriptCommandQueue};
use amigo_scripting_rhai_api::RhaiDomainBindings;

use crate::sprite::SpriteSceneService;

/// Installs `world.sprite2d` into the Rhai scripting backend.
pub struct Sprite2dRhaiBindings;

impl RhaiDomainBindings for Sprite2dRhaiBindings {
    fn namespace(&self) -> &'static str {
        "sprite2d"
    }

    fn register_api(&self, engine: &mut rhai::Engine) {
        engine
            .register_type_with_name::<Sprite2dApi>("WorldSprite2d")
            .register_fn("frame", Sprite2dApi::frame)
            .register_fn("set_frame", Sprite2dApi::set_frame)
            .register_fn("advance", Sprite2dApi::advance)
            .register_fn("queue", Sprite2dApi::queue);
    }

    fn world_value(&self, services: &ServiceRegistry) -> Option<rhai::Dynamic> {
        Some(rhai::Dynamic::from(Sprite2dApi {
            sprite_scene: services.resolve::<SpriteSceneService>(),
            launch_selection: services.resolve::<LaunchSelection>(),
            command_queue: services.resolve::<ScriptCommandQueue>(),
        }))
    }
}

#[derive(Clone)]
pub struct Sprite2dApi {
    sprite_scene: Option<Arc<SpriteSceneService>>,
    launch_selection: Option<Arc<LaunchSelection>>,
    command_queue: Option<Arc<ScriptCommandQueue>>,
}

impl Sprite2dApi {
    pub fn frame(&mut self, entity_name: &str) -> rhai::INT {
        self.sprite_scene
            .as_ref()
            .and_then(|sprite_scene| sprite_scene.frame_of(entity_name))
            .map(|frame| frame as rhai::INT)
            .unwrap_or(0)
    }

    pub fn set_frame(&mut self, entity_name: &str, frame_index: rhai::INT) -> bool {
        if frame_index < 0 {
            return false;
        }
        self.sprite_scene
            .as_ref()
            .map(|sprite_scene| sprite_scene.set_frame(entity_name, frame_index as u32))
            .unwrap_or(false)
    }

    pub fn advance(&mut self, entity_name: &str, delta_seconds: rhai::FLOAT) -> bool {
        self.sprite_scene
            .as_ref()
            .map(|sprite_scene| sprite_scene.advance_animation(entity_name, delta_seconds as f32))
            .unwrap_or(false)
    }

    pub fn queue(
        &mut self,
        entity_name: &str,
        texture_key: &str,
        width: rhai::INT,
        height: rhai::INT,
    ) -> bool {
        if width <= 0 || height <= 0 {
            return false;
        }
        let (Some(selection), Some(command_queue)) = (&self.launch_selection, &self.command_queue)
        else {
            return false;
        };
        command_queue.submit(ScriptCommand::new(
            "2d.sprite",
            "spawn",
            vec![
                selection.selected_mod().to_owned(),
                entity_name.to_owned(),
                texture_key.to_owned(),
                width.to_string(),
                height.to_string(),
            ],
        ));
        true
    }
}
