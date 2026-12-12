use crate::rpc;
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    fs::{self, OpenOptions},
    io::{self, BufRead, Read, Write},
    path::Path,
};

const TOOLS: &[(&str, &str)] = &[
    ("system_snapshot", "Read the latest CPU, memory, disk, network, battery and Wi-Fi snapshot."),
    ("thermal_state", "Read thermal pressure, temperature sensors and fan speeds."),
    ("battery_history", "Read battery health, cycle estimates and locally recorded history."),
    ("network_summary", "Read configured targets, DNS, VPN, captive portal and network uptime."),
    ("agent_sessions", "Read active and recently observed local coding agents."),
];
const WRITES: &[(&str, &str, &str, &str)] = &[
    ("set_keep_awake", "Start or end a keep-awake session after approval.", "on", "boolean"),
    ("set_mode", "Change the Top Frame mode after approval.", "name", "string"),
    ("set_powerbank", "Toggle power bank mode after approval.", "on", "boolean"),
    ("start_timer", "Start a timer in seconds after approval.", "secs", "integer"),
];

#[derive(Serialize)]
pub struct Audit {
    pub ts: u64,
    pub tool: String,
    pub success: bool,
}

pub fn issue_token(path: &Path) -> io::Result<String> {
    let mut bytes = [0u8; 32];
    crate::platform::proc::random_bytes(&mut bytes)?;
    let token: String = bytes.iter().map(|n| format!("{n:02x}")).collect();
    let temp = path.with_extension("new");
    let mut file = crate::platform::proc::with_mode(OpenOptions::new().write(true).create_new(true), 0o600).open(&temp)?;
    let result = file.write_all(token.as_bytes()).and_then(|_| file.sync_all()).and_then(|_| fs::rename(&temp, path));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result.map(|_| token)
}

pub fn authorized(path: &Path, offered: Option<&str>) -> bool {
    let Some(offered) = offered.filter(|s| s.len() == 64) else { return false };
    let Ok(meta) = fs::symlink_metadata(path) else { return false };
    if !meta.is_file() || meta.len() != 64 || crate::platform::proc::mode_bits(&meta) & 0o077 != 0 {
        return false;
    }
    fs::read(path).is_ok_and(|secret| secret.iter().zip(offered.bytes()).fold(0, |acc, (a, b)| acc | (*a ^ b)) == 0)
}

pub fn approve(name: &str, args: &Value) -> Result<(), String> {
    // Only static tool names and prevalidated boolean/number/mode labels reach this dialog.
    let detail = match name {
        "set_keep_awake" => format!("Keep awake: {}", args["on"].as_bool().ok_or("on must be a boolean")?),
        "set_powerbank" => format!("Power bank: {}", args["on"].as_bool().ok_or("on must be a boolean")?),
        "set_mode" => {
            let mode = args["name"].as_str().filter(|s| *s == "off" || crate::modes::Mode::parse(s).is_some()).ok_or("invalid mode")?;
            format!("Mode: {mode}")
        }
        "start_timer" => {
            let secs = args["secs"].as_u64().filter(|s| (1..=86_400).contains(s)).ok_or("invalid timer length")?;
            format!("Timer: {secs} seconds")
        }
        _ => return Err("unknown MCP action".into()),
    };
    let script = format!(
        "with timeout of 45 seconds\ndisplay dialog \"Approve Top Frame MCP request? {detail}\" with title \"Top Frame\" buttons {{\"Cancel\", \"Allow\"}} default button \"Cancel\" cancel button \"Cancel\" giving up after 40\nend timeout"
    );
    let output = crate::tools::run_timeout("/usr/bin/osascript", &["-e", &script], 46);
    output.filter(|s| s.contains("button returned:Allow")).map(|_| ()).ok_or_else(|| "MCP request was declined or timed out".into())
}

fn reply(req: Value, token: Option<&str>, call: impl FnOnce(&str, Value) -> Result<Value, String>) -> Option<Value> {
    let id = req.get("id").cloned();
    let error = |id: Value, code: i32, message: &str| json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}});
    if req["jsonrpc"] != "2.0" || !req["method"].is_string() {
        return Some(error(id.unwrap_or(Value::Null), -32600, "Invalid request"));
    }
    let id = id?;
    let params = &req["params"];
    let value =
        match req["method"].as_str()? {
            "initialize" => {
                let version = params["protocolVersion"]
                    .as_str()
                    .filter(|v| matches!(*v, "2024-11-05" | "2025-03-26" | "2025-06-18" | "2025-11-25"))
                    .unwrap_or("2025-11-25");
                json!({
                    "protocolVersion":version, "capabilities":{"tools":{}},
                    "serverInfo":{"name":"topframe","version":env!("CARGO_PKG_VERSION")}
                })
            }
            "ping" => json!({}),
            "tools/list" => {
                let mut list: Vec<_> = TOOLS
                    .iter()
                    .map(|(name, description)| {
                        json!({
                            "name": name, "description": description, "inputSchema": {"type":"object", "additionalProperties":false},
                            "annotations": {"readOnlyHint":true}
                        })
                    })
                    .collect();
                if token.is_some() {
                    list.extend(WRITES.iter().map(|(name, desc, key, kind)| json!({
                    "name": name, "description": desc,
                    "inputSchema": {"type":"object", "properties":{*key:{"type":kind}}, "required":[key], "additionalProperties":false}
                })));
                }
                json!({"tools":list})
            }
            "tools/call" => {
                let name = params["name"].as_str().unwrap_or_default();
                let read = TOOLS.iter().any(|(tool, _)| *tool == name);
                let write = token.is_some() && WRITES.iter().any(|(tool, ..)| *tool == name);
                if !read && !write {
                    return Some(error(id, -32602, "Unknown or disabled tool"));
                }
                match call(name, json!({"input": params["arguments"], "token": write.then_some(token).flatten()})) {
                    Ok(v) => json!({"content":[{"type":"text","text":v.to_string()}], "structuredContent":v}),
                    Err(e) => json!({"content":[{"type":"text","text":e}], "isError":true}),
                }
            }
            _ => return Some(error(id, -32601, "Method not found")),
        };
    Some(json!({"jsonrpc":"2.0","id":id,"result":value}))
}

