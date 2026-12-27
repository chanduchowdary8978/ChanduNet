//! Native Messaging host: relays length-prefixed JSON from the browser to Core's named pipe.
//! It exits when the browser closes stdin. It never opens a network socket.
use chandunet::ipc::{self, BrowserMessage, MAX_MESSAGE};
use serde_json::json;
use std::io::{Read, Write};

fn main() {
    let mut input = std::io::stdin().lock();
    let mut output = std::io::stdout().lock();
    loop {
        let mut len = [0u8; 4];
        if input.read_exact(&mut len).is_err() {
            return;
        }
        let len = u32::from_le_bytes(len) as usize;
        if len == 0 || len > MAX_MESSAGE {
            return; // framing is broken or hostile; drop the connection
        }
        let mut body = vec![0u8; len];
        if input.read_exact(&mut body).is_err() {
            return;
        }
        let reply = match serde_json::from_slice::<BrowserMessage>(&body) {
            Ok(message) => ipc::call(&json!({ "cmd": "browser_event", "message": message }))
                .unwrap_or_else(|_| {
                    start_core();
                    json!({ "ok": false, "error": "core_unavailable" })
                }),
            Err(_) => json!({ "ok": false, "error": "invalid_message" }),
        };
        let bytes = reply.to_string().into_bytes();
        if output.write_all(&(bytes.len() as u32).to_le_bytes()).is_err()
            || output.write_all(&bytes).is_err()
            || output.flush().is_err()
        {
            return;
        }
    }
}

/// Recovery path: start Core if it is not running. Core's mutex prevents duplicates.
fn start_core() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let Ok(exe) = std::env::current_exe() else { return };
        let core = exe.with_file_name("chandunet-core.exe");
        let mut command = std::process::Command::new(core);
        command
            .arg("--supervise")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // Leave the browser's job object so Core outlives the browser.
            const BREAKAWAY: u32 = 0x0100_0000;
            const NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(BREAKAWAY | NO_WINDOW);
            if command.spawn().is_ok() {
                return;
            }
            command.creation_flags(NO_WINDOW);
        }
        let _ = command.spawn();
    });
}
