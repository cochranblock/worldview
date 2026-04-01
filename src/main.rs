// Unlicense — cochranblock.org
// Contributors: GotEmCoach, KOVA, Claude Opus 4.6, Google Gemini Pro 3
//! worldview — live C2 terminal broadcast with OPSEC redaction.
//! Streams tmux panes through regex scrubber to the web.
//! Pure Rust. Zero JS. The redacted terminal IS the marketing.

use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::Html,
    routing::get,
    Router,
};
use regex::Regex;
use std::process::Command;
use std::sync::Arc;
use tokio::sync::broadcast;

/// OPSEC patterns to redact
fn build_redactor() -> Vec<(Regex, &'static str)> {
    vec![
        // IPv4
        (Regex::new(r"\b\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}\b").unwrap(), "[IP-REDACTED]"),
        // API keys (generic patterns)
        (Regex::new(r"(?i)(api[_-]?key|token|secret|password)\s*[=:]\s*\S+").unwrap(), "$1=[REDACTED]"),
        // AWS keys
        (Regex::new(r"AKIA[0-9A-Z]{16}").unwrap(), "[AWS-KEY-REDACTED]"),
        // GitHub tokens
        (Regex::new(r"gh[ps]_[A-Za-z0-9_]{36,}").unwrap(), "[GH-TOKEN-REDACTED]"),
        (Regex::new(r"github_pat_[A-Za-z0-9_]{82,}").unwrap(), "[GH-PAT-REDACTED]"),
        // Cloudflare tokens
        (Regex::new(r"[A-Za-z0-9_-]{40}").unwrap(), "[CF-TOKEN-REDACTED]"),  // too broad — refine later
        // SSH private keys
        (Regex::new(r"-----BEGIN [A-Z ]+ PRIVATE KEY-----").unwrap(), "[PRIVATE-KEY-REDACTED]"),
        // Email addresses (optional — might want to keep some)
        // (Regex::new(r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}").unwrap(), "[EMAIL-REDACTED]"),
        // .env file values
        (Regex::new(r"(?i)(CF_TOKEN|GITHUB_TOKEN|RESEND_API_KEY|PORTFOLIO_MASTER_KEY)\s*=\s*\S+").unwrap(), "$1=[REDACTED]"),
        // JWT tokens (eyJ...)
        (Regex::new(r"eyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}").unwrap(), "[JWT-REDACTED]"),
    ]
}

/// f0: Scrub a line of text
fn f0_redact(line: &str, patterns: &[(Regex, &str)]) -> String {
    let mut out = line.to_string();
    for (re, replacement) in patterns {
        out = re.replace_all(&out, *replacement).to_string();
    }
    out
}

/// f1: Capture tmux pane output
fn f1_capture_pane(session: &str, window: &str, lines: usize) -> String {
    Command::new("tmux")
        .args(["capture-pane", "-t", &format!("{}:{}", session, window), "-p", "-S", &format!("-{}", lines)])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

/// f2: WebSocket handler — streams redacted pane output
async fn f2_ws_handler(ws: WebSocketUpgrade) -> axum::response::Response {
    ws.on_upgrade(f3_handle_socket)
}

async fn f3_handle_socket(mut socket: WebSocket) {
    let patterns = build_redactor();
    let session = "kova-c2";
    let mut last_content = String::new();

    loop {
        // Capture all panes summary
        let mut output = String::new();
        
        // Get window list
        let windows = Command::new("tmux")
            .args(["list-windows", "-t", session, "-F", "#{window_index}:#{window_name}"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default();

        for line in windows.lines().take(5) {
            let idx = line.split(':').next().unwrap_or("0");
            let name = line.split(':').nth(1).unwrap_or("?");
            let pane = f1_capture_pane(session, idx, 5);
            let redacted = f0_redact(&pane, &patterns);
            output.push_str(&format!("═══ {} ═══\n{}\n", name, redacted));
        }

        // Only send if changed
        if output != last_content {
            last_content = output.clone();
            if socket.send(Message::Text(output.into())).await.is_err() {
                break;
            }
        }

        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    }
}

/// f4: Terminal UI page — pure HTML/CSS, zero JS except WebSocket connect
async fn f4_terminal_page() -> Html<String> {
    Html(r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Worldview — Live C2 Feed | CochranBlock</title>
<style>
* { margin: 0; padding: 0; box-sizing: border-box; }
body { background: #050508; color: #00d9ff; font-family: 'JetBrains Mono', 'Courier New', monospace; font-size: 13px; }
.header { padding: 12px 20px; border-bottom: 1px solid rgba(0,217,255,0.15); display: flex; justify-content: space-between; }
.header h1 { font-size: 16px; color: #00d9ff; }
.header .status { color: #00ffcc; font-size: 12px; }
.terminal { padding: 12px 20px; white-space: pre-wrap; word-wrap: break-word; line-height: 1.5; min-height: 90vh; }
.redacted { color: #ff6b35; background: rgba(255,107,53,0.1); padding: 0 4px; border-radius: 2px; }
.pane-header { color: #9d4edd; font-weight: bold; margin-top: 8px; }
.connecting { color: #64748b; animation: pulse 2s infinite; }
@keyframes pulse { 0%,100% { opacity: 1; } 50% { opacity: 0.5; } }
</style>
</head>
<body>
<div class="header">
  <h1>◇ WORLDVIEW</h1>
  <span class="status" id="status">connecting...</span>
</div>
<pre class="terminal" id="terminal"><span class="connecting">Establishing secure connection to C2...</span></pre>
<script>
const ws = new WebSocket((location.protocol === 'https:' ? 'wss://' : 'ws://') + location.host + '/ws');
const term = document.getElementById('terminal');
const status = document.getElementById('status');
ws.onopen = () => { status.textContent = '● LIVE'; status.style.color = '#00ffcc'; };
ws.onclose = () => { status.textContent = '○ OFFLINE'; status.style.color = '#ff5f56'; };
ws.onmessage = (e) => {
  let html = e.data
    .replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;')
    .replace(/\[([A-Z-]+-REDACTED)\]/g, '<span class="redacted">[$1]</span>')
    .replace(/═══ (.+?) ═══/g, '<span class="pane-header">═══ $1 ═══</span>');
  term.innerHTML = html;
};
</script>
</body>
</html>"#.to_string())
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(f4_terminal_page))
        .route("/ws", get(f2_ws_handler));

    let addr = "0.0.0.0:7681";
    eprintln!("worldview live on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
