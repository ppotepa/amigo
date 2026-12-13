use amigo_scene::{
    PluginComponentHydrationContext, PluginComponentHydrator, SceneCommand, SceneDocumentError,
    SceneDocumentResult,
};

use super::support::BEHAVIOR_PLUGIN_ID;
use super::{
    BEHAVIOR_COMPONENT_TYPE, BehaviorConditionSceneCommand, BehaviorDocument,
    BehaviorKindSceneCommand, BehaviorSceneCommand, ParticleProfileBurstSceneCommand,
    ParticleProfileCurve4SceneCommand, ParticleProfilePhaseSceneCommand,
    ParticleProfileScalarSceneCommand, ParticleProfileVelocityModeSceneCommand,
    SceneBehaviorDocument, SceneParticleProfileBurstDocument, SceneParticleProfileCurve4Document,
    SceneParticleProfilePhaseDocument, SceneParticleProfileScalarDocument,
    SceneParticleProfileVelocityModeDocument, behavior_plugin_scene_command,
};
use amigo_scene::hydration_support::{color_ramp_from_document, curve1d_from_optional_document};

#[derive(Default)]
pub struct BehaviorPluginComponentHydrator;

impl PluginComponentHydrator for BehaviorPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        BEHAVIOR_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        BEHAVIOR_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx.payload.as_any().downcast_ref::<BehaviorDocument>() else {
            return Err(SceneDocumentError::Hydration {
                scene_id: ctx.document.scene.id.clone(),
                entity_id: ctx.entity.id.clone(),
                component_kind: ctx.component_type.to_owned(),
                message: "Behavior plugin hydrator received wrong payload".to_owned(),
            });
        };

        ctx.commands.push(SceneCommand::Plugin {
            command: behavior_plugin_scene_command(BehaviorSceneCommand {
                source_mod: ctx.source_mod.to_owned(),
                entity_name: ctx.entity_name.to_owned(),
                condition: document.enabled_when.as_ref().map(|condition| {
                    BehaviorConditionSceneCommand {
                        state_key: condition.state.clone(),
                        equals: condition.equals.clone(),
                        not_equals: condition.not_equals.clone(),
                        greater_than: condition.greater_than,
                        greater_or_equal: condition.greater_or_equal,
                        less_than: condition.less_than,
                        less_or_equal: condition.less_or_equal,
                        is_true: condition.is_true,
                        is_false: condition.is_false,
                    }
                }),
                behavior: behavior_from_document(
                    &document.behavior,
                    &ctx.document.scene.id,
                    &ctx.entity.id,
                    ctx.component_type,
                )?,
            }),
        });
        Ok(())
    }
}
fn behavior_from_document(
    behavior: &SceneBehaviorDocument,
    scene_id: &str,
    entity_id: &str,
    component_kind: &str,
) -> SceneDocumentResult<BehaviorKindSceneCommand> {
    Ok(match behavior {
        SceneBehaviorDocument::FreeflightInputController { target, input } => {
            BehaviorKindSceneCommand::FreeflightInputController {
                target_entity: target.clone(),
                thrust_action: input.thrust.clone(),
                turn_action: input.turn.clone(),
                strafe_action: input.strafe.clone(),
            }
        }
        SceneBehaviorDocument::ParticleIntensityController { emitter, action } => {
            BehaviorKindSceneCommand::ParticleIntensityController {
                emitter: emitter.clone(),
                action: action.clone(),
            }
        }
        SceneBehaviorDocument::ParticleProfileController {
            emitter,
            action,
            max_hold_seconds,
            phases,
        } => BehaviorKindSceneCommand::ParticleProfileController {
            emitter: emitter.clone(),
            action: action.clone(),
            max_hold_seconds: *max_hold_seconds,
            phases: phases
                .iter()
                .map(|phase| {
                    particle_profile_phase_from_document(phase, scene_id, entity_id, component_kind)
                })
                .collect::<SceneDocumentResult<Vec<_>>>()?,
        },
        SceneBehaviorDocument::CameraFollowModeController {
            camera,
            action,
            target,
            lerp,
            lookahead_velocity_scale,
            lookahead_max_distance,
            sway_amount,
            sway_frequency,
        } => BehaviorKindSceneCommand::CameraFollowModeController {
            camera: camera.clone(),
            action: action.clone(),
            target: target.clone(),
            lerp: *lerp,
            lookahead_velocity_scale: *lookahead_velocity_scale,
            lookahead_max_distance: *lookahead_max_distance,
            sway_amount: *sway_amount,
            sway_frequency: *sway_frequency,
        },
        SceneBehaviorDocument::ProjectileFireController {
            emitter,
            source,
            action,
            cooldown,
            cooldown_id,
            audio,
        } => BehaviorKindSceneCommand::ProjectileFireController {
            emitter: emitter.clone(),
            source: source.clone(),
            action: action.clone(),
            cooldown_seconds: *cooldown,
            cooldown_id: cooldown_id.clone(),
            audio: audio.clone(),
        },
        SceneBehaviorDocument::MenuNavigationController {
            index_state,
            item_count,
            item_count_state,
            up_action,
            down_action,
            confirm_action,
            wrap,
            move_audio,
            confirm_audio,
            confirm_events,
            selected_color_prefix,
            selected_color,
            unselected_color,
        } => BehaviorKindSceneCommand::MenuNavigationController {
            index_state: index_state.clone(),
            item_count: *item_count,
            item_count_state: item_count_state.clone(),
            up_action: up_action.clone(),
            down_action: down_action.clone(),
            confirm_action: confirm_action.clone(),
            wrap: *wrap,
            move_audio: move_audio.clone(),
            confirm_audio: confirm_audio.clone(),
            confirm_events: confirm_events.clone(),
            selected_color_prefix: selected_color_prefix.clone(),
            selected_color: selected_color.clone(),
            unselected_color: unselected_color.clone(),
        },
        SceneBehaviorDocument::SceneTransitionController { action, scene }
        | SceneBehaviorDocument::SceneBackController { action, scene } => {
            BehaviorKindSceneCommand::SceneTransitionController {
                action: action.clone(),
                scene: scene.clone(),
            }
        }
        SceneBehaviorDocument::SceneAutoTransitionController { scene } => {
            BehaviorKindSceneCommand::SceneAutoTransitionController {
                scene: scene.clone(),
            }
        }
        SceneBehaviorDocument::SetStateOnActionController {
            action,
            key,
            value,
            audio,
        } => BehaviorKindSceneCommand::SetStateOnActionController {
            action: action.clone(),
            key: key.clone(),
            value: value.clone(),
            audio: audio.clone(),
        },
        SceneBehaviorDocument::ToggleStateController {
            action,
            key,
            default,
            audio,
        } => BehaviorKindSceneCommand::ToggleStateController {
            action: action.clone(),
            key: key.clone(),
            default: *default,
            audio: audio.clone(),
        },
        SceneBehaviorDocument::UiThemeSwitcher { bindings, cycle } => {
            BehaviorKindSceneCommand::UiThemeSwitcher {
                bindings: bindings.clone(),
                cycle_action: cycle.clone(),
            }
        }
    })
}

