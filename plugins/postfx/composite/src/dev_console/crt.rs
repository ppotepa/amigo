use crate::PostFx2dService;
use amigo_render_api::post_fx_crt;
use amigo_render_api::{Crt2d, PostFx2dStack};

use super::PostFxDevConsoleCommandOutcome;
use super::parse::{parse_f32, parse_updates};

pub(super) fn handle_crt(
    service: &PostFx2dService,
    args: &[String],
) -> PostFxDevConsoleCommandOutcome {
    let mut stack = service.frame_stack().unwrap_or_default();
    let index = ensure_crt(&mut stack);
    let mut crt = stack.effects[index].clone().into_crt().unwrap_or_default();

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
            "scanline_opacity" | "scanlines" => crt.scanline_opacity = value,
            "scanline_frequency_px" | "frequency" => crt.scanline_frequency_px = value,
            "rgb_split_px" | "rgb_split" => crt.rgb_split_px = value,
            "curvature" => crt.curvature = value,
            "vignette" => crt.vignette = value,
            "phosphor_mask" | "phosphor" => crt.phosphor_mask = value,
            "brightness_compensation" | "brightness" => crt.brightness_compensation = value,
            other => {
                return PostFxDevConsoleCommandOutcome::Error(format!(
                    "unknown crt field `{other}`"
                ));
            }
        }
    }

    crt = crt.normalized();
    stack.effects[index] = post_fx_crt(crt);
    service.set_scoped_stacks(vec![
        amigo_render_api::ScopedPostFx2dStack::from_frame_stack(stack.normalized()),
    ]);

    PostFxDevConsoleCommandOutcome::Handled(format!(
        "crt scanline_opacity={:.2} frequency={:.1} rgb_split={:.1} curvature={:.3} vignette={:.2} phosphor={:.2} brightness={:.2}",
        crt.scanline_opacity,
        crt.scanline_frequency_px,
        crt.rgb_split_px,
        crt.curvature,
        crt.vignette,
        crt.phosphor_mask,
        crt.brightness_compensation
    ))
}

pub(super) fn ensure_crt(stack: &mut PostFx2dStack) -> usize {
    if let Some(index) = stack
        .effects
        .iter()
        .position(|effect| effect.kind() == "crt")
    {
        return index;
    }

    stack.effects.push(post_fx_crt(Crt2d::default()));
    stack.effects.len() - 1
}