fn serve(mut input: impl BufRead, mut output: impl Write, token: Option<&str>) -> io::Result<()> {
    loop {
        let mut line = String::new();
        let n = input.by_ref().take(64 << 10).read_line(&mut line)?;
        if n == 0 {
            return Ok(());
        }
        if !line.ends_with('\n') {
            return Err(io::Error::other("MCP request is too large or lacks a newline"));
        }
        let resp = match serde_json::from_str(&line) {
            Ok(req) => reply(req, token, |name, args| rpc::call_blocking("mcp_call", json!({"name":name, "args":args}))),
            Err(_) => Some(json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}})),
        };
        if let Some(resp) = resp {
            writeln!(output, "{resp}")?;
            output.flush()?;
        }
    }
}

pub fn run(args: &[String]) -> Result<(), String> {
    let token = std::env::var("TOPFRAME_MCP_TOKEN")
        .ok()
        .filter(|t| rpc::call_blocking("mcp_validate", json!({"token":t})).is_ok_and(|v| v == true));
    match args {
        [] => serve(io::stdin().lock(), io::stdout().lock(), token.as_deref()).map_err(|e| e.to_string()),
        [a] if a == "token" => {
            let v = rpc::call_blocking("mcp_token", Value::Null)?;
            println!("{}", v.as_str().ok_or("could not generate MCP token")?);
            Ok(())
        }
        [flag, path] if flag == "--socket" => serve_socket(Path::new(path), token.as_deref()).map_err(|e| e.to_string()),
        _ => Err("use: topframe mcp [token | --socket PATH]".into()),
    }
}

#[cfg(not(unix))]
fn serve_socket(_path: &Path, _token: Option<&str>) -> io::Result<()> {
    Err(io::Error::other("the private socket is not available on this platform yet; use stdio"))
}

#[cfg(unix)]
fn serve_socket(path: &Path, token: Option<&str>) -> io::Result<()> {
    use std::{io::BufReader, os::unix::net::UnixListener};
    let parent = path.parent().ok_or_else(|| io::Error::other("socket path needs a private parent directory"))?;
    let dir = fs::metadata(parent)?;
    if !dir.is_dir() || crate::platform::proc::mode_bits(&dir) & 0o077 != 0 || !crate::platform::proc::owned_by_me(&dir) {
        return Err(io::Error::other("socket parent must be a directory owned by this user with mode 0700"));
    }
    let listener = UnixListener::bind(path)?;
    crate::platform::proc::set_mode(path, 0o600)?;
    for conn in listener.incoming() {
        let conn = conn?;
        if let Err(e) = serve(BufReader::new(&conn), &conn, token) {
            eprintln!("topframe mcp: {e}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bearer_token_rotates_and_requires_private_permissions() {
        let dir = std::env::temp_dir().join(format!("topframe-mcp-token-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir(&dir).unwrap();
        let path = dir.join("token");
        let first = issue_token(&path).unwrap();
        assert!(authorized(&path, Some(&first)));
        let second = issue_token(&path).unwrap();
        assert!(!authorized(&path, Some(&first)));
        assert!(authorized(&path, Some(&second)));
        // Mode bits do not exist on Windows; there the per-user folder is the protection.
        #[cfg(unix)]
        {
            crate::platform::proc::set_mode(&path, 0o644).unwrap();
            assert!(!authorized(&path, Some(&second)));
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn negotiates_and_gates_tools() {
        let msg = |method, params| json!({"jsonrpc":"2.0","id":3,"method":method,"params":params});
        let never = |_: &str, _: Value| -> Result<Value, String> { panic!("must never dispatch") };
        let init = reply(msg("initialize", json!({"protocolVersion":"2025-06-18"})), None, never).unwrap();
        assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
        let list = reply(msg("tools/list", Value::Null), None, never).unwrap();
        assert_eq!(list["result"]["tools"].as_array().unwrap().len(), TOOLS.len());
        let rejected = reply(msg("tools/call", json!({"name":"set_powerbank"})), None, never).unwrap();
        assert_eq!(rejected["error"]["code"], -32602);
    }
}
