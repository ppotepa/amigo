use std::sync::Mutex;

use crate::types::ScriptComponentDefinition;

#[derive(Debug, Default)]
pub struct ScriptComponentService {
    components: Mutex<Vec<ScriptComponentDefinition>>,
}

impl ScriptComponentService {
    pub fn queue(&self, component: ScriptComponentDefinition) {
        let mut components = self
            .components
            .lock()
            .expect("script component service mutex should not be poisoned");
        components.retain(|existing| existing.source_name != component.source_name);
        components.push(component);
    }

    pub fn components(&self) -> Vec<ScriptComponentDefinition> {
        self.components
            .lock()
            .expect("script component service mutex should not be poisoned")
            .clone()
    }

    pub fn clear(&self) {
        self.components
            .lock()
            .expect("script component service mutex should not be poisoned")
            .clear();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptTraceEntry {
    pub label: String,
    pub values: Vec<(String, String)>,
}

#[derive(Debug, Default)]
pub struct ScriptTraceService {
    entries: Mutex<Vec<ScriptTraceEntry>>,
    stack: Mutex<Vec<ScriptTraceEntry>>,
}

impl ScriptTraceService {
    pub fn begin(&self, label: impl Into<String>) {
        self.stack
            .lock()
            .expect("script trace stack mutex should not be poisoned")
            .push(ScriptTraceEntry {
                label: label.into(),
                values: Vec::new(),
            });
    }

    pub fn value(&self, key: impl Into<String>, value: impl Into<String>) {
        let mut stack = self
            .stack
            .lock()
            .expect("script trace stack mutex should not be poisoned");
        if let Some(entry) = stack.last_mut() {
            entry.values.push((key.into(), value.into()));
        }
    }

    pub fn end(&self) -> bool {
        let Some(entry) = self
            .stack
            .lock()
            .expect("script trace stack mutex should not be poisoned")
            .pop()
        else {
            return false;
        };
        self.entries
            .lock()
            .expect("script trace entries mutex should not be poisoned")
            .push(entry);
        true
    }

    pub fn entries(&self) -> Vec<ScriptTraceEntry> {
        self.entries
            .lock()
            .expect("script trace entries mutex should not be poisoned")
            .clone()
    }

    pub fn clear(&self) {
        self.entries
            .lock()
            .expect("script trace entries mutex should not be poisoned")
            .clear();
        self.stack
            .lock()
            .expect("script trace stack mutex should not be poisoned")
            .clear();
    }
}
