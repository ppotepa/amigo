mod crt;
mod dirty_bloom;
mod parse;
mod rain_glass;
mod shutter_blur;

use crate::PostFx2dService;
use amigo_render_api::post_fx_blur;
use amigo_render_api::{PostFx2d, PostFxBlur2d, PostFxScope2d};

use self::crt::handle_crt;
use self::dirty_bloom::handle_dirty_bloom;
use self::rain_glass::handle_rain_glass;
use self::shutter_blur::handle_shutter_blur;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostFxDevConsoleCommandOutcome {
    Handled(String),
    Error(String),
    Unhandled,
}

pub struct PostFxDevConsoleCommandContext<'a> {
    pub post_fx_service: &'a PostFx2dService,
}

pub fn can_handle_post_fx_dev_console_command(name: &str) -> bool {
    name == "postfx" || name == "postfx.items" || name.starts_with("postfx.")
}

pub fn handle_post_fx_dev_console_command(
    ctx: PostFxDevConsoleCommandContext<'_>,
    name: &str,
    args: &[String],
) -> PostFxDevConsoleCommandOutcome {
    let (name, args) = normalize_postfx_command(name, args);

    match name.as_str() {
        "postfx.cert" => {
            let reports = ctx.post_fx_service.lens_certification_reports();
            if reports.is_empty() {
                return PostFxDevConsoleCommandOutcome::Handled(
                    "postfx.cert: no LensDroplets2D reports".to_owned(),
                );
            }
            let lines = reports
                .into_iter()
                .map(|report| {
                    format!(
                        "LensDroplets2D accepted={} cost={:.1} issues={} renderer={}",
                        report.accepted,
                        report.cost_score,
                        report.issues.len(),
                        ctx.post_fx_service.renderer_mode()
                    )
                })
                .collect::<Vec<_>>();
            PostFxDevConsoleCommandOutcome::Handled(lines.join("\n"))
        }
        "postfx.diagnostics" | "postfx.diag" => {
            let diagnostics = ctx.post_fx_service.diagnostics();
            if diagnostics.is_empty() {
                return PostFxDevConsoleCommandOutcome::Handled(
                    "postfx.diagnostics: no warnings".to_owned(),
                );
            }
            let lines = diagnostics
                .into_iter()
                .map(|diagnostic| {
                    format!(
                        "[{:?}] {} family={} host={} effect={} {}",
                        diagnostic.severity,
                        diagnostic.code,
                        diagnostic.family.unwrap_or("-"),
                        diagnostic.host_id.as_deref().unwrap_or("-"),
                        diagnostic.effect_id.as_deref().unwrap_or("-"),
                        diagnostic.message
                    )
                })
                .collect::<Vec<_>>();
            PostFxDevConsoleCommandOutcome::Handled(lines.join("\n"))
        }
        "postfx.dirty_bloom" => handle_dirty_bloom(ctx.post_fx_service, &args),
        "postfx.crt" => handle_crt(ctx.post_fx_service, &args),
        "postfx.rain_glass" => handle_rain_glass(ctx.post_fx_service, &args),
        "postfx.shutter_blur" | "postfx.shutter" => handle_shutter_blur(ctx.post_fx_service, &args),
        "postfx.stats" => {
            let stack = ctx.post_fx_service.frame_stack().unwrap_or_default();
            let scoped_stacks = ctx.post_fx_service.scoped_stacks();
            let mut camera_capture_count = 0usize;
            let mut scene_local_count = 0usize;
            let mut presentation_count = 0usize;
            let mut debug_count = 0usize;
            let mut previous_count = 0usize;
            let mut draw_layer_stacks = 0usize;
            let mut unsupported_scoped_stacks = 0usize;
            for scoped in &scoped_stacks {
                if matches!(scoped.scope, PostFxScope2d::DrawLayer { .. }) {
                    draw_layer_stacks += 1;
                } else if scoped.scope != PostFxScope2d::Frame {
                    unsupported_scoped_stacks += 1;
                }
                for instance in &scoped.effects {
                    match instance.effect.default_role() {
                        amigo_render_api::PostFxRole2d::CameraCapture => camera_capture_count += 1,
                        amigo_render_api::PostFxRole2d::SceneLocal => scene_local_count += 1,
                        amigo_render_api::PostFxRole2d::Presentation => presentation_count += 1,
                        amigo_render_api::PostFxRole2d::Debug => debug_count += 1,
                        amigo_render_api::PostFxRole2d::Legacy => previous_count += 1,
                    }
                }
            }
            let dirty_bloom_active = stack
                .effects
                .iter()
                .any(|effect| effect.kind() == "dirty_bloom");
            let crt_active = stack.effects.iter().any(|effect| effect.kind() == "crt");
            let film_noise_active = stack
                .effects
                .iter()
                .any(|effect| effect.kind() == "film_noise");
            let lens_active = stack
                .effects
                .iter()
                .any(|effect| effect.kind() == "lens_droplets");
            let wet_active = stack
                .effects
                .iter()
                .any(|effect| effect.kind() == "wet_reflections");
            let rain_glass_active = stack
                .effects
                .iter()
                .any(|effect| effect.kind() == "rain_glass");
            let shutter_blur_active = stack
                .effects
                .iter()
                .any(|effect| effect.kind() == "shutter_blur");
            PostFxDevConsoleCommandOutcome::Handled(format!(
                "postfx.effects={} dirty_bloom_active={} crt_active={} film_noise_active={} lens_droplets_active={} wet_reflections_active={} rain_glass_active={} shutter_blur_active={} role.camera_capture={} role.scene_local={} role.presentation={} role.debug={} role.previous={} draw_layer_stacks={} unsupported_scoped_stacks={} renderer_mode={} overlay_supported={} blur_supported={} world_offscreen_post_fx_supported={}",
                stack.effects.len(),
                dirty_bloom_active,
                crt_active,
                film_noise_active,
                lens_active,
                wet_active,
                rain_glass_active,
                shutter_blur_active,
                camera_capture_count,
                scene_local_count,
                presentation_count,
                debug_count,
                previous_count,
                draw_layer_stacks,
                unsupported_scoped_stacks,
                ctx.post_fx_service.renderer_mode(),
                ctx.post_fx_service.supports_lens_droplets_overlay(),
                ctx.post_fx_service.supports_lens_droplets_blur(),
                ctx.post_fx_service.supports_world_offscreen_post_fx()
            ))
        }
        "postfx.items.list" | "postfx.list" => postfx_items_list(ctx),
        "postfx.items.count" | "postfx.count" => PostFxDevConsoleCommandOutcome::Handled(format!(
            "postfx.items={}",
            ctx.post_fx_service.frame_effect_count()
        )),
        "postfx.items.clear" | "postfx.clear" => {
            ctx.post_fx_service.clear_scoped_stacks();
            PostFxDevConsoleCommandOutcome::Handled("postfx.items cleared".to_owned())
        }
        "postfx.items.add" | "postfx.add" => postfx_items_add(ctx, &args),
        "postfx.items.inspect" | "postfx.inspect" => postfx_items_inspect(ctx, &args),
        _ => PostFxDevConsoleCommandOutcome::Unhandled,
    }
}

