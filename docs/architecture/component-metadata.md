# Component metadata ownership

Scene components are owned by the crate or plugin that implements them. `amigo-scene` holds no domain component metadata beyond five built-ins.

## Owner-side contract

An owner declares a `SceneComponentPluginSpec` (`crates/engine/scene/src/plugin_specs.rs`) and installs it with `register_scene_component_plugin_spec`. The spec carries:

- `PLUGIN_ID` and `COMPONENT_TYPE`: the canonical component name, `amigo.<area>.<Name>` (for example `amigo.3d.mesh.Mesh3D`).
- `SEMANTIC_CLASS`: the `SceneComponentSemanticClass` that decides the graph traits of the node (default: generic plugin class).
- associated types: `Payload`, `DescriptorProvider`, `SchemaProvider`, `PluginHydrator`, `GraphProvider`, `MetadataProvider`.

The short name (`Mesh3D`) is an alias that scene YAML may use in place of the canonical name. Aliases come from the schema provider (`aliases()`); a duplicate alias is a registration error.

Descriptors are built with the builder helpers exported from `amigo-scene` (`entity_component_descriptor`, `entity_data_descriptor`, ...). New metadata goes through `ComponentMetadataProvider` registered in `ComponentMetadataProviderRegistry`; consumers build the effective catalog with `ComponentMetadataProviderRegistry::compose`.

## Built-ins in `amigo-scene`

`crates/engine/scene/src/component_metadata.rs` keeps exactly five descriptors: `Camera3D`, `Light3D`, `EntityPool`, `Lifetime` and `TileMapMarker2D`. They are the base set for `compose`. Everything else (2D/3D physics, mesh, material, text, camera, motion, gameplay, events, input, script, UI components) lives in the owning crate.

## Shared hydration helpers

Owners convert document types to runtime types through `amigo_scene::hydration_support` (`transform2_for_entity`, `transform3_for_entity`, `vec2_from_document`, `curve1d_from_document`, `color_ramp_from_document`, `parse_optional_color_rgba_hex`, ...) instead of copying them.

See also `scene-document-hydrators.md` for document-level sections.
