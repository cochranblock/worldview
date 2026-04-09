# worldview

**Live C2 terminal broadcast with real-time OPSEC redaction.** Pure Rust. Zero JS framework.

> The redacted terminal IS the marketing. A CTO clicks your LinkedIn link and watches your bare-metal infrastructure operate live — with every secret scrubbed inline, in real time, by a regex engine they can see the source of.

## What it does

`worldview` streams your private `tmux` C2 session to a public web page. Before a single byte reaches the browser, it passes through a regex scrubber that replaces IPs, API keys, tokens, private keys, and environment secrets with tagged `[*-REDACTED]` placeholders.

Visitors see real commands, real output, real infrastructure — with zero leakage.

## Architecture

```
┌──────────────┐   capture-pane   ┌──────────────┐   WebSocket   ┌─────────┐
│  tmux kova-c2│ ───────────────► │   worldview  │ ────────────► │ browser │
│  (operator)  │                  │ (regex scrub)│               │ (public)│
└──────────────┘                  └──────────────┘               └─────────┘
                                          ▲
                                   Cloudflare Tunnel
                                  worldview.cochranblock.org
```

Single binary. Single file. Single port (`7681`).

## OPSEC patterns scrubbed

| Pattern | Replacement |
|---------|-------------|
| IPv4 (`192.168.1.1`) | `[IP-REDACTED]` |
| AWS access keys (`AKIA...`) | `[AWS-KEY-REDACTED]` |
| GitHub tokens (`ghp_`, `ghs_`, `github_pat_`) | `[GH-TOKEN-REDACTED]` / `[GH-PAT-REDACTED]` |
| JWT (`eyJ...`) | `[JWT-REDACTED]` |
| SSH private key headers | `[PRIVATE-KEY-REDACTED]` |
| Generic `api_key=`, `token=`, `secret=`, `password=` | `key=[REDACTED]` |
| `.env` values (`CF_TOKEN`, `GITHUB_TOKEN`, `RESEND_API_KEY`, `PORTFOLIO_MASTER_KEY`) | `NAME=[REDACTED]` |
| Cloudflare tokens (40-char base64) | `[CF-TOKEN-REDACTED]` *(greedy — see BACKLOG.md)* |

All replacement happens server-side in `f0_redact`. The browser never receives the raw bytes.

## The terminal UI

Inline HTML, inline CSS, ten lines of WebSocket client. No React, no Tailwind, no bundler. The page is shipped as one Rust string literal and weighs less than 2 KB over the wire.

```
◇ WORLDVIEW                                                  ● LIVE

═══ cochranblock ═══
$ cargo run -p cochranblock --release
   Compiling cochranblock v0.1.0
   Finished `release` profile [optimized] in 2m 14s
     Running `target/release/cochranblock`
cochranblock live on [IP-REDACTED]:8081

═══ approuter ═══
$ export CF_TOKEN=[REDACTED]
$ cloudflared tunnel run
INF Connection established host=[REDACTED]
```

Redactions are highlighted in amber. Pane headers are highlighted in violet. The status dot flips to `○ OFFLINE` on disconnect.

## Usage

```bash
cargo build --release
./target/release/worldview          # binds 0.0.0.0:7681

# then, on the same host:
cloudflared tunnel --url http://localhost:7681
# or route via approuter → worldview.cochranblock.org
```

Requires a running `tmux` session named `kova-c2`. Poll interval is 3s. The WebSocket only pushes when output actually changes.

## Build

```bash
cargo check                # sanity
cargo build --release      # opt-level=z, LTO, strip, panic=abort
ls -lh target/release/worldview
```

Target size: under 2 MB.

## Files

- `src/main.rs` — everything. Redactor, WebSocket handler, HTML page, `tokio::main`.
- `Cargo.toml` — `axum`, `tokio`, `regex`, `tower-http`, `serde`.
- `CLAUDE.md` — Claude Code operational notes.
- `BACKLOG.md` — known gaps in the redactor + roadmap.

## Known limits

The current redactor is v0. The Cloudflare-token regex is greedy, IPv6 is not caught, hostnames leak through tmux prompts, and `/Users/...` paths reveal the operator handle. See [`BACKLOG.md`](./BACKLOG.md) for the full list and priority.

Until those ship: **do not put this on the open internet in front of a live production session.** Use it with a filtered tmux window that only shows sanitized output.

## License

[Unlicense](./UNLICENSE) — public domain. cochranblock.org

Contributors: GotEmCoach, KOVA, Claude Opus 4.6, Google Gemini Pro 3.