fn normalize_postfx_command(name: &str, args: &[String]) -> (String, Vec<String>) {
    let mut normalized_name = name.to_owned();
    let mut normalized_args = args.to_vec();

    if normalized_name == "postfx" {
        if let Some(verb) = normalized_args.first().cloned() {
            normalized_name = format!("postfx.{verb}");
            normalized_args.remove(0);
        } else {
            normalized_name = "postfx.stats".to_owned();
        }
    }

    if normalized_name == "postfx.items" {
        if let Some(verb) = normalized_args.first().cloned() {
            normalized_name = format!("postfx.items.{verb}");
            normalized_args.remove(0);
        } else {
            normalized_name = "postfx.items.list".to_owned();
        }
    }

    (normalized_name, normalized_args)
}

fn postfx_items_list(ctx: PostFxDevConsoleCommandContext<'_>) -> PostFxDevConsoleCommandOutcome {
    let effects = ctx.post_fx_service.frame_effects();

    if effects.is_empty() {
        return PostFxDevConsoleCommandOutcome::Handled("postfx.items=0".to_owned());
    }

    let lines = effects
        .into_iter()
        .enumerate()
        .map(|(index, effect)| describe_postfx_effect(index, &effect))
        .collect::<Vec<_>>();

    PostFxDevConsoleCommandOutcome::Handled(lines.join("\n"))
}

fn postfx_items_add(
    ctx: PostFxDevConsoleCommandContext<'_>,
    args: &[String],
) -> PostFxDevConsoleCommandOutcome {
    let Some(kind) = args.first().map(String::as_str) else {
        return PostFxDevConsoleCommandOutcome::Error("usage: postfx.items add <blur>".to_owned());
    };

    match kind {
        "blur" => {
            ctx.post_fx_service
                .push_frame_effect(post_fx_blur(PostFxBlur2d::default()));
            PostFxDevConsoleCommandOutcome::Handled("postfx.items added blur".to_owned())
        }
        _ => PostFxDevConsoleCommandOutcome::Error(format!(
            "unsupported postfx kind `{kind}`; supported: blur"
        )),
    }
}

fn postfx_items_inspect(
    ctx: PostFxDevConsoleCommandContext<'_>,
    args: &[String],
) -> PostFxDevConsoleCommandOutcome {
    let Some(index) = args.first().and_then(|value| value.parse::<usize>().ok()) else {
        return PostFxDevConsoleCommandOutcome::Error(
            "usage: postfx.items inspect <index>".to_owned(),
        );
    };

    let Some(effect) = ctx.post_fx_service.frame_effect(index) else {
        return PostFxDevConsoleCommandOutcome::Error(format!(
            "postfx item index {index} does not exist"
        ));
    };

    PostFxDevConsoleCommandOutcome::Handled(describe_postfx_effect(index, &effect))
}

fn describe_postfx_effect(index: usize, effect: &PostFx2d) -> String {
    format!(
        "{}: kind={} active={}",
        index,
        effect.clone().kind(),
        effect.is_active()
    )
}
