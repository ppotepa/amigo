use std::sync::Arc;

use amigo_editor_api::{InspectRequest, InspectRequestService, InspectSource, InspectSubject};
use amigo_render_api::{
    ColorQuantize2d, ColorRamp2d, RainGlass2d, RainGlassPatch, ScopedPostFx2dStack,
};
use amigo_runtime::ServiceRegistry;
use amigo_scripting_rhai_api::RhaiDomainBindings;

use crate::PostFx2dService;
use amigo_render_api::{PostFx2d, post_fx_color_quantize, post_fx_color_ramp, post_fx_rain_glass};

/// Installs `world.postfx` into the Rhai scripting backend.
pub struct PostFxRhaiBindings;

impl RhaiDomainBindings for PostFxRhaiBindings {
    fn namespace(&self) -> &'static str {
        "postfx"
    }

    fn register_api(&self, engine: &mut rhai::Engine) {
        register_api(engine);
    }

    fn world_value(&self, services: &ServiceRegistry) -> Option<rhai::Dynamic> {
        Some(rhai::Dynamic::from(PostFxApi {
            post_fx: services.resolve::<PostFx2dService>(),
            inspect_requests: services.resolve::<InspectRequestService>(),
        }))
    }
}

#[derive(Clone)]
pub struct PostFxApi {
    pub post_fx: Option<Arc<PostFx2dService>>,
    pub inspect_requests: Option<Arc<InspectRequestService>>,
}

impl PostFxApi {
    pub fn count(&mut self) -> rhai::INT {
        self.post_fx
            .as_ref()
            .map(|service| service.frame_effect_count() as rhai::INT)
            .unwrap_or(0)
    }

    pub fn list(&mut self) -> rhai::Array {
        self.post_fx
            .as_ref()
            .map(|service| {
                service
                    .frame_effects()
                    .into_iter()
                    .enumerate()
                    .map(|(index, effect)| item_map(index, effect))
                    .collect::<rhai::Array>()
            })
            .unwrap_or_default()
    }

    pub fn item(&mut self, index: rhai::INT) -> PostFxItemRef {
        PostFxItemRef {
            post_fx: self.post_fx.clone(),
            inspect_requests: self.inspect_requests.clone(),
            index: index.max(0) as usize,
        }
    }

    pub fn frame_effect_enabled(&mut self, index: rhai::INT) -> bool {
        self.post_fx
            .as_ref()
            .map(|service| service.frame_effect_enabled(index.max(0) as usize))
            .unwrap_or(false)
    }

    pub fn set_frame_effect_enabled(&mut self, index: rhai::INT, enabled: bool) -> bool {
        self.post_fx
            .as_ref()
            .map(|service| service.set_frame_effect_enabled(index.max(0) as usize, enabled))
            .unwrap_or(false)
    }

    pub fn color_quantize_palette_size(&mut self) -> rhai::INT {
        self.post_fx
            .as_ref()
            .and_then(|service| {
                service.frame_effects().into_iter().find_map(|effect| {
                    effect
                        .as_color_quantize()
                        .map(|effect| effect.palette_size as rhai::INT)
                })
            })
            .unwrap_or(0)
    }

    pub fn set_color_quantize_palette_size(&mut self, value: rhai::INT) -> rhai::INT {
        self.update_color_quantize(|effect| {
            effect.palette_size = value.clamp(2, 256) as u32;
        })
    }

    pub fn adjust_color_quantize_palette_size(&mut self, delta: rhai::INT) -> rhai::INT {
        self.update_color_quantize(|effect| {
            let next = effect.palette_size as rhai::INT + delta;
            effect.palette_size = next.clamp(2, 256) as u32;
        })
    }

    pub fn set_color_quantize(&mut self, updates: &str) -> bool {
        let mut applied = false;
        self.update_color_quantize(|effect| {
            for token in updates.split_whitespace() {
                let Some((field, value)) = token.split_once('=') else {
                    continue;
                };
                applied |= set_color_quantize_field(effect, field, value);
            }
        });
        applied
    }

    pub fn color_ramp_palette_size(&mut self) -> rhai::INT {
        self.post_fx
            .as_ref()
            .and_then(|service| {
                service.frame_effects().into_iter().find_map(|effect| {
                    effect
                        .as_color_ramp()
                        .map(|effect| effect.palette_size as rhai::INT)
                })
            })
            .unwrap_or(0)
    }

