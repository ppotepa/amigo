use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use amigo_core::AmigoResult;

#[derive(Debug)]
pub struct RunLogService {
    run_id: String,
    runtime_log_path: PathBuf,
    console_log_path: PathBuf,
    runtime_log: Mutex<File>,
    console_log: Mutex<File>,
}

impl RunLogService {
    pub fn new(log_directory: impl AsRef<Path>) -> AmigoResult<Self> {
        let run_id = new_run_log_id();
        Self::new_with_run_id(log_directory, run_id)
    }

    pub fn new_with_run_id(
        log_directory: impl AsRef<Path>,
        run_id: impl Into<String>,
    ) -> AmigoResult<Self> {
        let run_id = run_id.into();
        let log_directory = log_directory.as_ref();
        std::fs::create_dir_all(log_directory).map_err(|error| {
            amigo_core::AmigoError::Message(format!(
                "failed to create run log directory `{}`: {error}",
                log_directory.display()
            ))
        })?;

        let runtime_log_path = log_directory.join(format!("{run_id}.runtime.log"));
        let console_log_path = log_directory.join(format!("{run_id}.console.log"));
        let runtime_log = open_run_log_file(&runtime_log_path)?;
        let console_log = open_run_log_file(&console_log_path)?;

        let service = Self {
            run_id,
            runtime_log_path,
            console_log_path,
            runtime_log: Mutex::new(runtime_log),
            console_log: Mutex::new(console_log),
        };
        service.write_runtime("runtime log opened");
        service.write_console("console log opened");
        Ok(service)
    }

    pub fn default_for_process() -> AmigoResult<Self> {
        Self::new(PathBuf::from("target").join("amigo-runs"))
    }

    pub fn run_id(&self) -> &str {
        &self.run_id
    }

    pub fn runtime_log_path(&self) -> &Path {
        &self.runtime_log_path
    }

    pub fn console_log_path(&self) -> &Path {
        &self.console_log_path
    }

    pub fn write_runtime(&self, line: impl AsRef<str>) {
        write_run_log_line(&self.runtime_log, line.as_ref());
    }

    pub fn write_console(&self, line: impl AsRef<str>) {
        write_run_log_line(&self.console_log, line.as_ref());
    }
}

fn open_run_log_file(path: &Path) -> AmigoResult<File> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| {
            amigo_core::AmigoError::Message(format!(
                "failed to open run log `{}`: {error}",
                path.display()
            ))
        })
}

fn write_run_log_line(log: &Mutex<File>, line: &str) {
    if let Ok(mut file) = log.lock() {
        let _ = writeln!(file, "{} {}", run_log_timestamp(), line);
    }
}

fn new_run_log_id() -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or_default();
    format!("run-{millis}")
}

fn run_log_timestamp() -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or_default();
    format!("t={millis}")
}
