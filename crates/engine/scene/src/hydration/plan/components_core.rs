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
        ComponentDocument::UiModelBindings { bindings } => {
            commands.push(SceneCommand::Plugin {
                command: ui_model_bindings_plugin_scene_command(UiModelBindingsSceneCommand {
                    source_mod: source_mod.to_owned(),
                    entity_name: entity_name.clone(),
                    bindings: bindings
                        .iter()
                        .map(ui_model_binding_from_document)
                        .collect(),
                }),
            });
        }
        _ => return Ok(false),
    }
    Ok(true)
}
