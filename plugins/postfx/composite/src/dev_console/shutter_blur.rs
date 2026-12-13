use crate::PostFx2dService;
use amigo_render_api::post_fx_shutter_blur;
use amigo_render_api::{PostFx2dStack, ShutterBlur2d};

use super::PostFxDevConsoleCommandOutcome;
use super::parse::{parse_bool, parse_f32, parse_updates};

pub(super) fn handle_shutter_blur(
    service: &PostFx2dService,
    args: &[String],
) -> PostFxDevConsoleCommandOutcome {
    let mut stack = service.frame_stack().unwrap_or_default();
    let index = ensure_shutter_blur(&mut stack);
    let mut effect = stack.effects[index]
        .clone()
        .into_shutter_blur()
        .unwrap_or_default();

    let updates = match parse_updates(args) {
        Ok(updates) => updates,
        Err(outcome) => return outcome,
    };

    for (field, value) in updates {
        match field {
            "frame_hold" | "hold" => {
                effect.frame_hold = parse_bool(value).unwrap_or(effect.frame_hold);
            }
            _ => {
                let value = match parse_f32(value) {
                    Ok(value) => value,
                    Err(message) => return PostFxDevConsoleCommandOutcome::Error(message),
                };
                match field {
                    "fps" => effect.fps = value,
                    "speed_s" | "exposure_seconds" | "exposure_s" => {
                        effect.exposure_seconds = value
                    }
                    "shutter_angle" | "angle" => effect.shutter_angle = value,
                    "opacity" | "strength" => effect.opacity = value,
                    "history_mix" | "previous_mix" | "mix" => effect.history_mix = value,
                    "history_mix_2" | "previous_mix_2" | "older_mix" | "mix2" => {
                        effect.history_mix_2 = value
                    }
                    "edge_rejection" | "edge_reject" => effect.edge_rejection = value,
                    "luma_threshold" | "luma" => effect.luma_threshold = value,
                    other => {
                        return PostFxDevConsoleCommandOutcome::Error(format!(
                            "unknown shutter_blur field `{other}`"
                        ));
                    }
                }
            }
        }
    }

    effect = effect.normalized();
    stack.effects[index] = post_fx_shutter_blur(effect);
    service.set_scoped_stacks(vec![
        amigo_render_api::ScopedPostFx2dStack::from_frame_stack(stack.normalized()),
    ]);

    PostFxDevConsoleCommandOutcome::Handled(format!(
        "shutter_blur speed_s={:.3} exposure_frames_60fps={:.1} fps={:.1} angle={:.1} opacity={:.2} history_mix={:.2} history_mix_2={:.2} edge_rejection={:.2} luma_threshold={:.3} frame_hold={}",
        effect.exposure_seconds,
        effect.exposure_frames(1.0 / 60.0),
        effect.fps,
        effect.shutter_angle,
        effect.opacity,
        effect.history_mix,
        effect.history_mix_2,
        effect.edge_rejection,
        effect.luma_threshold,
        effect.frame_hold
    ))
}

pub(super) fn ensure_shutter_blur(stack: &mut PostFx2dStack) -> usize {
    if let Some(index) = stack
        .effects
        .iter()
        .position(|effect| effect.kind() == "shutter_blur")
    {
        return index;
    }

    let insert_at = stack
        .effects
        .iter()
        .position(|effect| matches!(effect.kind(), "crt" | "downscale"))
        .unwrap_or(stack.effects.len());
    stack
        .effects
        .insert(insert_at, post_fx_shutter_blur(ShutterBlur2d::default()));
    insert_at
}
