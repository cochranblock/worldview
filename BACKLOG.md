# worldview — Backlog

## P0 — Correctness (redactor bugs that can leak)

- [ ] **Refine Cloudflare-token regex.** `[A-Za-z0-9_-]{40}` is greedy and catches git SHAs, cargo hashes, UUIDs, base64 chunks. Replace with a prefix anchor or context-bound match.
- [ ] **Order matters.** Run specific patterns (AWS, GH, JWT) before the generic `[A-Za-z0-9_-]{40}` catch-all, otherwise the generic one eats the prefix and the specific label never fires.
- [ ] **IPv6 addresses.** Not scrubbed. Add `::1`, `fe80::/10`, full-form, compressed-form.
- [ ] **Hostname leak.** `tmux` pane headers and prompts often include the hostname (`kova-tunnel-god`, `kova-thick-beast`). Add a pattern.
- [ ] **Path leak.** `/Users/mcochran/...` reveals the operator handle. Scrub home-dir paths to `~`.
- [ ] **Bearer tokens.** `Authorization: Bearer eyJ...` — eyJ is caught but `Bearer <opaque>` is not.
- [ ] **Basic auth.** `https://user:pass@host` URLs not scrubbed.

## P1 — Feature

- [ ] **Redactor test suite.** `cargo test` with a corpus of known-bad lines. Every P0 bug gets a regression case.
- [ ] **Per-window filter.** Let the operator pick which tmux windows are public. Right now `.take(5)` is arbitrary.
- [ ] **Diff-only sends.** Only ship the changed region, not the full 5-pane blob every 3s.
- [ ] **Backpressure.** Switch from poll-loop to `tokio::sync::broadcast` fanout so N viewers don't cause N shell-outs.
- [ ] **Graceful tmux-missing.** If `kova-c2` session doesn't exist, show a banner, not an empty page.

## P2 — UX

- [ ] **Theme toggle.** Amber / green / cyan CRT. Cosmetic, but the whole point is the vibe.
- [ ] **Pane tab bar.** Click a window name to pin it full-width.
- [ ] **Redaction counter.** Show "scrubbed: 142 secrets" live — make the OPSEC visible.
- [ ] **Replay buffer.** Last 60s of scrubbed output on page load instead of blank.

## P3 — Ops

- [ ] **Systemd unit** for the gd node.
- [ ] **approuter route.** `worldview.cochranblock.org` → `127.0.0.1:7681`.
- [ ] **Rate limit** at approuter. One connection per IP, drop after 30min.
- [ ] **Size audit.** Target < 2 MB release binary. Strip, LTO, opt-level=z already set — verify with `ls -lh target/release/worldview`.

## P4 — Stretch

- [ ] **WASM scrubber.** Move regex to the browser so the server sends raw and the client scrubs — means even a compromised server can't leak (client-side paranoia mode, off by default).
- [ ] **Audit log.** Every redacted pattern gets hashed + timestamped so you can prove to a CTO which secrets the scrubber caught without showing them.
- [ ] **SSE fallback** for networks that kill WebSockets.

## Anti-backlog (explicitly not doing)

- Login / auth. This page is public by design.
- Database. Storage adds leak surface.
- JS framework. The `<script>` block stays ~10 lines.
- ANSI color parsing. Plain text is the safer surface.