    pub fn set_color_ramp(&mut self, updates: &str) -> bool {
        let mut applied = false;
        self.update_color_ramp(|effect| {
            for token in updates.split_whitespace() {
                let Some((field, value)) = token.split_once('=') else {
                    continue;
                };
                applied |= set_color_ramp_field(effect, field, value);
            }
        });
        applied
    }

    pub fn adjust_color_ramp_palette_size(&mut self, delta: rhai::INT) -> rhai::INT {
        self.update_color_ramp(|effect| {
            let next = effect.palette_size as rhai::INT + delta;
            effect.palette_size = next.clamp(2, 256) as u32;
        })
    }

    pub fn set_rain_glass(&mut self, updates: &str) -> bool {
        let mut applied = false;

        let changed = self.update_rain_glass(|rain| {
            applied = RainGlassPatch::apply_update_string(rain, updates);
        });

        changed && applied
    }

    pub fn set_rain_glass_bool(&mut self, field: &str, value: bool) -> bool {
        let mut applied = false;

        let changed = self.update_rain_glass(|rain| {
            applied = RainGlassPatch::apply_bool(rain, field, value);
        });

        changed && applied
    }

    pub fn set_rain_glass_int(&mut self, field: &str, value: rhai::INT) -> bool {
        let mut applied = false;

        let changed = self.update_rain_glass(|rain| {
            applied = RainGlassPatch::apply_int(rain, field, value as i64);
        });

        changed && applied
    }

    pub fn set_rain_glass_float(&mut self, field: &str, value: rhai::FLOAT) -> bool {
        let mut applied = false;

        let changed = self.update_rain_glass(|rain| {
            applied = RainGlassPatch::apply_float(rain, field, value as f32);
        });

        changed && applied
    }

    pub fn set_rain_glass_debug(&mut self, value: &str) -> bool {
        let mut applied = false;

        let changed = self.update_rain_glass(|rain| {
            applied = RainGlassPatch::apply_debug(rain, value);
        });

        changed && applied
    }

    pub fn set_rain_glass_compose(&mut self, value: &str) -> bool {
        let mut applied = false;

        let changed = self.update_rain_glass(|rain| {
            applied = RainGlassPatch::apply_compose(rain, value);
        });

        changed && applied
    }

    pub fn apply_rain_glass_preset(&mut self, value: &str) -> bool {
        let mut applied = false;

        let changed = self.update_rain_glass(|rain| {
            applied = RainGlassPatch::apply_preset(rain, value);
        });

        changed && applied
    }

    fn update_rain_glass(&self, update: impl FnOnce(&mut RainGlass2d)) -> bool {
        let Some(service) = self.post_fx.as_ref() else {
            return false;
        };

        let mut stack = service.frame_stack().unwrap_or_default();
        let index = stack
            .effects
            .iter()
            .position(|effect| effect.kind() == "rain_glass")
            .unwrap_or_else(|| {
                stack
                    .effects
                    .push(post_fx_rain_glass(RainGlass2d::default()));
                stack.effects.len() - 1
            });

        let mut rain = stack.effects[index]
            .clone()
            .into_rain_glass()
            .unwrap_or_default();
        update(&mut rain);
        stack.effects[index] = post_fx_rain_glass(rain.normalized());
        service.set_scoped_stacks(vec![ScopedPostFx2dStack::from_frame_stack(
            stack.normalized(),
        )]);
        true
    }

    fn update_color_quantize(&self, update: impl FnOnce(&mut ColorQuantize2d)) -> rhai::INT {
        let Some(service) = self.post_fx.as_ref() else {
            return 0;
        };

        let mut stack = service.frame_stack().unwrap_or_default();
        let index = stack
            .effects
            .iter()
            .position(|effect| effect.kind() == "color_quantize")
            .unwrap_or_else(|| {
                stack
                    .effects
                    .push(post_fx_color_quantize(ColorQuantize2d::default()));
                stack.effects.len() - 1
            });

        let mut effect = stack.effects[index]
            .clone()
            .into_color_quantize()
            .unwrap_or_default();
        update(&mut effect);
        let effect = effect.normalized();
        let palette_size = effect.palette_size as rhai::INT;
        stack.effects[index] = post_fx_color_quantize(effect);
        service.set_scoped_stacks(vec![ScopedPostFx2dStack::from_frame_stack(
            stack.normalized(),
        )]);
        palette_size
    }

