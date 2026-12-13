use amigo_assets::AssetKey;
use amigo_core::LaunchSelection;
use amigo_math::{Transform2, Vec2};
use amigo_runtime::ServiceRegistry;
use amigo_scene::SceneEntityId;
use amigo_scripting_api::ScriptCommandQueue;
use amigo_scripting_rhai_api::RhaiDomainBindingsRegistry;
use amigo_sprite_2d_plugin::scripting::rhai_api::Sprite2dRhaiBindings;
use amigo_sprite_2d_plugin::{Sprite, SpriteDrawCommand, SpriteSceneService, SpriteSheet};

fn eval_with_world(services: &ServiceRegistry, script: &str) {
    let registry = services
        .required::<RhaiDomainBindingsRegistry>()
        .expect("sprite plugin registers its rhai bindings");
    let mut engine = rhai::Engine::new();
    let mut scope = rhai::Scope::new();
    for bindings in registry.all() {
        bindings.register_api(&mut engine);
    }
    scope.push(
        "sprite2d",
        registry.world_values(services).remove("sprite2d").unwrap(),
    );
    engine
        .run_with_scope(&mut scope, script)
        .expect("script runs");
}

fn registered_services() -> ServiceRegistry {
    let mut services = ServiceRegistry::default();
    amigo_scripting_rhai_api::register_rhai_domain_bindings(&mut services, Sprite2dRhaiBindings)
        .unwrap();
    services
}

#[test]
fn sprite2d_namespace_advances_animation_frames() {
    let sprite_scene = SpriteSceneService::default();
    sprite_scene.queue(SpriteDrawCommand {
        entity_id: SceneEntityId::new(17),
        entity_name: "sheet".to_owned(),
        render_layer: String::new(),
        sprite: Sprite {
            texture: AssetKey::new("playground-2d/spritesheets/hello-world-spritesheet"),
            size: Vec2::new(256.0, 128.0),
            sheet: Some(SpriteSheet {
                columns: 4,
                rows: 2,
                frame_count: 8,
                frame_size: Vec2::new(32.0, 32.0),
                fps: 8.0,
                looping: true,
            }),
            sheet_is_explicit: true,
            animation_override: None,
            visual_maps: None,
            frame_index: 0,
            frame_elapsed: 0.0,
        },
        transform: Transform2::default(),
        z_index: 0.0,
        material: None,
        render_contributions: amigo_render_api::RenderContributionSet::default(),
    });
    let mut services = registered_services();
    services.register(sprite_scene).unwrap();
    let sprite_scene = services.required::<SpriteSceneService>().unwrap();

    eval_with_world(&services, r#"sprite2d.advance("sheet", 0.25);"#);

    assert_eq!(sprite_scene.frame_of("sheet"), Some(2));
}

#[test]
fn sprite2d_namespace_queues_spawn_command() {
    let mut services = registered_services();
    services.register(ScriptCommandQueue::default()).unwrap();
    let command_queue = services.required::<ScriptCommandQueue>().unwrap();
    services
        .register(LaunchSelection::new(
            Some("playground-2d".to_owned()),
            Some("sprite-lab".to_owned()),
            vec!["core".to_owned(), "playground-2d".to_owned()],
            true,
        ))
        .unwrap();

    eval_with_world(
        &services,
        r#"sprite2d.queue("sprite", "playground-2d/spritesheets/sprite-lab", 128, 128);"#,
    );

    let pending = command_queue.pending();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].namespace, "2d.sprite");
}
