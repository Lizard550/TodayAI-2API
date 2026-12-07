<div align="center">

<img width="100%" alt="header" src="https://capsule-render.vercel.app/api?type=waving&height=210&text=Today%20Bridge%20Bot&fontAlign=50&fontAlignY=36&fontSize=56&desc=OpenAI%20and%20Anthropic%20Compatible%20Gateway%20for%20Today%20AI&descAlign=50&descAlignY=58"/>

<img alt="typing" src="https://readme-typing-svg.demolab.com?font=Inter&size=18&duration=3000&pause=650&center=true&vCenter=true&width=900&lines=OpenAI+%2Fv1%2Fchat%2Fcompletions+and+Anthropic+%2Fv1%2Fmessages;Email+OTP+Login+%7C+Google+OAuth+%7C+Cookie;Multi-Account+Pool+%7C+Round-Robin+%7C+Sticky;API+Key+Management+%7C+Quota+%7C+Rate+Limit;Request+Log+%7C+Admin+Web+Panel+%7C+Docker"/>

<p>
  <img alt="rust" src="https://img.shields.io/badge/Rust-2021-f74c00?logo=rust&logoColor=white"/>
  <img alt="api" src="https://img.shields.io/badge/API-OpenAI%20%2B%20Anthropic-111111"/>
  <img alt="platform" src="https://img.shields.io/badge/Platform-Today%20AI-111111"/>
  <img alt="build" src="https://github.com/Yuurisan-N1/TodayAI-2API/actions/workflows/build.yml/badge.svg"/>
  <img alt="author" src="https://img.shields.io/badge/by-Yuurisandesu-111111"/>
</p>

<p>
  <b>Today Bridge</b> is a local OpenAI and Anthropic compatible HTTP gateway for Today AI.<br/>
  It holds a pool of Today AI accounts logged in by email OTP, Google OAuth, or a pasted cookie, and exposes a local HTTP server on port 8787 that accepts <code>/v1/chat/completions</code> and <code>/v1/messages</code> in both OpenAI and Anthropic formats with streaming and non-streaming support. Access is gated by API keys stored in <code>keys.json</code>, each with its own token quota, request quota, and per-minute rate limit. Every finished call is logged to <code>requests.jsonl</code> and viewable in the built-in admin web panel.<br/>
  Built and distributed by <b>Yuurisandesu</b>.
</p>

</div>

---

## Table of Contents