fn particle_profile_phase_from_document(
    phase: &SceneParticleProfilePhaseDocument,
    scene_id: &str,
    entity_id: &str,
    component_kind: &str,
) -> SceneDocumentResult<ParticleProfilePhaseSceneCommand> {
    Ok(ParticleProfilePhaseSceneCommand {
        id: phase.id.clone(),
        start_seconds: phase.start_seconds,
        end_seconds: phase.end_seconds,
        velocity_mode: phase
            .velocity_mode
            .map(particle_profile_velocity_mode_from_document),
        color_ramp: phase
            .color_ramp
            .as_ref()
            .map(|ramp| color_ramp_from_document(ramp, scene_id, entity_id, component_kind))
            .transpose()?,
        spawn_rate: phase
            .spawn_rate
            .as_ref()
            .map(particle_profile_scalar_from_document),
        lifetime: phase
            .lifetime
            .as_ref()
            .map(particle_profile_scalar_from_document),
        lifetime_jitter: phase
            .lifetime_jitter
            .as_ref()
            .map(particle_profile_scalar_from_document),
        speed: phase
            .speed
            .as_ref()
            .map(particle_profile_scalar_from_document),
        speed_jitter: phase
            .speed_jitter
            .as_ref()
            .map(particle_profile_scalar_from_document),
        spread_degrees: phase
            .spread_degrees
            .as_ref()
            .map(particle_profile_scalar_from_document),
        initial_size: phase
            .initial_size
            .as_ref()
            .map(particle_profile_scalar_from_document),
        final_size: phase
            .final_size
            .as_ref()
            .map(particle_profile_scalar_from_document),
        spawn_area_line: phase
            .spawn_area_line
            .as_ref()
            .map(particle_profile_scalar_from_document),
        shape_line: phase
            .shape_line
            .as_ref()
            .map(particle_profile_scalar_from_document),
        shape_circle_weight: phase
            .shape_circle_weight
            .as_ref()
            .map(particle_profile_scalar_from_document),
        shape_line_weight: phase
            .shape_line_weight
            .as_ref()
            .map(particle_profile_scalar_from_document),
        shape_quad_weight: phase
            .shape_quad_weight
            .as_ref()
            .map(particle_profile_scalar_from_document),
        size_curve: phase
            .size_curve
            .as_ref()
            .map(particle_profile_curve4_from_document),
        speed_curve: phase
            .speed_curve
            .as_ref()
            .map(particle_profile_curve4_from_document),
        alpha_curve: phase
            .alpha_curve
            .as_ref()
            .map(particle_profile_curve4_from_document),
        burst: phase
            .burst
            .as_ref()
            .map(particle_profile_burst_from_document),
        clear_forces: phase.clear_forces,
    })
}

