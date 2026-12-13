use std::sync::Mutex;

use amigo_scene::CameraFollow2dSceneCommand;

#[derive(Debug, Default)]
pub struct CameraFollow2dSceneService {
    commands: Mutex<Vec<CameraFollow2dSceneCommand>>,
}

impl CameraFollow2dSceneService {
    pub fn queue(&self, command: CameraFollow2dSceneCommand) {
        let mut commands = self
            .commands
            .lock()
            .expect("camera follow scene service mutex should not be poisoned");
        commands.retain(|existing| existing.entity_name != command.entity_name);
        commands.push(command);
    }

    pub fn clear(&self) {
        self.commands
            .lock()
            .expect("camera follow scene service mutex should not be poisoned")
            .clear();
    }

    pub fn commands(&self) -> Vec<CameraFollow2dSceneCommand> {
        self.commands
            .lock()
            .expect("camera follow scene service mutex should not be poisoned")
            .clone()
    }

    pub fn follow(&self, entity_name: &str) -> Option<CameraFollow2dSceneCommand> {
        self.commands()
            .into_iter()
            .find(|command| command.entity_name == entity_name)
    }

    pub fn entity_names(&self) -> Vec<String> {
        self.commands()
            .into_iter()
            .map(|command| command.entity_name)
            .collect()
    }
}
