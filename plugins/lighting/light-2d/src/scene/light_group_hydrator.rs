use amigo_camera::{camera_optical_response_from_document, RenderContributions2dSceneCommand};
use amigo_scene::{
    LightGroup2dSourceDocument, RenderContributionsDocument, SceneCommand,
    SceneDocumentHydrationContext, SceneDocumentHydrator, SceneDocumentResult,
};

use super::light_group_command::{
    light_group_2d_plugin_scene_command, LightGroup2dSceneCommand,
    LightGroup2dSourceKindSceneCommand, LightGroup2dSourceSceneCommand,
};
use amigo_scene::hydration_support::parse_color_rgba_hex_labeled;

pub const LIGHT_2D_DOCUMENT_HYDRATOR_ID: &str = "light-2d";
pub const LIGHT_2D_DOCUMENT_HYDRATOR_ORDER: i32 = 20;

/// Hydrates `document.visual2d.light_groups`. Runs after the composition
/// hydrator, so command order is spatial, layers, routes, light groups.
pub struct Light2dDocumentHydrator;

impl SceneDocumentHydrator for Light2dDocumentHydrator {
    fn id(&self) -> &'static str {
        LIGHT_2D_DOCUMENT_HYDRATOR_ID
    }

    fn order(&self) -> i32 {
        LIGHT_2D_DOCUMENT_HYDRATOR_ORDER
    }

    fn hydrate_document(
        &self,
        ctx: &mut SceneDocumentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let source_mod = ctx.source_mod;
        let document = ctx.document;
        for group in &document.visual2d.light_groups {
            ctx.commands.push(SceneCommand::Plugin {
                command: light_group_2d_plugin_scene_command(LightGroup2dSceneCommand {
                    source_mod: source_mod.to_owned(),
                    id: group.id.clone(),
                    label: group.label.clone(),
                    color: parse_color_rgba_hex_labeled(
                        &group.color,
                        &document.scene.id,
                        "visual2d",
                        "LightGroup2D",
                        "color",
                    )?,
                    intensity: group.intensity.max(0.0),
                    render_contributions: RenderContributions2dSceneCommand {
                        roles: light_group_render_contribution_defaults(
                            &group.render_contributions,
                        )
                        .into_roles(),
                    },
                    camera_response: camera_optical_response_from_document(group.camera_response),
                    sources: group
                        .sources
                        .iter()
                        .map(light_group_source_from_document)
                        .collect(),
                }),
            });
        }
        Ok(())
    }
}

fn light_group_render_contribution_defaults(
    contributions: &RenderContributionsDocument,
) -> RenderContributionsDocument {
    contributions.clone().with_defaults([
        ("lighting.emit", true),
        ("bloom.source", false),
        ("camera.fx_source", false),
    ])
}

fn light_group_source_from_document(
    source: &LightGroup2dSourceDocument,
) -> LightGroup2dSourceSceneCommand {
    match source {
        LightGroup2dSourceDocument::LightmapChannel {
            source,
            channel,
            response,
        } => LightGroup2dSourceSceneCommand {
            kind: LightGroup2dSourceKindSceneCommand::LightMapChannel {
                source: source.clone(),
                channel: channel.clone(),
            },
            response: response.max(0.0),
        },
        LightGroup2dSourceDocument::GlobalLight { id, response } => {
            LightGroup2dSourceSceneCommand {
                kind: LightGroup2dSourceKindSceneCommand::GlobalLight { id: id.clone() },
                response: response.max(0.0),
            }
        }
    }
}