    fn update_color_ramp(&self, update: impl FnOnce(&mut ColorRamp2d)) -> rhai::INT {
        let Some(service) = self.post_fx.as_ref() else {
            return 0;
        };

        let mut stack = service.frame_stack().unwrap_or_default();
        let index = stack
            .effects
            .iter()
            .position(|effect| effect.kind() == "color_ramp")
            .unwrap_or_else(|| {
                stack
                    .effects
                    .push(post_fx_color_ramp(ColorRamp2d::default()));
                stack.effects.len() - 1
            });

        let mut effect = stack.effects[index]
            .clone()
            .into_color_ramp()
            .unwrap_or_default();
        update(&mut effect);
        let effect = effect.normalized();
        let palette_size = effect.palette_size as rhai::INT;
        stack.effects[index] = post_fx_color_ramp(effect);
        service.set_scoped_stacks(vec![ScopedPostFx2dStack::from_frame_stack(
            stack.normalized(),
        )]);
        palette_size
    }
}

#[derive(Clone)]
pub struct PostFxItemRef {
    post_fx: Option<Arc<PostFx2dService>>,
    inspect_requests: Option<Arc<InspectRequestService>>,
    index: usize,
}

impl PostFxItemRef {
    pub fn exists(&mut self) -> bool {
        self.effect().is_some()
    }

    pub fn index(&mut self) -> rhai::INT {
        self.index as rhai::INT
    }

    pub fn name(&mut self) -> String {
        self.effect()
            .map(|effect| effect.kind().to_owned())
            .unwrap_or_default()
    }

    pub fn active(&mut self) -> bool {
        self.effect()
            .map(|effect| effect.is_active())
            .unwrap_or(false)
    }

    pub fn inspect(&mut self) -> bool {
        let Some(queue) = &self.inspect_requests else {
            return false;
        };
        queue.request(InspectRequest {
            source: InspectSource::Rhai,
            subject: InspectSubject::PostFxFrameItem {
                index: self.index,
                label: self
                    .effect()
                    .map(|effect| format!("{} #{}", effect.kind(), self.index)),
            },
            expression: None,
        });
        true
    }

    fn effect(&self) -> Option<PostFx2d> {
        self.post_fx
            .as_ref()
            .and_then(|service| service.frame_effect_raw(self.index))
    }
}

fn register_api(engine: &mut rhai::Engine) {
    engine
        .register_type_with_name::<PostFxApi>("WorldPostFx")
        .register_type_with_name::<PostFxItemRef>("WorldPostFxItem")
        .register_fn("count", PostFxApi::count)
        .register_fn("list", PostFxApi::list)
        .register_fn("item", PostFxApi::item)
        .register_fn("frame_effect_enabled", PostFxApi::frame_effect_enabled)
        .register_fn(
            "set_frame_effect_enabled",
            PostFxApi::set_frame_effect_enabled,
        )
        .register_fn(
            "color_quantize_palette_size",
            PostFxApi::color_quantize_palette_size,
        )
        .register_fn(
            "set_color_quantize_palette_size",
            PostFxApi::set_color_quantize_palette_size,
        )
        .register_fn(
            "adjust_color_quantize_palette_size",
            PostFxApi::adjust_color_quantize_palette_size,
        )
        .register_fn("set_color_quantize", PostFxApi::set_color_quantize)
        .register_fn(
            "color_ramp_palette_size",
            PostFxApi::color_ramp_palette_size,
        )
        .register_fn("set_color_ramp", PostFxApi::set_color_ramp)
        .register_fn(
            "adjust_color_ramp_palette_size",
            PostFxApi::adjust_color_ramp_palette_size,
        )
        .register_fn("set_rain_glass", PostFxApi::set_rain_glass)
        .register_fn(
            "apply_rain_glass_preset",
            PostFxApi::apply_rain_glass_preset,
        )
        .register_fn("set_rain_glass_bool", PostFxApi::set_rain_glass_bool)
        .register_fn("set_rain_glass_int", PostFxApi::set_rain_glass_int)
        .register_fn("set_rain_glass_float", PostFxApi::set_rain_glass_float)
        .register_fn("set_rain_glass_debug", PostFxApi::set_rain_glass_debug)
        .register_fn("set_rain_glass_compose", PostFxApi::set_rain_glass_compose)
        .register_get("exists", PostFxItemRef::exists)
        .register_get("index", PostFxItemRef::index)
        .register_get("name", PostFxItemRef::name)
        .register_get("active", PostFxItemRef::active)
        .register_fn("inspect", PostFxItemRef::inspect);
}

