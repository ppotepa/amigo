use amigo_2d_spatial::{
    DepthSource2d, RenderDepth2dSceneCommand, RenderDepthMode2dSceneCommand, resolve_depth_source,
};
use amigo_scene::{
    OpticalLayerRole2dDocument, RenderDepth2dDocument, RenderDepthMode2dDocument, SceneCommand,
    SceneDocumentHydrationContext, SceneDocumentHydrator, SceneDocumentResult,
};

use super::command::{
    DepthCurve2dSceneCommand, DepthSpace2dSceneCommand, LightRoute2dSceneCommand,
    OpticalLayerRole2dSceneCommand, RenderLayer2dSceneCommand, light_route_2d_plugin_scene_command,
    render_layer_2d_plugin_scene_command, visual2d_spatial_plugin_scene_command,
};

pub const COMPOSITION_2D_DOCUMENT_HYDRATOR_ID: &str = "composition";
pub const COMPOSITION_2D_DOCUMENT_HYDRATOR_ORDER: i32 = 10;

/// Hydrates the composition part of `document.visual2d`: depth space, render
/// layers and light routes. Command order: spatial, layers, routes.
pub struct Composition2dDocumentHydrator;

impl SceneDocumentHydrator for Composition2dDocumentHydrator {
    fn id(&self) -> &'static str {
        COMPOSITION_2D_DOCUMENT_HYDRATOR_ID
    }

    fn order(&self) -> i32 {
        COMPOSITION_2D_DOCUMENT_HYDRATOR_ORDER
    }

    fn hydrate_document(
        &self,
        ctx: &mut SceneDocumentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let source_mod = ctx.source_mod;
        let visual2d = &ctx.document.visual2d;
        let commands = &mut *ctx.commands;

        let depth_space = visual2d.spatial.depth_space.to_runtime();
        commands.push(SceneCommand::Plugin {
            command: visual2d_spatial_plugin_scene_command(DepthSpace2dSceneCommand {
                near_m: depth_space.near_m,
                far_m: depth_space.far_m,
                curve: match depth_space.curve {
                    amigo_2d_spatial::DepthCurve2d::Linear => DepthCurve2dSceneCommand::Linear,
                    amigo_2d_spatial::DepthCurve2d::Logarithmic => {
                        DepthCurve2dSceneCommand::Logarithmic
                    }
                },
            }),
        });
        for layer in &visual2d.render_layers {
            commands.push(SceneCommand::Plugin {
                command: render_layer_2d_plugin_scene_command(RenderLayer2dSceneCommand {
                    source_mod: source_mod.to_owned(),
                    id: layer.id.clone(),
                    label: layer.label.clone(),
                    order: layer.order,
                    visible: layer.visible,
                    opacity: layer.opacity.clamp(0.0, 1.0),
                    depth: render_depth_from_document(&layer.depth, depth_space),
                    optical_role: optical_layer_role_from_document(layer.optical_role),
                }),
            });
        }
        for route in &visual2d.light_routes {
            commands.push(SceneCommand::Plugin {
                command: light_route_2d_plugin_scene_command(LightRoute2dSceneCommand {
                    source_mod: source_mod.to_owned(),
                    receiver_layer: route.receiver_layer.clone(),
                    groups: route.groups.clone(),
                }),
            });
        }
        Ok(())
    }
}

fn optical_layer_role_from_document(
    role: OpticalLayerRole2dDocument,
) -> OpticalLayerRole2dSceneCommand {
    match role {
        OpticalLayerRole2dDocument::WorldSurface => OpticalLayerRole2dSceneCommand::WorldSurface,
        OpticalLayerRole2dDocument::SceneMedium => OpticalLayerRole2dSceneCommand::SceneMedium,
        OpticalLayerRole2dDocument::ForegroundMedium => {
            OpticalLayerRole2dSceneCommand::ForegroundMedium
        }
        OpticalLayerRole2dDocument::LensSurface => OpticalLayerRole2dSceneCommand::LensSurface,
        OpticalLayerRole2dDocument::Overlay => OpticalLayerRole2dSceneCommand::Overlay,
        OpticalLayerRole2dDocument::Debug => OpticalLayerRole2dSceneCommand::Debug,
    }
}

fn render_depth_from_document(
    depth: &RenderDepth2dDocument,
    depth_space: amigo_2d_spatial::DepthSpace2d,
) -> RenderDepth2dSceneCommand {
    let source = match depth.mode {
        RenderDepthMode2dDocument::DepthMap => DepthSource2d::DepthMap,
        RenderDepthMode2dDocument::Distance => DepthSource2d::Distance {
            meters: depth.distance_m.unwrap_or(depth_space.near_m),
        },
        RenderDepthMode2dDocument::ZDepth => DepthSource2d::ZDepth {
            value: depth.z_depth,
        },
        RenderDepthMode2dDocument::Infinity => DepthSource2d::Infinity,
        RenderDepthMode2dDocument::Overlay => DepthSource2d::Overlay,
    };
    let resolved = resolve_depth_source(source, depth_space);

    RenderDepth2dSceneCommand {
        mode: match depth.mode {
            RenderDepthMode2dDocument::DepthMap => RenderDepthMode2dSceneCommand::DepthMap,
            RenderDepthMode2dDocument::Distance => RenderDepthMode2dSceneCommand::Distance,
            RenderDepthMode2dDocument::ZDepth => RenderDepthMode2dSceneCommand::ZDepth,
            RenderDepthMode2dDocument::Infinity => RenderDepthMode2dSceneCommand::Infinity,
            RenderDepthMode2dDocument::Overlay => RenderDepthMode2dSceneCommand::Overlay,
        },
        distance_m: resolved.distance_m,
        z_depth: resolved.z_depth.clamp(0.0, 1.0),
        blur_scale: depth.blur_scale.clamp(0.0, 4.0),
    }
}
