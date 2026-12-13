use amigo_capabilities::CapabilityRegistry;
use amigo_core::{AmigoResult, LaunchSelection};
use amigo_modding::ModdingPlugin;
use amigo_runtime::{PluginBundle, RuntimeBuilder, RuntimePlugin, ServiceRegistry};

#[cfg(feature = "devtools")]
use crate::DevtoolsRuntimeBundle;
use crate::{
    AudioRuntimeBundle, CoreRuntimeBundle, EmbeddedPluginManifestsPlugin, PlatformRuntimeBundle,
    ScriptingRuntimeBundle, ThreeDRuntimeBundle, TwoDRuntimeBundle,
};

pub struct FullRuntimeBundle<F>
where
    F: Fn(RuntimeBuilder, LaunchSelection) -> AmigoResult<RuntimeBuilder>,
{
    pub launch_selection: LaunchSelection,
    pub app_host_plugins: F,
    pub modding_plugin: ModdingPlugin,
    #[cfg(feature = "devtools")]
    pub enable_devtools: bool,
}

struct CapabilityDependencyValidationPlugin;

impl RuntimePlugin for CapabilityDependencyValidationPlugin {
    fn name(&self) -> &'static str {
        "amigo-capability-dependency-validation"
    }

    fn register(&self, registry: &mut ServiceRegistry) -> AmigoResult<()> {
        if let Some(capabilities) = registry.resolve::<CapabilityRegistry>() {
            capabilities.validate_dependencies()?;
        }
        Ok(())
    }
}

impl<F> PluginBundle for FullRuntimeBundle<F>
where
    F: Fn(RuntimeBuilder, LaunchSelection) -> AmigoResult<RuntimeBuilder>,
{
    fn name(&self) -> &'static str {
        "amigo-full-runtime-bundle"
    }

    fn register(self, builder: RuntimeBuilder) -> AmigoResult<RuntimeBuilder> {
        #[cfg(all(feature = "npr", feature = "playground"))]
        let enable_npr_playground =
            self.launch_selection.startup_mod.as_deref() == Some("npr-playground");
        let builder = builder
            .with_plugin(EmbeddedPluginManifestsPlugin)?
            .with_bundle(CoreRuntimeBundle)?
            .with_bundle(PlatformRuntimeBundle {
                launch_selection: self.launch_selection,
                app_host_plugins: self.app_host_plugins,
            })?
            .with_bundle(TwoDRuntimeBundle)?
            .with_bundle(AudioRuntimeBundle)?
            .with_bundle(ThreeDRuntimeBundle)?;

        #[cfg(feature = "npr")]
        let builder = builder.with_plugin(amigo_npr_playground_plugin::NprPlugin)?;

        #[cfg(feature = "editor")]
        let builder = builder.with_plugin(amigo_panels::PanelsPlugin)?;

        #[cfg(all(feature = "npr", feature = "playground"))]
        let builder = if enable_npr_playground {
            builder.with_plugin(crate::npr_playground_viewport::NprPlaygroundViewportPlugin)?
        } else {
            builder
        };

        let builder = builder.with_bundle(ScriptingRuntimeBundle {
            modding_plugin: self.modding_plugin,
        })?;

        #[cfg(feature = "devtools")]
        let builder = if self.enable_devtools {
            builder.with_bundle(DevtoolsRuntimeBundle)?
        } else {
            builder
        };

        builder.with_plugin(CapabilityDependencyValidationPlugin)
    }
}
