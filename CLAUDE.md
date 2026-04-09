# worldview — Claude Code Instructions

Live C2 terminal broadcast with real-time OPSEC redaction. Pure Rust. Zero JS framework.

## Identity

Project sibling to cochranblock / approuter / kova. Public-facing window into private infrastructure — the redacted terminal IS the marketing.

## What this crate does

`tmux capture-pane` → regex scrubber → WebSocket → browser. Visitors hit `worldview.cochranblock.org` and watch your C2 fleet operate live, with every secret replaced inline by `[*-REDACTED]` tags.

## Architecture

| Token | Function | Purpose |
|-------|----------|---------|
| f0 | `f0_redact` | Apply regex patterns to a line |
| f1 | `f1_capture_pane` | Shell out to `tmux capture-pane` |
| f2 | `f2_ws_handler` | Axum WS upgrade entry point |
| f3 | `f3_handle_socket` | Poll loop: capture → redact → send |
| f4 | `f4_terminal_page` | Inline HTML/CSS terminal UI |

Single file: `src/main.rs`. No module split until it earns one.

## Build & Run

```
cargo check -p worldview       # verify
cargo build -p worldview --release
./target/release/worldview     # binds 0.0.0.0:7681
```

Expose via cloudflared tunnel from the host tmux session runs on.

## Port

`7681` — keep clear of approuter (8080), cochranblock (8081), oakilydokily (3000), rogue-repo (3001).

## OPSEC Patterns

Scrubbed before bytes leave the process:
- IPv4 (`\b\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}\b`)
- AWS access keys (`AKIA...`)
- GitHub tokens (`ghp_`, `ghs_`, `github_pat_`)
- SSH private key headers
- JWT (`eyJ...`)
- Generic `api_key=`, `token=`, `secret=`, `password=`
- `.env` vars: `CF_TOKEN`, `GITHUB_TOKEN`, `RESEND_API_KEY`, `PORTFOLIO_MASTER_KEY`

The CF-token pattern (`[A-Za-z0-9_-]{40}`) is intentionally greedy and flagged for refinement — see BACKLOG.md.

## Operational Rules

- **No JS framework.** Inline HTML only. One `<script>` block for the WebSocket client, nothing else.
- **No plaintext secrets.** If the scrubber misses one, add a regex and a test — do not patch the content source.
- **Redact-first.** All content is considered hostile until it passes through `f0_redact`. Never bypass.
- **Session hardcoded** to `kova-c2`. If that changes, update f3.
- **Poll interval**: 3s. Do not drop below 1s without rate-limit thinking.

## Banned words

See global P12. Do not use: utilize, leverage, optimize, comprehensive, robust, seamlessly, scalable, paradigm, synergy, cutting-edge, streamline, empower.

## Testing the redactor

No test binary yet (see BACKLOG). For now:
```
echo "AKIAIOSFODNN7EXAMPLE api_key=hunter2 192.168.1.1" | \
  cargo run -q --example redact_smoke   # future
```

## Deployment

Target node: `gd` (kova-tunnel-god) — same host as approuter + cloudflared.
Use `d2d` / `d2dp` deploy aliases, not raw rsync.