fn particle_profile_velocity_mode_from_document(
    document: SceneParticleProfileVelocityModeDocument,
) -> ParticleProfileVelocityModeSceneCommand {
    match document {
        SceneParticleProfileVelocityModeDocument::Free => {
            ParticleProfileVelocityModeSceneCommand::Free
        }
        SceneParticleProfileVelocityModeDocument::SourceInertial => {
            ParticleProfileVelocityModeSceneCommand::SourceInertial
        }
    }
}

fn particle_profile_scalar_from_document(
    document: &SceneParticleProfileScalarDocument,
) -> ParticleProfileScalarSceneCommand {
    ParticleProfileScalarSceneCommand {
        from: document.from,
        to: document.to,
        curve: curve1d_from_optional_document(document.curve.as_ref()),
        intensity_scale: document.intensity_scale,
        noise_scale: document.noise_scale,
    }
}

fn particle_profile_curve4_from_document(
    document: &SceneParticleProfileCurve4Document,
) -> ParticleProfileCurve4SceneCommand {
    ParticleProfileCurve4SceneCommand {
        point0: particle_profile_scalar_from_document(&document.point0),
        point1: particle_profile_scalar_from_document(&document.point1),
        point2: particle_profile_scalar_from_document(&document.point2),
        point3: particle_profile_scalar_from_document(&document.point3),
    }
}

fn particle_profile_burst_from_document(
    document: &SceneParticleProfileBurstDocument,
) -> ParticleProfileBurstSceneCommand {
    ParticleProfileBurstSceneCommand {
        rate_hz: document.rate_hz,
        min_count: document.min_count,
        max_count: document.max_count,
        threshold: document.threshold,
    }
}
