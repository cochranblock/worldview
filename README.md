# worldview

Live C2 terminal broadcast with real-time OPSEC redaction. Pure Rust.

## What it does

Streams your tmux C2 panes to the web. A regex engine scrubs secrets in real-time before they reach the browser. IP addresses, API keys, tokens, private keys — all replaced with `[REDACTED]`.

The redacted terminal IS the marketing. A CTO clicks your LinkedIn link and watches your bare-metal infrastructure operate live, with military-grade OPSEC scrubbing visible in real-time.

## Architecture

```
tmux pane → worldview (Rust regex scrubber) → WebSocket → browser
                                                  ↑
                                          Cloudflare Tunnel
```

## OPSEC Patterns Scrubbed

- IPv4/IPv6 addresses
- AWS access keys (AKIA...)
- GitHub tokens (ghp_, github_pat_)
- Cloudflare tokens
- JWT tokens (eyJ...)
- SSH private keys
- .env values (CF_TOKEN, GITHUB_TOKEN, etc.)
- Generic API keys/secrets/passwords

## Usage

```
worldview                    # start on port 7681
# then: cloudflared tunnel --url http://localhost:7681
# visitors see: worldview.cochranblock.org
```

## Size

Target: under 2 MB.

## License

Unlicense — public domain. cochranblock.org
