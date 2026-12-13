use crate::document::SceneComponentDocument as DomainComponentDocument;

fn hydrate_component_domains(
    source_mod: &str,
    document: &SceneDocument,
    entity: &crate::SceneEntityDocument,
    entity_name: &str,
    component: &SceneComponentDocument,
    commands: &mut Vec<SceneCommand>,
) -> SceneDocumentResult<bool> {
    match component {
        DomainComponentDocument::TileMapMarker2d {
            symbol,
            tilemap_entity,
            index,
            offset,
        } => {
            commands.push(SceneCommand::Plugin {
                command: tilemap_marker_2d_plugin_scene_command(TileMapMarker2dSceneCommand::new(
                    source_mod.to_owned(),
                    entity_name.to_string(),
                    tilemap_entity.clone(),
                    symbol.clone(),
                    *index,
                    vec2_from_document(*offset),
                )),
            });
        }
        DomainComponentDocument::UiDocument { target, root } => {
            commands.push(SceneCommand::Plugin {
                command: ui_document_plugin_scene_command(UiSceneCommand {
                    source_mod: source_mod.to_owned(),
                    entity_name: entity_name.to_string(),
                    document: ui_document_from_component(
                        target,
                        root,
                        &document.scene.id,
                        &entity.id,
                        component.kind(),
                    )?,
                }),
            });
        }
        DomainComponentDocument::UiThemeSet { active, themes } => {
            commands.push(SceneCommand::Plugin {
                command: ui_theme_set_plugin_scene_command(UiThemeSetSceneCommand {
                    source_mod: source_mod.to_owned(),
                    entity_name: entity_name.to_string(),
                    active: active.clone(),
                    themes: themes
                        .iter()
                        .map(|theme| {
                            ui_theme_from_component(
                                theme,
                                &document.scene.id,
                                &entity.id,
                                component.kind(),
                            )
                        })
                        .collect::<SceneDocumentResult<Vec<_>>>()?,
                }),
            });
        }
        _ => return Ok(false),
    }
    Ok(true)
}
