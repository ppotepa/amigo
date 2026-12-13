use super::*;

pub(super) fn document_message(generation: u64, panel: &Panel) -> ServerMessage {
    ServerMessage::Document {
        version: PROTOCOL_VERSION,
        generation,
        revision: panel.revision,
        document: panel.document.clone(),
    }
}
pub(super) fn connect(exe: &Path, generation: u64, panel: &Panel) -> Result<Connection, String> {
    let mut command = Command::new(exe);
    command
        .arg("--runtime-panel-client")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    spawn_connection(&mut command, generation, panel).map_err(|e| {
        format!(
            "could not start {} --runtime-panel-client: {e}",
            exe.display()
        )
    })
}

pub(super) fn spawn_connection(
    command: &mut Command,
    generation: u64,
    panel: &Panel,
) -> Result<Connection, String> {
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    let mut input = child.stdin.take().unwrap();
    let mut output = child.stdout.take().unwrap();
    let (outgoing, rx) = mpsc::sync_channel(64);
    let (tx, incoming) = mpsc::sync_channel(64);
    let latest: Arc<Mutex<Option<ServerMessage>>> = Arc::default();
    let latest_writer = latest.clone();
    let transport_error: Arc<Mutex<Option<String>>> = Arc::default();
    let writer_error = transport_error.clone();
    let reader_error = transport_error.clone();
    std::thread::spawn(move || {
        loop {
            match rx.recv_timeout(Duration::from_millis(10)) {
                Ok(message) => {
                    if let Err(e) = write_message(&mut input, &message) {
                        *writer_error.lock().unwrap() = Some(e.to_string());
                        break;
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
            if let Some(message) = latest_writer.lock().unwrap().take() {
                if let Err(e) = write_message(&mut input, &message) {
                    *writer_error.lock().unwrap() = Some(e.to_string());
                    break;
                }
            }
        }
    });
    std::thread::spawn(move || {
        loop {
            match read_message(&mut output) {
                Ok(message) => {
                    let close = matches!(message, ClientMessage::Close);
                    if tx.send(message).is_err() || close {
                        break;
                    }
                }
                Err(e) => {
                    *reader_error.lock().unwrap() = Some(e.to_string());
                    break;
                }
            }
        }
    });
    let connection = Connection {
        started: Instant::now(),
        transport_error,
        ready: false,
        last_request: 0,
        child,
        outgoing,
        incoming,
        latest,
    };
    connection
        .outgoing
        .send(document_message(generation, panel))
        .map_err(|e| e.to_string())?;
    Ok(connection)
}