fn item_map(index: usize, effect: PostFx2d) -> rhai::Dynamic {
    let mut map = rhai::Map::new();
    map.insert("index".into(), (index as rhai::INT).into());
    map.insert("name".into(), effect.clone().kind().to_owned().into());
    map.insert("active".into(), effect.is_active().into());
    map.into()
}

fn set_color_quantize_field(effect: &mut ColorQuantize2d, field: &str, value: &str) -> bool {
    let field = field.trim();
    match field {
        "palette" | "palette_size" | "colors" => value
            .parse::<u32>()
            .map(|value| {
                effect.palette_size = value.clamp(2, 256);
            })
            .is_ok(),
        "seed" => value
            .parse::<u32>()
            .map(|value| {
                effect.seed = value;
            })
            .is_ok(),
        "dither" | "dither_strength" => set_color_quantize_f32(value, |value| {
            effect.dither_strength = value;
        }),
        "scale" | "dither_scale" => set_color_quantize_f32(value, |value| {
            effect.dither_scale = value;
        }),
        "layered" | "layered_dither" => set_color_quantize_f32(value, |value| {
            effect.layered_dither = value;
        }),
        "opacity" => set_color_quantize_f32(value, |value| {
            effect.opacity = value;
        }),
        "luma" | "luma_preserve" => set_color_quantize_f32(value, |value| {
            effect.luma_preserve = value;
        }),
        "highlight" | "highlight_bias" | "light_bias" => set_color_quantize_f32(value, |value| {
            effect.highlight_bias = value;
        }),
        "shadow" | "shadow_bias" => set_color_quantize_f32(value, |value| {
            effect.shadow_bias = value;
        }),
        "contrast" => set_color_quantize_f32(value, |value| {
            effect.contrast = value;
        }),
        "saturation" | "sat" => set_color_quantize_f32(value, |value| {
            effect.saturation = value;
        }),
        "gamma" => set_color_quantize_f32(value, |value| {
            effect.gamma = value;
        }),
        _ => false,
    }
}

fn set_color_quantize_f32(value: &str, set: impl FnOnce(f32)) -> bool {
    value
        .parse::<f32>()
        .map(|value| {
            set(value);
        })
        .is_ok()
}

fn set_color_ramp_field(effect: &mut ColorRamp2d, field: &str, value: &str) -> bool {
    let field = field.trim();
    match field {
        "palette" | "palette_size" | "colors" => value
            .parse::<u32>()
            .map(|value| {
                effect.palette_size = value.clamp(2, 256);
            })
            .is_ok(),
        "seed" => value
            .parse::<u32>()
            .map(|value| {
                effect.seed = value;
            })
            .is_ok(),
        "dither" | "dither_strength" => set_color_quantize_f32(value, |value| {
            effect.dither_strength = value;
        }),
        "scale" | "dither_scale" => set_color_quantize_f32(value, |value| {
            effect.dither_scale = value;
        }),
        "layered" | "layered_dither" => set_color_quantize_f32(value, |value| {
            effect.layered_dither = value;
        }),
        "opacity" => set_color_quantize_f32(value, |value| {
            effect.opacity = value;
        }),
        "luma" | "luma_preserve" => set_color_quantize_f32(value, |value| {
            effect.luma_preserve = value;
        }),
        "highlight" | "highlight_bias" | "light_bias" => set_color_quantize_f32(value, |value| {
            effect.highlight_bias = value;
        }),
        "shadow" | "shadow_bias" => set_color_quantize_f32(value, |value| {
            effect.shadow_bias = value;
        }),
        "contrast" => set_color_quantize_f32(value, |value| {
            effect.contrast = value;
        }),
        "saturation" | "sat" => set_color_quantize_f32(value, |value| {
            effect.saturation = value;
        }),
        "gamma" => set_color_quantize_f32(value, |value| {
            effect.gamma = value;
        }),
        _ => false,
    }
}
