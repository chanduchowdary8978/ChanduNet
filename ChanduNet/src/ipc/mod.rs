//! Local IPC: newline-delimited JSON over a per-user named pipe. No network listener.
mod protocol;
pub use protocol::*;

use std::io::{BufRead, BufReader, Write};

/// Upper bound for one request line.
pub const MAX_MESSAGE: usize = 1024 * 1024;

/// Pipe name, scoped by user name. Access is enforced by the pipe's DACL, not the name.
pub fn pipe_name() -> String {
    let user: String = std::env::var("USERNAME")
        .unwrap_or_default()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    format!(r"\\.\pipe\chandunet-{user}")
}

/// Blocking client used by the dashboard and the native messaging host.
pub fn call(request: &serde_json::Value) -> std::io::Result<serde_json::Value> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION: a rogue server cannot impersonate us.
        options.security_qos_flags(0x0001_0000);
    }
    // Retry briefly while every pipe instance is busy (ERROR_PIPE_BUSY).
    let mut attempts = 0;
    let mut pipe = loop {
        match options.open(pipe_name()) {
            Ok(pipe) => break pipe,
            Err(e) if e.raw_os_error() == Some(231) && attempts < 50 => {
                attempts += 1;
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Err(e) => return Err(e),
        }
    };
    let mut line = serde_json::to_vec(request)?;
    line.push(b'\n');
    pipe.write_all(&line)?;
    let mut reply = String::new();
    BufReader::new(pipe).read_line(&mut reply)?;
    Ok(serde_json::from_str(&reply)?)
}
