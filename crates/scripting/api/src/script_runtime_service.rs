use std::sync::{Arc, Mutex};

use amigo_core::AmigoResult;

use crate::runtime::{
    DevConsoleEvalResult, DevConsoleScriptContext, ScriptRuntime, ScriptSourceContext,
};
use crate::types::ScriptParams;

#[derive(Debug, Default)]
pub struct ScriptLifecycleState {
    active_scene: Mutex<Option<String>>,
    active_scripts: Mutex<Vec<crate::types::ActiveScriptRef>>,
}

impl ScriptLifecycleState {
    pub fn active_scene(&self) -> Option<String> {
        self.active_scene
            .lock()
            .expect("script lifecycle mutex should not be poisoned")
            .clone()
    }

    pub fn set_active_scene(&self, scene_id: Option<String>) {
        *self
            .active_scene
            .lock()
            .expect("script lifecycle mutex should not be poisoned") = scene_id;
    }

    pub fn active_scripts(&self) -> Vec<crate::types::ActiveScriptRef> {
        self.active_scripts
            .lock()
            .expect("script lifecycle mutex should not be poisoned")
            .clone()
    }

    pub fn set_active_scripts(&self, scripts: Vec<crate::types::ActiveScriptRef>) {
        *self
            .active_scripts
            .lock()
            .expect("script lifecycle mutex should not be poisoned") = scripts;
    }
}

#[derive(Clone)]
pub struct ScriptRuntimeService {
    runtime: Arc<dyn ScriptRuntime>,
}

impl ScriptRuntimeService {
    pub fn new<T>(runtime: T) -> Self
    where
        T: ScriptRuntime + 'static,
    {
        Self {
            runtime: Arc::new(runtime),
        }
    }

    pub fn backend_name(&self) -> &'static str {
        self.runtime.backend_name()
    }

    pub fn file_extension(&self) -> &'static str {
        self.runtime.file_extension()
    }

    pub fn supports_extension(&self, extension: &str) -> bool {
        extension.eq_ignore_ascii_case(self.file_extension())
    }

    pub fn validate_source(&self, source: &str) -> AmigoResult<()> {
        self.runtime.validate(source)
    }

    pub fn set_source_context(&self, context: ScriptSourceContext) -> AmigoResult<()> {
        self.runtime.set_source_context(context)
    }

    pub fn execute_source(&self, source_name: &str, source: &str) -> AmigoResult<()> {
        self.runtime.execute(source_name, source)
    }

    pub fn eval_console(
        &self,
        context: DevConsoleScriptContext,
        source: &str,
    ) -> AmigoResult<DevConsoleEvalResult> {
        self.runtime.eval_console(context, source)
    }

    pub fn unload_source(&self, source_name: &str) -> AmigoResult<()> {
        self.runtime.unload(source_name)
    }

    pub fn call_update(&self, source_name: &str, delta_seconds: f32) -> AmigoResult<()> {
        self.runtime.call_update(source_name, delta_seconds)
    }

    pub fn call_on_enter(&self, source_name: &str) -> AmigoResult<()> {
        self.runtime.call_on_enter(source_name)
    }

    pub fn call_on_exit(&self, source_name: &str) -> AmigoResult<()> {
        self.runtime.call_on_exit(source_name)
    }

    pub fn call_on_event(
        &self,
        source_name: &str,
        topic: &str,
        payload: &[String],
    ) -> AmigoResult<()> {
        self.runtime.call_on_event(source_name, topic, payload)
    }

    pub fn call_event_function(
        &self,
        source_name: &str,
        function_name: &str,
        topic: &str,
        payload: &[String],
    ) -> AmigoResult<()> {
        self.runtime
            .call_event_function(source_name, function_name, topic, payload)
    }

    pub fn call_component_on_attach(
        &self,
        source_name: &str,
        entity_name: &str,
        params: &ScriptParams,
    ) -> AmigoResult<()> {
        self.runtime
            .call_component_on_attach(source_name, entity_name, params)
    }

    pub fn call_component_update(
        &self,
        source_name: &str,
        entity_name: &str,
        params: &ScriptParams,
        delta_seconds: f32,
    ) -> AmigoResult<()> {
        self.runtime
            .call_component_update(source_name, entity_name, params, delta_seconds)
    }

    pub fn call_component_on_detach(
        &self,
        source_name: &str,
        entity_name: &str,
        params: &ScriptParams,
    ) -> AmigoResult<()> {
        self.runtime
            .call_component_on_detach(source_name, entity_name, params)
    }
}
