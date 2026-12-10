//! Local RPC between the tray process and the short-lived UI process.
//!
//! The tray process never loads a web view. The dashboard and settings run in a second
//! process of the same binary (`--ui`) that exits when its window closes, so all WebKit
//! memory goes back to the OS. The UI process asks the tray process for data over a Unix
//! socket in the per-user temp directory (mode 0600), framed as newline-delimited JSON.

use serde_json::{json, Value};
use std::{io, os::unix::fs::PermissionsExt, path::PathBuf, time::Duration};
use tauri::AppHandle;
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::{UnixListener, UnixStream},
    time::timeout,
};

/// Largest request we accept (settings are the biggest payload).
const MAX_REQUEST: u64 = 64 * 1024;

pub fn socket_path() -> PathBuf {
    std::env::var_os("TOPFRAME_SOCK").map(PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join("topframe.sock"))
}

/// True when another tray process already answers on the socket (single-instance guard).
pub fn another_instance_running() -> bool {
    use std::io::{BufRead, BufReader, Write};
    let Ok(mut s) = std::os::unix::net::UnixStream::connect(socket_path()) else { return false };
    let _ = s.set_read_timeout(Some(Duration::from_millis(400)));
    let _ = s.set_write_timeout(Some(Duration::from_millis(400)));
    let mut buf = String::new();
    s.write_all(b"{\"cmd\":\"ping\"}\n").is_ok() && BufReader::new(s).read_line(&mut buf).is_ok() && buf.contains("pong")
}

/// Starts the server. Requests are answered by `crate::app::dispatch`.
pub fn serve(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let path = socket_path();
        let _ = std::fs::remove_file(&path);
        let listener = match UnixListener::bind(&path) {
            Ok(l) => l,
            Err(e) => return eprintln!("topframe: cannot open {}: {e}", path.display()),
        };
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                // Out of file descriptors: back off instead of spinning a worker.
                tokio::time::sleep(Duration::from_millis(50)).await;
                continue;
            };
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let _ = handle(app, stream).await;
            });
        }
    });
}

async fn handle(app: AppHandle, stream: UnixStream) -> io::Result<()> {
    let (read, mut write) = stream.into_split();
    let mut read = BufReader::new(read);
    let mut line = String::new();
    loop {
        line.clear();
        let n = timeout(Duration::from_secs(90), (&mut read).take(MAX_REQUEST).read_line(&mut line))
            .await
            .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))??;
        if n == 0 {
            return Ok(());
        }
        if !line.ends_with('\n') {
            return Err(io::Error::other("request exceeded size limit or ended mid-frame"));
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(req) => match crate::app::dispatch(&app, req["cmd"].as_str().unwrap_or(""), req["args"].clone()).await {
                Ok(v) => json!({ "ok": v }),
                Err(e) => json!({ "err": e }),
            },
            Err(_) => json!({ "err": "malformed request" }),
        };
        timeout(Duration::from_secs(5), write.write_all(format!("{reply}\n").as_bytes()))
            .await
            .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))??;
    }
}

fn parse_reply(line: &str) -> Result<Value, String> {
    let reply: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
    match reply.get("err") {
        Some(e) => Err(e.as_str().unwrap_or("error").to_string()),
        None => Ok(reply["ok"].clone()),
    }
}

/// Blocking client for the command line (`topframe toggle`, ...). No async runtime needed.
pub fn call_blocking(cmd: &str, args: Value) -> Result<Value, String> {
    use std::io::{BufRead, BufReader, Write};
    let mut s = std::os::unix::net::UnixStream::connect(socket_path()).map_err(|_| "Top Frame is not running".to_string())?;
    let _ = s.set_read_timeout(Some(Duration::from_secs(180)));
    writeln!(s, "{}", json!({ "cmd": cmd, "args": args })).map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(s).read_line(&mut line).map_err(|e| e.to_string())?;
    parse_reply(&line)
}

type Wire = BufReader<UnixStream>;
static FAST: tokio::sync::Mutex<Option<Wire>> = tokio::sync::Mutex::const_new(None);

async fn connect() -> io::Result<Wire> {
    timeout(Duration::from_secs(3), UnixStream::connect(socket_path()))
        .await
        .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))?
        .map(BufReader::new)
}

async fn exchange(stream: &mut Wire, req: &Value, seconds: u64) -> io::Result<String> {
    stream.get_mut().write_all(format!("{req}\n").as_bytes()).await?;
    let mut line = String::new();
    timeout(Duration::from_secs(seconds), stream.read_line(&mut line)).await.map_err(|_| io::Error::from(io::ErrorKind::TimedOut))??;
    if line.is_empty() {
        return Err(io::Error::from(io::ErrorKind::UnexpectedEof));
    }
    Ok(line)
}

/// Reuse one connection for frequent read-only requests. Mutations use their own connection,
/// never get retried, and do not block dashboard refreshes behind a system dialog.
pub async fn call(cmd: &str, args: Value) -> Result<Value, String> {
    let io_err = |e: io::Error| format!("cannot reach the Top Frame menu bar process: {e}");
    let req = json!({ "cmd": cmd, "args": args });
    if matches!(cmd, "dash" | "settings_get" | "bootstrap") {
        let mut fast = FAST.lock().await;
        // Hold the connection locally during the round trip so cancellation cannot leave an
        // unread response for another request.
        let mut stream = match fast.take() {
            Some(stream) => stream,
            None => connect().await.map_err(io_err)?,
        };
        let line = match exchange(&mut stream, &req, 3).await {
            Ok(line) => line,
            Err(_) => {
                stream = connect().await.map_err(io_err)?;
                exchange(&mut stream, &req, 3).await.map_err(io_err)?
            }
        };
        *fast = Some(stream);
        return parse_reply(&line);
    }
    let mut stream = connect().await.map_err(io_err)?;
    let line = exchange(&mut stream, &req, 180).await.map_err(io_err)?;
    parse_reply(&line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn request_roundtrip_over_a_socket() {
        let path = std::env::temp_dir().join(format!("topframe-test-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let listener = UnixListener::bind(&path).unwrap();
        tokio::spawn(async move {
            let (s, _) = listener.accept().await.unwrap();
            let (r, mut w) = s.into_split();
            let mut line = String::new();
            BufReader::new(r).read_line(&mut line).await.unwrap();
            let req: Value = serde_json::from_str(&line).unwrap();
            w.write_all(format!("{}\n", json!({ "ok": req["args"] })).as_bytes()).await.unwrap();
        });
        std::env::set_var("TOPFRAME_SOCK", &path);
        let out = call("echo", json!({ "n": 7 })).await.unwrap();
        assert_eq!(out["n"], 7);
        let _ = std::fs::remove_file(&path);
    }
}
