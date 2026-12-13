use crate::PostFx2dService;
use amigo_render_api::post_fx_dirty_bloom;
use amigo_render_api::{DirtyBloom2d, PostFx2dStack};

use super::PostFxDevConsoleCommandOutcome;
use super::parse::{parse_f32, parse_updates};

pub(super) fn handle_dirty_bloom(
    service: &PostFx2dService,
    args: &[String],
) -> PostFxDevConsoleCommandOutcome {
    let mut stack = service.frame_stack().unwrap_or_default();
    let index = ensure_dirty_bloom(&mut stack);
    let mut bloom = stack.effects[index]
        .clone()
        .into_dirty_bloom()
        .unwrap_or_default();

    let updates = match parse_updates(args) {
        Ok(updates) => updates,
        Err(outcome) => return outcome,
    };
    for (field, value) in updates {
        let value = match parse_f32(value) {
            Ok(value) => value,
            Err(message) => return PostFxDevConsoleCommandOutcome::Error(message),
        };
        match field {
            "threshold" => bloom.threshold = value,
            "strength" => bloom.strength = value,
            "small_radius_px" | "small" => bloom.small_radius_px = value,
            "medium_radius_px" | "medium" => bloom.medium_radius_px = value,
            "large_radius_px" | "large" => bloom.large_radius_px = value,
            "dirty_noise" | "noise" => bloom.dirty_noise = value,
            "halation_strength" | "halation" => bloom.halation_strength = value,
            "reflection_smear_x_px" | "smear_x" => bloom.reflection_smear_x_px = value,
            "reflection_smear_y_px" | "smear_y" => bloom.reflection_smear_y_px = value,
            "seed" => bloom.seed = value.max(0.0) as u32,
            other => {
                return PostFxDevConsoleCommandOutcome::Error(format!(
                    "unknown dirty_bloom field `{other}`"
                ));
            }
        }
    }

    bloom = bloom.normalized();
    stack.effects[index] = post_fx_dirty_bloom(bloom);
    service.set_scoped_stacks(vec![
        amigo_render_api::ScopedPostFx2dStack::from_frame_stack(stack.normalized()),
    ]);

    PostFxDevConsoleCommandOutcome::Handled(format!(
        "dirty_bloom threshold={:.2} strength={:.2} small={:.1} medium={:.1} large={:.1} dirty_noise={:.2} halation={:.2} smear_x={:.1} smear_y={:.1} seed={}",
        bloom.threshold,
        bloom.strength,
        bloom.small_radius_px,
        bloom.medium_radius_px,
        bloom.large_radius_px,
        bloom.dirty_noise,
        bloom.halation_strength,
        bloom.reflection_smear_x_px,
        bloom.reflection_smear_y_px,
        bloom.seed
    ))
}

pub(super) fn ensure_dirty_bloom(stack: &mut PostFx2dStack) -> usize {
    if let Some(index) = stack
        .effects
        .iter()
        .position(|effect| effect.kind() == "dirty_bloom")
    {
        return index;
    }

    let insert_at = stack
        .effects
        .iter()
        .position(|effect| matches!(effect.kind(), "crt" | "film_noise"))
        .unwrap_or(stack.effects.len());
    stack
        .effects
        .insert(insert_at, post_fx_dirty_bloom(DirtyBloom2d::default()));
    insert_at
}
