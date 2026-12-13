use crate::document::SceneComponentDocument as ComponentDocument;

#[allow(clippy::too_many_arguments)]
fn hydrate_component_core(
    source_mod: &str,
    document: &SceneDocument,
    entity: &crate::SceneEntityDocument,
    entity_name: &String,
    component_index: usize,
    component: &SceneComponentDocument,
    hydrators: Option<&crate::ComponentHydratorRegistry>,
    commands: &mut Vec<SceneCommand>,
) -> SceneDocumentResult<bool> {
    if let Some(hydrators) = hydrators
        && hydrators.hydrate_first(crate::ComponentHydrationContext {
            source_mod,
            document,
            entity,
            entity_name,
            component_index,
            component,
            commands,
        })?
    {
        return Ok(true);
    }
    match component {
        ComponentDocument::Camera3d { .. } | ComponentDocument::Light3d { .. } => {}
        ComponentDocument::EntityPool { pool, members } => {
            commands.push(SceneCommand::Plugin {
                command: entity_pool_plugin_scene_command(EntityPoolSceneCommand::new(
                    source_mod.to_owned(),
                    pool.clone().unwrap_or_else(|| entity_name.clone()),
                    members.clone(),
                )),
            });
        }
        ComponentDocument::Lifetime {
            seconds,
            outcome,
            pool,
        } => {
            commands.push(SceneCommand::Plugin {
                command: lifetime_plugin_scene_command(LifetimeSceneCommand::new(
                    source_mod.to_owned(),
                    entity_name.clone(),
                    *seconds,
                    lifetime_outcome_from_document(*outcome, pool.clone()),
                )),
            });
        }
        ComponentDocument::TileMapMarker2d {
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
        _ => return Ok(false),
    }
    Ok(true)
}
