//! Named pipe server: current-user DACL, remote clients rejected, bounded line size.
use super::{commands, Shared};
use crate::{
    ipc::{self, Request, MAX_MESSAGE},
    platform::system::PipeSecurity,
};
use serde_json::json;
use std::{sync::Arc, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::windows::named_pipe::{NamedPipeServer, ServerOptions},
    sync::Semaphore,
};

const MAX_CLIENTS: usize = 16;

fn create(security: &mut PipeSecurity, first: bool) -> std::io::Result<NamedPipeServer> {
    let mut options = ServerOptions::new();
    // first_pipe_instance makes creation fail if another process already owns the name.
    options.first_pipe_instance(first).reject_remote_clients(true);
    // SAFETY: `security.0` is a valid SECURITY_ATTRIBUTES for the duration of the call.
    unsafe {
        options.create_with_security_attributes_raw(ipc::pipe_name(), std::ptr::addr_of_mut!(security.0).cast())
    }
}

pub async fn serve(state: Shared) -> Result<(), String> {
    let mut security = PipeSecurity::current_user().ok_or("cannot build pipe security descriptor")?;
    let mut server = create(&mut security, true).map_err(|e| format!("pipe: {e}"))?;
    let slots = Arc::new(Semaphore::new(MAX_CLIENTS));
    loop {
        let Ok(permit) = slots.clone().acquire_owned().await else { return Ok(()) };
        if server.connect().await.is_err() {
            server = create(&mut security, false).map_err(|e| e.to_string())?;
            continue;
        }
        let connected = server;
        server = create(&mut security, false).map_err(|e| e.to_string())?;
        let state = state.clone();
        tokio::task::spawn_local(async move {
            handle(connected, state).await;
            drop(permit);
        });
    }
}

async fn handle(pipe: NamedPipeServer, state: Shared) {
    let mut reader = BufReader::new(pipe);
    loop {
        let mut line = Vec::new();
        let read = tokio::time::timeout(
            Duration::from_secs(30),
            (&mut reader).take(MAX_MESSAGE as u64).read_until(b'\n', &mut line),
        )
        .await;
        if !matches!(read, Ok(Ok(n)) if n > 0) || line.last() != Some(&b'\n') {
            return;
        }
        let reply = match serde_json::from_slice::<Request>(&line) {
            Ok(request) => match commands::execute(&state, request).await {
                Ok(data) => json!({ "ok": true, "data": data }),
                Err(error) => json!({ "ok": false, "error": error }),
            },
            Err(_) => json!({ "ok": false, "error": "invalid request" }),
        };
        let mut bytes = reply.to_string().into_bytes();
        bytes.push(b'\n');
        if reader.get_mut().write_all(&bytes).await.is_err() {
            return;
        }
    }
}
