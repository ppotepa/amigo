use super::super::build_scene_hydration_plan;
use crate::load_scene_document_from_str;

#[test]
fn skips_particle_emitter_2d_without_plugin_hydrator() {
    let document = load_scene_document_from_str(
        r#####"
version: 1
scene:
  id: particle-scene
entities:
  - id: emitter
    name: test-emitter
    components:
      - type: amigo.vfx.particles-2d.ParticleEmitter2D
        attached_to: test-source
        local_offset: { x: -12.0, y: 1.0 }
        local_direction_degrees: 180.0
        spawn_area:
          kind: rect
          size: { x: 120.0, y: 20.0 }
        active: false
        spawn_rate: 90.0
        max_particles: 64
        particle_lifetime: 0.5
        initial_speed: 120.0
        velocity_mode: source_inertial
        simulation_space: source
        initial_size: 2.0
        final_size: 8.0
        color: "#FFFFFFFF"
        shape:
          kind: circle
          segments: 8
        line_anchor: start
        shape_choices:
          - weight: 2.0
            shape: { kind: circle, segments: 8 }
          - weight: 1.0
            shape: { kind: line, length: 14.0 }
        shape_over_lifetime:
          - t: 0.0
            shape: { kind: quad }
          - t: 0.75
            shape: { kind: circle, segments: 12 }
        align: emitter
        blend_mode: additive
        motion_stretch:
          enabled: true
          velocity_scale: 2.2
          max_length: 96.0
        material:
          receives_light: true
          light_response: 0.6
        light:
          radius: 24.0
          intensity: 0.35
          mode: source
          glow: false
        emission_rate_curve:
          kind: ease_out
        forces:
          - kind: gravity
            acceleration: { x: 0.0, y: -480.0 }
          - kind: drag
            coefficient: 1.8
"#####,
    )
    .expect("particle scene should parse");

    let plan = build_scene_hydration_plan("test-mod", &document)
        .expect("particle scene hydration should build");

    assert!(plan.commands.iter().all(|command| {
        super::plugin_payload::<crate::ParticleEmitter2dSceneCommand>(command).is_none()
    }));
}

#[test]
fn builds_hydration_plan_for_vector_arcade_scene() {
    let document = load_scene_document_from_str(
        r#####"
version: 1
scene:
  id: vector-arcade
entities:
  - id: actor
    name: test-actor
    components:
      - type: amigo.gfx.vector-2d.VectorShape2D
        kind: polygon
        points:
          - { x: 0.0, y: -6.0 }
          - { x: 12.0, y: 0.0 }
          - { x: 0.0, y: 6.0 }
        stroke_color: "#FFFFFFFF"
  - id: target-pool
    name: test-target-pool
    components:
      - type: EntityPool
        pool: targets
        members:
          - test-target-a
"#####,
    )
    .expect("vector arcade scene should parse");

    let plan = build_scene_hydration_plan("test-mod", &document)
        .expect("vector arcade scene plan should build");

    assert!(plan.commands.iter().all(|command| {
        !matches!(command, crate::SceneCommand::Plugin { command } if command.command_type == "amigo.gfx.vector-2d.scene-command.VectorShape2D")
    }));
    assert!(plan.commands.iter().any(|command| {
        super::plugin_payload::<crate::EntityPoolSceneCommand>(command)
            .is_some_and(|command| command.pool == "targets")
    }));
}