- [Requirements](#requirements)
- [Installation](#installation)
- [Configuration](#configuration)
- [Adding Accounts](#adding-accounts)
- [Running the Bridge](#running-the-bridge)
- [Run Modes](#run-modes)
- [Managing API Keys](#managing-api-keys)
- [Connecting a Client](#connecting-a-client)
- [Admin Web Panel](#admin-web-panel)
- [Request Log](#request-log)
- [Health Endpoints](#health-endpoints)
- [Running as Docker](#running-as-docker)
- [Features](#features)
- [File Structure](#file-structure)
- [Disclaimer](#disclaimer)

---

## Requirements

- Rust stable toolchain (install from [rustup.rs](https://rustup.rs))
- Git

---

## Installation

### Install Rust

**Linux / macOS:**

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

Verify:

```bash
rustc --version
```

**Windows:**

Download and run the installer from https://rustup.rs, then reopen the terminal and verify:

```cmd
rustc --version
```

**Termux (Android):**

```bash
pkg update && pkg install proot-distro
proot-distro install ubuntu
proot-distro login ubuntu
```

Then inside Ubuntu:

```bash
apt update && apt install -y curl git build-essential pkg-config libssl-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

---

### Clone and Build

**Clone the repository:**

```bash
git clone https://github.com/Yuurisan-N1/TodayAI-2API.git
cd TodayAI-2API
```

**Build the release binary:**

```bash
./run.sh build
```

---

## Configuration

The bridge reads `config.json` on startup. If the file is missing it is created automatically with the defaults below.

```json
{
  "settings": {
    "sleep_seconds": 3600,
    "round_robin_accounts": false,
    "sticky_chats_per_account": 0,
    "session_reuse": true,
    "round_robin_proxy": true,
    "sticky_uses_per_proxy": 1
  },
  "bridge": {
    "port": 8787
  },
  "admin_key": "put-a-long-random-string-here"
}
```

| Key | Default | Description |
|---|---|---|
| `bridge.port` | `8787` | Port the bridge listens on |
| `admin_key` | required | Secret for the admin API and web panel. Leave empty and the bridge refuses to start |
| `settings.round_robin_accounts` | `false` | Rotate to the next account on every request when true. When false the bridge always picks the first usable account |
| `settings.sticky_chats_per_account` | `0` | When greater than zero, the same account serves this many consecutive requests from the same client before rotating. Set to `0` to disable stickiness |
| `settings.session_reuse` | `true` | Reuse the existing Today AI conversation session across requests. When false a new session is created for every request |
| `settings.round_robin_proxy` | `true` | Rotate proxies in round-robin order across requests |
| `settings.sticky_uses_per_proxy` | `1` | Number of consecutive requests a proxy serves before rotating to the next one |

> **Important:** Change `admin_key` to a long random string before running. The panel at `/admin` and every `/admin/...` route is protected by this key. Never expose the panel to a public network without it.

### Proxy (proxy.txt)

Fill `proxy.txt` with proxies, one per line (optional, leave empty to connect directly). Accounts are matched to proxies by position and the list wraps around:

```
http://user:pass@host:port
socks5://user:pass@host:port
```

---

## Adding Accounts

Accounts live in `data.txt`, one session cookie per line. The file is gitignored and must never be committed. There are three ways to add an account.

### Method 1 Email OTP (CLI)

**Step 1 Send the code to the inbox:**

```bash
./run.sh login --email you@gmail.com
```

**Step 2 Submit the code from the email:**

```bash
./run.sh login-poll --code 123456
```

The session cookie is appended to `data.txt` automatically and the account joins the pool on the next start.

### Method 2 Google OAuth (CLI)

```bash
./run.sh login --oauth
```

The bridge prints a Google login link. Open it in a browser and finish the Google consent screen. The browser lands on a callback URL that starts with `today-connector://`. Copy that full URL and paste it back:

```bash
./run.sh login --code "today-connector://auth/callback?code=abc123&state=xyz"
```

The bridge exchanges the code for a session, stores the refresh token, and appends it to `data.txt`. The token is refreshed automatically before it expires so no cookie needs to be copied again.

### Method 3 Pasted Cookie (CLI)

If a browser is not available on the bridge host, sign in through Telegram Web, open DevTools, go to the Application tab under Cookies, and copy the value of `__Secure-better-auth.session_token`. Then:

```bash
./run.sh login --cookie "__Secure-better-auth.session_token=THE_VALUE"
```

### Adding Accounts from the Panel

All three methods above are also available from the **Accounts** tab in the admin web panel at `/admin`, without touching the terminal.

---

## Running the Bridge

Make `run.sh` executable first (Linux / macOS):

```bash
chmod +x run.sh
```

Then choose a mode:

```bash
./run.sh run          # build if needed and start the bridge in foreground
./run.sh bg           # build if needed and run in background, logs to bridge.log
./run.sh screen       # build if needed and run in a detached screen session
./run.sh stop         # stop the background or screen session
./run.sh login        # add an account via email OTP or Google OAuth
./run.sh login-poll   # finish the email OTP flow
./run.sh probe        # read account state without sending a chat message
./run.sh keys         # manage API keys from the CLI
./run.sh build        # build only, do not run
```

For background mode, tail the log anytime:

```bash
tail -f bridge.log
```

For screen mode, attach anytime:

```bash
screen -r todaybridge
```

Press `Ctrl+C` once to stop the bridge cleanly when running in foreground.

> The bridge listens on `0.0.0.0` so a container can reach it. On a host with a public address, start it with `TODAY_BIND=127.0.0.1` and let a reverse proxy publish only `/v1`, `/healthz`, and `/readyz`. Keep `/admin` and all `/admin/...` routes on the private side.

### Manual run

```bash
# Linux / macOS
./target/release/todaybridge-bot run

# Windows
.\target\release\todaybridge-bot.exe run
```

---

## Run Modes

| Mode | Command | Description |
|---|---|---|
| run | `./run.sh run` | Start the bridge in foreground |
| bg | `./run.sh bg` | Start the bridge in background with log file |
| screen | `./run.sh screen` | Start the bridge in a detached screen session |
| login | `./run.sh login --email / --oauth / --cookie` | Add an account |
| login-poll | `./run.sh login-poll --code` | Finish the email OTP flow |
| probe | `./run.sh probe` | Read account state without sending a chat message |
| keys | `./run.sh keys add / list / revoke / delete / topup / reset` | Manage API keys |
| stop | `./run.sh stop` | Stop background or screen session |
| build | `./run.sh build` | Build only |

---

## Managing API Keys

API keys are stored in `keys.json` and managed through the CLI or the admin panel.

### Create a key

```bash
./run.sh keys add main
./run.sh keys add client-two --tokens 2M --requests 500 --rpm 60 --reset daily
```

| Flag | Default | Description |
|---|---|---|
| `--tokens` | unlimited | Token quota. Accepts plain numbers or suffixes: `250K`, `3M`, `1B` |
| `--requests` | unlimited | Request quota |
| `--rpm` | 0 (unlimited) | Per-minute request rate limit |
| `--reset` | none | Quota reset cycle: `none`, `daily`, `weekly`, or `monthly` |

The secret is printed once at creation and shown only as a masked form afterwards. Copy it immediately. It looks like `sk-today-` followed by 48 characters.

### List, revoke, delete, top up, and reset

```bash
./run.sh keys list
./run.sh keys revoke <id>
./run.sh keys delete <id>
./run.sh keys topup <id> --tokens 500K
./run.sh keys reset <id>
```

Revoking a key stops it from being accepted without deleting it from `keys.json`. Topping up adds to the remaining token allowance. Resetting clears the used counters without changing the quota limit.

---

## Connecting a Client

Point any OpenAI or Anthropic compatible client at the bridge.

```
Base URL (OpenAI) : http://127.0.0.1:8787/v1
Base URL (Anthropic) : http://127.0.0.1:8787
API Key : sk-today-...
Model : today-auto (or any model id from /v1/models)
```

**OpenAI curl whole answer:**

```bash
curl http://127.0.0.1:8787/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer sk-today-yourkeyhere" \
  -d '{
    "model": "today-auto",
    "messages": [{"role": "user", "content": "Hello"}]
  }'
```

**OpenAI curl streaming:**

```bash
curl http://127.0.0.1:8787/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer sk-today-yourkeyhere" \
  -d '{
    "model": "today-auto",
    "stream": true,
    "messages": [{"role": "user", "content": "Hello"}]
  }'
```

**Anthropic curl whole answer:**

```bash
curl http://127.0.0.1:8787/v1/messages \
  -H "Content-Type: application/json" \
  -H "x-api-key: sk-today-yourkeyhere" \
  -d '{
    "model": "today-auto",
    "max_tokens": 1024,
    "messages": [{"role": "user", "content": "Hello"}]
  }'
```

**Token count:**

```bash
curl http://127.0.0.1:8787/v1/messages/count_tokens \
  -H "Content-Type: application/json" \
  -H "x-api-key: sk-today-yourkeyhere" \
  -d '{
    "model": "today-auto",
    "messages": [{"role": "user", "content": "Hello"}]
  }'
```

**Environment variable setup (OpenAI SDK):**

```bash
export OPENAI_BASE_URL=http://127.0.0.1:8787/v1
export OPENAI_API_KEY=sk-today-yourkeyhere
```

**Environment variable setup (Anthropic SDK):**

```bash
export ANTHROPIC_BASE_URL=http://127.0.0.1:8787
export ANTHROPIC_API_KEY=sk-today-yourkeyhere
```

The bridge works with any client that accepts a custom base URL, including Open WebUI, SillyTavern, Chatbox, and the Anthropic and OpenAI SDKs.

### Model selection

The model list comes from the account itself and is cached for five minutes. `today-auto` keeps whatever model the account already has selected. Any other model name is matched against the account options before the turn starts and switched automatically. A name that is not in the list is not an error the turn runs on the account's current selection instead.

The panel chat and the probe command both show the available models for the first account in the pool.

### What is not supported

Tool calling in either shape is not supported because the Today AI app runs tools on the phone side, not the server side. Image input is accepted but the image part is replaced with a text marker before the turn is sent. Files, audio, and video are not supported.

---

## Admin Web Panel

Open `http://127.0.0.1:8787/admin` in a browser and paste the value of `admin_key` from `config.json`. The key is kept only for the current browser tab session.

The panel has four sections:

### Keys tab

Create, revoke, top up, reset counters, and delete API keys. The secret is shown once at creation and masked on every later view. The used token and request count, the remaining quota, and the reset schedule are shown per key.

### Accounts tab

Shows every account in the pool with its masked label and usable state. Add a new account by pasting a session cookie directly, or run the email OTP flow or the Google OAuth flow from the panel without touching the terminal. Remove an account by its index the removal takes effect on the next request without a restart.

### Logs tab

Shows the last thousand calls held in memory, newest first. Each row carries the request id, timestamp, key name, route, model, HTTP status, token count, latency in milliseconds, client IP, user agent, streaming mode, and the masked account label that served the request. A filter box matches any of those fields. A range picker filters by time window: last 24 hours, 3 days, 7 days, 30 days, or all. The clear button empties the memory view only; `requests.jsonl` on disk is not affected.

### Settings tab

Shows a live snapshot of the bridge state: account count, usable account count, key count, active key count, available models, the account plan, the bridge version, uptime in seconds, and the total request count since start. Also lists every endpoint the bridge exposes.

---

## Request Log

Every finished call is appended to `database/logs.jsonl` as one JSON object per line. The in-memory view keeps the last thousand calls and the file on disk keeps everything. The file is capped at 24 MB and rotates to `logs.1.jsonl` when the cap is reached. Each log line contains:

| Field | Description |
|---|---|
| `id` | Short request identifier |
| `at` | Unix timestamp |
| `key` | Key name |
| `route` | Endpoint path |
| `model` | Model id |
| `status` | HTTP status code |
| `tokens` | Total token estimate for the turn |
| `ms` | Latency from request to last byte |
| `ip` | Client IP address |
| `ua` | Client user agent |
| `mode` | `stream` or `json` |
| `account` | Masked account label that served the request |

The panel log view and the `/admin/logs` API both support the same filters. Rotate or trim `requests.jsonl` manually when disk space matters.

---

## Health Endpoints

Both endpoints require no API key and are safe to expose to a load balancer or container orchestrator.

### GET /healthz

Returns 200 with a JSON payload as long as the bridge process is running, regardless of whether any account can serve.

```json
{
  "status": "ok",
  "service": "todaybridge",
  "version": "1.29.1",
  "uptime": 1284,
  "accounts": 2,
  "usable": 1,
  "requests": 37
}
```

### GET /readyz

Returns 200 when at least one account is usable, and 503 when the pool is empty or every account is on cooldown.

```json
{ "status": "empty", "accounts": 1, "usable": 0 }
```

Point a container health check or a load balancer at `/readyz`, not at `/healthz`, so traffic is only sent when the bridge can actually serve a request.

---

## Running as Docker

A Dockerfile and a compose file are included. The working directory is mounted as `/data` so `config.json`, `data.txt`, `keys.json`, and `requests.jsonl` stay on the host.

```bash
docker compose up -d --build
```

The container health check uses `/healthz`. Adjust the port mapping in `docker-compose.yml` to change the host port. The bridge binds to `0.0.0.0` inside the container, so only the exposed port needs to be controlled.

---

## Features

### Dual Protocol Support
The bridge speaks both the OpenAI API shape (`/v1/chat/completions`) and the Anthropic API shape (`/v1/messages`) on the same port and the same key. Any client that supports a custom base URL works without modification.

### Streaming and Non-Streaming
Both `stream: true` and `stream: false` are supported on both endpoints. The OpenAI stream sends SSE chunks in delta format and closes with `[DONE]`. The Anthropic stream sends the full set of named events a Claude client expects: `message_start`, `content_block_start`, `content_block_delta`, `content_block_stop`, `message_delta`, and `message_stop`. A failure inside a stream arrives as a final error frame before `[DONE]` so the client always gets a clean close.

### Token Count Endpoint
`POST /v1/messages/count_tokens` accepts the same body as `/v1/messages` and returns the estimated prompt token count without sending a turn. The estimate is the same one used for quota accounting, so a client that pre-checks a prompt and the ledger always agree.

### Account Pool and Rotation
Any number of Today AI accounts can be in the pool. The bridge picks an account for each request following the rotation mode set in `config.json`. With `round_robin_accounts: true` the accounts rotate on every request. With `sticky_chats_per_account` set to a number greater than zero, the same account serves that many consecutive requests from the same client before rotating, so a multi-turn conversation stays on one account. When an account receives a refusal from the upstream it is put on a short cooldown and skipped while cooling; the request is retried on the next usable account up to three times before an error is returned to the client.

### Three Login Methods
Accounts are added by email OTP, Google OAuth with PKCE, or a pasted session cookie. The email OTP flow sends a code to the inbox and the bridge verifies it and stores the cookie. The Google OAuth flow generates a PKCE challenge, prints a consent link, and exchanges the callback code for an access token and a refresh token stored in `data.txt`. The refresh token is used automatically before the access token expires so the Google OAuth session never needs to be re-entered. All three flows are available from the CLI and from the admin panel without a restart.

### Token Cache with Early Refresh
Every account keeps a cached access token. The token is refreshed in the background before it expires so no request is delayed by a token renewal.

### Session Reuse
With `session_reuse: true` the bridge reuses the existing Today AI conversation session across requests, which avoids the overhead of creating a new session for every call. With `session_reuse: false` a fresh session is created per request.

### API Key Management
Access to every client route is gated by API keys stored in `keys.json`. Each key has a name, a status, a token quota, a request quota, a per-minute rate limit, and a reset schedule. Token quota accepts plain numbers or suffix notation (`250K`, `3M`, `1B`). The reset schedule clears the used counters automatically at the configured local time on the daily, weekly, or monthly cycle. A rejected request charges nothing against the quota.

### Quota Accounting
Every finished turn charges the key a token estimate computed as one token per four characters, minimum one. Streamed turns charge on completion or on timeout with the text received so far. The same estimate is used for `count_tokens` so quotas and pre-checks always agree.

### Request Log
Every finished call is appended to `database/logs.jsonl`. The in-memory ring keeps the last thousand calls for the panel view. The file is capped at 24 MB and rotates automatically. The panel log view supports text filters and time range filters.

### Admin Web Panel
A full admin panel is embedded in the binary and served at `/admin`. It needs no separate server or build step. The panel covers key management, account management, the request log view, and a live settings snapshot. The panel chat tab lets the operator send a test message directly from the browser using the first active key, so a request can be verified without a separate curl call.

### CORS Support
CORS headers are set on every response so a browser-based client running on a different origin can reach the bridge directly.

### Health and Readiness
`/healthz` and `/readyz` require no key. `/readyz` returns 503 when no account can serve, which is what a container health check or a load balancer should watch.

### Docker Support
The included `Dockerfile` and `docker-compose.yml` package the bridge for container deployment. The working directory is mounted as a volume so all runtime files stay on the host. The container health check uses `/healthz`.

### Probe Mode
Probe reads the account state, refreshes the API token, reads the profile and the plan, and lists the available models for each account without sending any chat message.

### Proxy Support
Proxies are loaded from `proxy.txt` and assigned to accounts by position. With `round_robin_proxy: true` proxies rotate across requests. Running without proxies is fully supported.

---

## File Structure

```text
TodayAI-2API/
├── .github/
│   └── workflows/
│       └── build.yml                    # CI: 3-platform matrix build (manual dispatch only)
├── assets/
│   ├── docs/
│   │   └── samples.json                 # Sample request catalogue for the docs panel tab
│   ├── web/
│   │   ├── css/
│   │   │   ├── glass.css                # Glass-morphism component styles
│   │   │   ├── layout.css               # Page layout and responsive grid
│   │   │   ├── motion.css               # Animation and transition definitions
│   │   │   └── tokens.css               # Design tokens: colors, spacing, typography
│   │   ├── js/
│   │   │   ├── api.js                   # Admin API client: fetch wrappers for every admin route
│   │   │   ├── chat.js                  # Panel chat tab: message send and stream render
│   │   │   ├── components.js            # Reusable UI components: key card, log row, account row
│   │   │   ├── docs.js                  # Docs tab: sample catalogue browser and runner
│   │   │   ├── main.js                  # Panel bootstrap: tab router, auth gate, state init
│   │   │   └── store.js                 # Shared state store for the panel
│   │   └── index.html                   # Admin panel shell
│   ├── icon.ico                         # Windows binary icon
│   └── icon.png                         # App icon
├── docs/
│   └── API.md                           # Full API reference for every route and shape
├── src/
│   ├── admin/
│   │   ├── api.rs                       # Admin REST API: key CRUD, topup, reset, accounts, login, logs
│   │   ├── chat.rs                      # Admin chat: forward a request to the bridge with the first key
│   │   ├── docs.rs                      # Admin docs: sample catalogue reader and runner
│   │   ├── keys.rs                      # Key ledger: load, save, guard, quota check, RPM limit
│   │   ├── logs.rs                      # Request log: ring buffer, JSONL append, file rotation
│   │   ├── mod.rs
│   │   └── web.rs                       # Admin web panel: serve the embedded assets
│   ├── bridge/
│   │   ├── anthropic.rs                 # Anthropic shape parser and SSE event builder
│   │   ├── mod.rs
│   │   ├── openai.rs                    # OpenAI shape parser and SSE chunk builder
│   │   ├── prompt.rs                    # Prompt assembler: system block, transcript, role mapping
│   │   ├── server.rs                    # HTTP server, route table, chat and model handlers, account picker
│   │   └── tests.rs                     # Integration tests for the bridge routes
│   ├── net/
│   │   ├── mod.rs
│   │   └── proxy.rs                     # Proxy loader, picker, and masked display
│   ├── support/
│   │   ├── banner.rs                    # ASCII banner and terminal title
│   │   ├── consts.rs                    # File name constants
│   │   ├── error.rs                     # Error types and result alias
│   │   ├── hash.rs                      # Base64-URL encoder and PKCE challenge builder for Google OAuth
│   │   ├── log/
│   │   │   ├── format.rs                # Colored log helpers and secret masker
│   │   │   ├── init.rs                  # Signal handler setup
│   │   │   └── mod.rs
│   │   └── mod.rs
│   ├── today/
│   │   ├── auth.rs                      # Email OTP send and verify, social login link, cookie login
│   │   ├── chat.rs                      # Chat turn: send, poll, SSE collect, prefix diff, echo guard
│   │   ├── client.rs                    # Today AI HTTP client: token cache, session, get, post, put
│   │   ├── mod.rs
│   │   ├── oauth.rs                     # Google OAuth PKCE: authorize URL, code exchange, token refresh
│   │   └── pricing.rs                   # Pricing and model list: plan, options, model switch
│   ├── config.rs                        # Config loader and schema
│   └── main.rs                          # Entry point, CLI parser, mode dispatch, probe runner
├── upstream/
│   └── UPSTREAM.md                      # Login flow, token lifecycle, chat turn, failure map
├── .dockerignore
├── .gitignore
├── build.rs                             # Build script: embeds web assets and icon into the binary
├── Cargo.lock
├── Cargo.toml                           # Project manifest and dependencies
├── config.json                          # Port, rotation settings, and admin key
├── docker-compose.yml                   # Compose file: mounts working directory, health check
├── Dockerfile                           # Container image
├── FEATURES.md                          # Feature status table, roadmap, and comparison notes
├── HOWTO.txt                            # Quick start guide
├── LICENSE                              # GNU AGPL v3.0
├── Makefile                             # make targets: build, release, run, start, clean, size
├── SECURITY.md                          # Deployment security notes
├── data.txt                             # Session cookies, one per line (gitignored, auto-updated)
├── keys.json                            # API key store (gitignored, auto-created)
├── proxy.txt                            # Proxy list (gitignored, optional)
├── README.md                            # This file
└── run.sh                               # Run helper: build, run, bg, screen, stop, login, login-poll, probe, keys
```

---

## Disclaimer

This tool is built for educational and technical exploration purposes. Use it wisely and at your own responsibility.

---

<div align="center">
<img width="100%" alt="footer" src="https://capsule-render.vercel.app/api?type=waving&height=120&section=footer"/>
</div>