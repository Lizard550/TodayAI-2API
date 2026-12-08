<div align="center">

<img width="100%" alt="header" src="https://capsule-render.vercel.app/api?type=waving&height=210&text=Today%20Bridge%20Bot&fontAlign=50&fontAlignY=36&fontSize=56&desc=OpenAI%20and%20Anthropic%20Compatible%20Gateway%20for%20Today%20AI&descAlign=50&descAlignY=58"/>

<img alt="typing" src="https://readme-typing-svg.demolab.com?font=Inter&size=18&duration=3000&pause=650&center=true&vCenter=true&width=900&lines=OpenAI+%2Fv1%2Fchat%2Fcompletions+%7C+Anthropic+%2Fv1%2Fmessages;Email+OTP+%7C+Google+OAuth+%7C+Cloudflare+Tunnel;Multi-Account+Pool+%7C+Round-Robin+%7C+Sticky;API+Key+Management+%7C+Quota+%7C+Rate+Limit;File+and+Image+Input+%7C+Markdown+Render+%7C+i18n"/>

<p>
  <img alt="rust" src="https://img.shields.io/badge/Rust-2021-f74c00?logo=rust&logoColor=white"/>
  <img alt="api" src="https://img.shields.io/badge/API-OpenAI%20%2B%20Anthropic-111111"/>
  <img alt="platform" src="https://img.shields.io/badge/Platform-Today%20AI-111111"/>
  <img alt="build" src="https://github.com/Yuurisan-N1/TodayAI-2API/actions/workflows/build.yml/badge.svg"/>
  <img alt="author" src="https://img.shields.io/badge/by-Yuurisandesu-111111"/>
</p>

<p>
  <b>Today Bridge</b> is a local OpenAI and Anthropic compatible HTTP gateway for Today AI.<br/>
  It holds a pool of Today AI accounts, exposes a local server on port 8787 that accepts <code>/v1/chat/completions</code> and <code>/v1/messages</code> in both OpenAI and Anthropic formats with streaming, file and image input, and token count. Access is gated by API keys with token quota, request quota, and per-minute rate limits. Every call is logged and viewable in the built-in admin web panel. A one-command Cloudflare tunnel publishes the bridge on a public HTTPS link with no account needed.<br/>
  Built and distributed by <b>Yuurisandesu</b>.
</p>

</div>

---

## Panel Preview

<div align="center">

<div id="slideshow" style="position:relative;max-width:900px;margin:0 auto;user-select:none;">

<div class="slide" style="display:block;text-align:center;">
<img src="image/image_2026-12-08_13-05-04.png" width="100%" alt="Keys tab"/>
<br/><sub><b>Keys</b> &nbsp; API key list with token and request usage meters</sub>
</div>

<div class="slide" style="display:none;text-align:center;">
<img src="image/image_2026-12-08_13-03-55.png" width="100%" alt="New API Key dialog"/>
<br/><sub><b>New API Key</b> &nbsp; Name, token quota, request quota, RPM, and reset window</sub>
</div>

<div class="slide" style="display:none;text-align:center;">
<img src="image/image_2026-12-08_13-03-23.png" width="100%" alt="Accounts tab"/>
<br/><sub><b>Accounts</b> &nbsp; Session pool with Google login and email code flow</sub>
</div>

<div class="slide" style="display:none;text-align:center;">
<img src="image/image_2026-12-08_13-02-59.png" width="100%" alt="Chat tab"/>
<br/><sub><b>Chat</b> &nbsp; Live test chat with model picker and streaming markdown render</sub>
</div>

<div class="slide" style="display:none;text-align:center;">
<img src="image/image_2026-12-08_13-01-02.png" width="100%" alt="Logs tab"/>
<br/><sub><b>Logs</b> &nbsp; Request log with live trail, time range filter, and status badges</sub>
</div>

<div class="slide" style="display:none;text-align:center;">
<img src="image/image_2026-12-08_13-00-42.png" width="100%" alt="Docs tab"/>
<br/><sub><b>Docs</b> &nbsp; Every route with a curl sample, copy button, and live run</sub>
</div>

<div class="slide" style="display:none;text-align:center;">
<img src="image/image_2026-12-08_13-00-24.png" width="100%" alt="Settings tab"/>
<br/><sub><b>Settings</b> &nbsp; Theme, interface language, pool state, model list, and endpoint reference</sub>
</div>

<br/>

<a onclick="moveSlide(-1)" style="cursor:pointer;display:inline-block;padding:8px 20px;margin:4px;background:#1f6feb;color:#fff;border-radius:6px;font-weight:bold;text-decoration:none;">&#8592; Prev</a>
&nbsp;
<span id="slide-counter" style="font-size:14px;">1 / 7</span>
&nbsp;
<a onclick="moveSlide(1)" style="cursor:pointer;display:inline-block;padding:8px 20px;margin:4px;background:#1f6feb;color:#fff;border-radius:6px;font-weight:bold;text-decoration:none;">Next &#8594;</a>

</div>

<script>
var idx = 0;
function moveSlide(n) {
  var slides = document.getElementsByClassName('slide');
  slides[idx].style.display = 'none';
  idx = (idx + n + slides.length) % slides.length;
  slides[idx].style.display = 'block';
  document.getElementById('slide-counter').textContent = (idx + 1) + ' / ' + slides.length;
}
</script>

</div>

---

## Table of Contents

- [Requirements](#requirements)
- [Installation](#installation)
- [Configuration](#configuration)
- [Adding Accounts](#adding-accounts)
- [Running the Bridge](#running-the-bridge)
- [Run Modes](#run-modes)
- [Cloudflare Tunnel](#cloudflare-tunnel)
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

**Windows:**

```cmd
run.bat build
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
| `settings.round_robin_accounts` | `false` | Rotate to the next account on every request when true |
| `settings.sticky_chats_per_account` | `0` | When greater than zero, the same account serves this many consecutive requests from the same client before rotating. Set to `0` to disable stickiness |
| `settings.session_reuse` | `true` | Reuse the existing Today AI conversation session across requests |
| `settings.round_robin_proxy` | `true` | Rotate proxies in round-robin order across requests |
| `settings.sticky_uses_per_proxy` | `1` | Number of consecutive requests a proxy serves before rotating |

> **Important:** Change `admin_key` to a long random string before running. Never expose `/admin` to a public network without it.

### Proxy (proxy.txt)

Fill `proxy.txt` with proxies, one per line (optional, leave empty to connect directly). Accounts are matched to proxies by position and the list wraps around:

```
http://user:pass@host:port
socks5://user:pass@host:port
```

---

## Adding Accounts

Accounts live in `data.txt`, one session per line. There are three ways to add an account.

### Method 1 Email OTP (CLI)

```bash
./run.sh login --email you@gmail.com
./run.sh login-poll --code 123456
```

### Method 2 Google OAuth (CLI)

```bash
./run.sh login --oauth
```

The bridge prints a Google login link. Open it in a browser, finish the consent screen, and copy the callback URL that starts with `today-connector://` from the address bar. Then:

```bash
./run.sh login-code "today-connector://auth/callback?code=abc123&state=xyz"
```

The bridge exchanges the code for a session and stores the refresh token. The token is refreshed automatically before it expires so no cookie needs to be copied again.

> The consent screen lands on a `today-connector://` page that the browser cannot open and shows an error. That is expected. Copy the callback URL from the address bar of that error page.

### Method 3 Pasted Cookie (CLI)

```bash
./run.sh login --cookie "__Secure-better-auth.session_token=THE_VALUE"
```

### Adding Accounts from the Panel

All three methods are also available from the **Accounts** tab in the admin web panel at `http://127.0.0.1:8787/admin` without touching the terminal.

---

## Running the Bridge

Make `run.sh` executable first (Linux / macOS):

```bash
chmod +x run.sh
```

**Linux / macOS:**

```bash
./run.sh run
```

**Windows:**

```cmd
run.bat run
```

For background mode (Linux / macOS):

```bash
./run.sh bg
tail -f bridge.log
```

For screen mode:

```bash
./run.sh screen
screen -r todaybridge
```

Press `Ctrl+C` once to stop the bridge cleanly when running in foreground.

> The bridge listens on `0.0.0.0`. On a host with a public address, start it with `TODAY_BIND=127.0.0.1` and let a reverse proxy publish only `/v1`, `/healthz`, and `/readyz`. Keep `/admin` on the private side.

---

## Run Modes

| Mode | Linux/macOS | Windows | Description |
|---|---|---|---|
| run | `./run.sh run` | `run.bat run` | Start the bridge in foreground |
| bg | `./run.sh bg` | | Background with log file |
| screen | `./run.sh screen` | | Detached screen session |
| login | `./run.sh login --email/--oauth/--cookie` | `run.bat login ...` | Add an account |
| login-poll | `./run.sh login-poll --code` | `run.bat login-poll ...` | Finish email OTP flow |
| login-code | `./run.sh login-code "<url>"` | `run.bat login-code ...` | Finish Google OAuth flow |
| probe | `./run.sh probe` | `run.bat probe` | Read account state without sending a chat |
| trace | `./run.sh trace "hello"` | `run.bat trace "hello"` | Send one real turn and print every poll step |
| tunnel | `./run.sh tunnel` | `run.bat tunnel` | Start a Cloudflare tunnel |
| status | `./run.sh status` | `run.bat status` | Show whether a tunnel is live |
| keys | `./run.sh keys ...` | `run.bat keys ...` | Manage API keys |
| stop | `./run.sh stop` | `run.bat stop` | Stop the background bridge |
| stop tunnel | `./run.sh stop tunnel` | `run.bat stop tunnel` | Stop the tunnel |
| build | `./run.sh build` | `run.bat build` | Build only |

---

## Cloudflare Tunnel

A one-command Cloudflare tunnel publishes the bridge on a public HTTPS link with no Cloudflare account needed.

```bash
./run.sh tunnel
```

**Windows:**

```cmd
run.bat tunnel
```

The bridge picks the right `cloudflared` build for the current OS and architecture (Windows, Linux, macOS, x86 or ARM), downloads it once into `bin/`, and starts it against the port from `config.json`. The printed link is ready for clients immediately:

```
https://soft-moon-light.trycloudflare.com/v1
```

The same link appears in the admin panel as long as the tunnel is running. Stop the tunnel anytime:

```bash
./run.sh stop tunnel
# or
./run.sh kill tunnel
```

**Check whether a tunnel is live:**

```bash
./run.sh status
```

Three outcomes are possible: a tunnel is live for the configured port and the link is printed; a tunnel is live for a different port with both ports shown; or no tunnel is live. Detection does not rely only on the state file if the process is still running but `database/tunnel.json` is gone, the binary finds it again from the running process and restores the state.

A second `./run.sh tunnel` call when one is already running just prints the existing link and stops without opening a second tunnel.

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

The secret is printed once at creation and shown only as a masked form afterwards. It looks like `sk-today-` followed by 48 characters. Copy it immediately.

### List, revoke, delete, top up, reset

```bash
./run.sh keys list
./run.sh keys revoke <id>
./run.sh keys delete <id>
./run.sh keys topup <id> --tokens 500K
./run.sh keys reset <id>
```

---

## Connecting a Client

```
Base URL (OpenAI)    : http://127.0.0.1:8787/v1
Base URL (Anthropic) : http://127.0.0.1:8787
API Key              : sk-today-...
Model                : today-auto (or any model id from /v1/models)
```

**OpenAI curl whole answer:**

```bash
curl http://127.0.0.1:8787/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer sk-today-yourkeyhere" \
  -d '{"model":"today-auto","messages":[{"role":"user","content":"Hello"}]}'
```

**OpenAI curl streaming:**

```bash
curl http://127.0.0.1:8787/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer sk-today-yourkeyhere" \
  -d '{"model":"today-auto","stream":true,"messages":[{"role":"user","content":"Hello"}]}'
```

**Anthropic curl whole answer:**

```bash
curl http://127.0.0.1:8787/v1/messages \
  -H "Content-Type: application/json" \
  -H "x-api-key: sk-today-yourkeyhere" \
  -d '{"model":"today-auto","max_tokens":1024,"messages":[{"role":"user","content":"Hello"}]}'
```

**Token count:**

```bash
curl http://127.0.0.1:8787/v1/messages/count_tokens \
  -H "Content-Type: application/json" \
  -H "x-api-key: sk-today-yourkeyhere" \
  -d '{"model":"today-auto","messages":[{"role":"user","content":"Hello"}]}'
```

**SDK setup:**

```bash
# OpenAI SDK
export OPENAI_BASE_URL=http://127.0.0.1:8787/v1
export OPENAI_API_KEY=sk-today-yourkeyhere

# Anthropic SDK
export ANTHROPIC_BASE_URL=http://127.0.0.1:8787
export ANTHROPIC_API_KEY=sk-today-yourkeyhere
```

The bridge works with any client that supports a custom base URL, including Open WebUI, SillyTavern, Chatbox, and both official SDKs.

### File and Image Input

The `/v1/chat/completions` and `/v1/messages` endpoints accept image and file attachments in the message content. Supported types are PNG, JPEG, WebP, GIF, PDF, plain text, and Markdown. Files can be passed as inline base64 data URLs or as remote HTTPS URLs. The file size limit is 20 MB per attachment. Files are uploaded to Today AI as part of the turn.

```bash
curl http://127.0.0.1:8787/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer sk-today-yourkeyhere" \
  -d '{
    "model": "today-auto",
    "messages": [{
      "role": "user",
      "content": [
        {"type": "text", "text": "What is in this image?"},
        {"type": "image_url", "image_url": {"url": "https://example.com/photo.jpg"}}
      ]
    }]
  }'
```

### Model selection

The model list comes from the account and is cached for five minutes. `today-auto` keeps whatever the account already has selected. Any other model name is matched against the account options and switched automatically. A name not in the list is not an error the turn runs on the account's current selection.

---

## Admin Web Panel

Open `http://127.0.0.1:8787/admin` in a browser and paste the value of `admin_key` from `config.json`. The panel supports seven interface languages: English, Bahasa Indonesia, Simplified Chinese, Traditional Chinese, Brazilian Portuguese, Japanese, and Korean. The theme can be switched between light and dark from the Settings tab.

### Keys tab

Create, revoke, top up, reset, and delete API keys. The top of the page shows the total tokens used, total requests, active key count, and the account plan read from Today AI. Each key card shows its masked secret, token and request usage meters, the rate limit, and the reset schedule. A search box filters by key name or id.

### Accounts tab

Shows every account in the pool with its masked label and ready state. Add a new account by pasting a session cookie directly, running the email code flow, or opening the Google OAuth link all from inside the panel without a terminal. Remove an account by clicking the delete icon next to it. The change takes effect immediately without a restart.

### Chat tab

A live chat interface that talks to the bridge the same way a client does, using the same accounts, the same models, and the same limits. Pick a model from the dropdown, attach a file with the paperclip button, and send. The answer streams in with Markdown rendering, code blocks with copy buttons, and a latency timer shown on each assistant message.

### Docs tab

Every route the bridge exposes, with a description, a curl sample pre-filled with the bridge origin and an API key field, a copy button, and a Run button that fires the request server-side and shows the real response in place. No external tool needed to test any endpoint.

### Logs tab

Shows the last thousand calls in memory, newest first. Each row shows the timestamp, key name, route, model, HTTP status badge (green for 200, red for 5xx), token count, latency in milliseconds, client IP, and user agent. A text filter box matches any field. Time range buttons jump to the last 24 hours, 3 days, 7 days, or 30 days. A custom date range picker covers any window. The Clear button empties the memory view only; `database/logs.jsonl` on disk is unaffected.

### Settings tab

Shows the admin key status, the bridge origin, the account count in the pool, the available models read from the account, the full endpoint list, and interface preferences. The Appearance toggle switches between light and dark. The Language dropdown switches the panel language immediately with no reload.

---

## Request Log

Every finished call is appended to `database/logs.jsonl` as one JSON object per line. The in-memory ring keeps the last thousand calls and the file on disk keeps everything. The file is capped at 24 MB and rotates to `logs.1.jsonl` when the cap is reached. Each log line contains:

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

---

## Health Endpoints

Both endpoints require no API key.

### GET /healthz

Returns 200 as long as the bridge process is running.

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

Returns 200 when at least one account is usable, and 503 when the pool is empty or all accounts are on cooldown. Point a container health check or load balancer here.

```json
{ "status": "empty", "accounts": 1, "usable": 0 }
```

---

## Running as Docker

```bash
docker compose up -d --build
```

The working directory is mounted as `/data` so `config.json`, `data.txt`, `keys.json`, and `requests.jsonl` stay on the host. The container health check uses `/healthz`.

---

## Features

### Dual Protocol
The bridge speaks both the OpenAI API shape (`/v1/chat/completions`) and the Anthropic API shape (`/v1/messages`) on the same port and the same key, with no extra setup per client.

### Streaming and Non-Streaming
Both `stream: true` and `stream: false` are supported on both endpoints. The OpenAI stream sends SSE chunks in delta format and closes with `[DONE]`. The Anthropic stream sends the full set of named events a Claude client expects. A failure inside a stream arrives as a final error frame so the client always gets a clean close.

### File and Image Input
Requests can carry images (PNG, JPEG, WebP, GIF), PDFs, plain text, and Markdown files alongside the message content. Files are accepted as base64 data URLs or as remote HTTPS URLs. The bridge downloads remote URLs and uploads all attachments to Today AI as part of the turn. The size limit is 20 MB per file.

### Token Count Endpoint
`POST /v1/messages/count_tokens` returns the estimated prompt token count without sending a turn. The estimate matches what quota accounting charges, so a client that pre-checks a prompt and the ledger always agree.

### Account Pool and Rotation
Any number of Today AI accounts can be in the pool. Accounts are distributed across requests using round-robin, sticky-per-client, or fixed routing. When an account receives a refusal from the upstream it is put on a short cooldown and the request is retried on the next usable account up to three times before an error is returned to the client.

### Three Login Methods
Accounts are added by email OTP, Google OAuth with PKCE, or a pasted session cookie. The Google OAuth refresh token is stored and renewed automatically before it expires so the session never needs to be re-entered.

### Token Cache with Early Refresh
Every account keeps a cached access token that is refreshed in the background before it expires so no request is delayed by a token renewal.

### Cloudflare Tunnel
A single command downloads and starts `cloudflared` for the current platform and publishes the bridge on a public HTTPS URL with no Cloudflare account. The URL appears in the panel while the tunnel is live. A second tunnel call never opens a duplicate.

### API Key Management
Every client key has a name, a token quota, a request quota, a per-minute rate limit, and a reset schedule. Quota resets automatically at the configured local time on a daily, weekly, or monthly cycle. A rejected request charges nothing.

### Admin Web Panel
The full admin panel is embedded in the binary and served at `/admin`. No separate server or build step needed. The panel covers keys, accounts, live chat, interactive API docs, request log, and settings. It supports seven languages and a light and dark theme.

### Interactive Docs
The Docs tab in the panel shows every route with a curl sample and a live Run button that fires the request server-side and shows the real response in place.

### Request Log
Every finished call is appended to `database/logs.jsonl`. The in-memory ring keeps the last thousand calls for the panel view. The file rotates at 24 MB. The log view supports text filters and time range filters.

### Trace Mode
Running `./run.sh trace "hello"` sends one real turn and prints what the upstream returned on every poll cycle, so a turn that never completes can be diagnosed without reading raw logs.

### CORS Support
CORS headers are set on every response so a browser-based client on a different origin can reach the bridge directly.

### Docker Support
The included `Dockerfile` and `docker-compose.yml` package the bridge for container deployment with the working directory mounted as a volume.

### Proxy Support
Proxies are loaded from `proxy.txt` and assigned to accounts by position. With `round_robin_proxy: true` proxies rotate across requests.

### Windows Support
`run.bat` covers all the same modes as `run.sh` for Windows users without a bash shell.

---

## File Structure

```text
TodayAI-2API/
├── .github/
│   └── workflows/
│       └── build.yml                    # CI: 3-platform matrix build (manual dispatch only)
├── assets/
│   ├── docs/
│   │   └── samples.json                 # Sample request catalogue for the Docs panel tab
│   ├── web/
│   │   ├── css/
│   │   │   ├── glass.css                # Glass-morphism component styles
│   │   │   ├── layout.css               # Page layout and responsive grid
│   │   │   ├── motion.css               # Animation and transition definitions
│   │   │   └── tokens.css               # Design tokens: colors, spacing, typography
│   │   ├── js/
│   │   │   ├── api.js                   # Admin API client: fetch wrappers for every admin route
│   │   │   ├── chat.js                  # Panel chat tab: message send, file attach, stream render
│   │   │   ├── components.js            # Reusable UI components: key card, log row, account row
│   │   │   ├── docs.js                  # Docs tab: sample catalogue browser and live runner
│   │   │   ├── i18n.js                  # Interface translations: English, Indonesian, Chinese, Portuguese, Japanese, Korean
│   │   │   ├── main.js                  # Panel bootstrap: tab router, auth gate, state init
│   │   │   ├── md.js                    # Markdown renderer for chat answers
│   │   │   ├── mock.js                  # Mock data for panel development and testing
│   │   │   ├── prefs.js                 # User preferences: theme and language persistence
│   │   │   └── store.js                 # Shared state store for the panel
│   │   └── index.html                   # Admin panel shell
│   ├── icon.ico                         # Windows binary icon
│   └── icon.png                         # App icon
├── bin/                                 # cloudflared binary landing directory (auto-created, gitignored)
├── database/                            # Runtime data: logs.jsonl, tunnel.json, tunnel.log (gitignored)
├── docs/
│   └── API.md                           # Full API reference for every route and shape
├── image/
│   ├── image_2026-12-08_13-00-24.png    # Panel screenshot: Settings tab
│   ├── image_2026-12-08_13-00-42.png    # Panel screenshot: Docs tab
│   ├── image_2026-12-08_13-01-02.png    # Panel screenshot: Logs tab
│   ├── image_2026-12-08_13-02-59.png    # Panel screenshot: Chat tab
│   ├── image_2026-12-08_13-03-23.png    # Panel screenshot: Accounts tab
│   ├── image_2026-12-08_13-03-55.png    # Panel screenshot: New API Key dialog
│   └── image_2026-12-08_13-05-04.png    # Panel screenshot: Keys tab
├── src/
│   ├── admin/
│   │   ├── api.rs                       # Admin REST API: key CRUD, topup, reset, accounts, login, logs
│   │   ├── chat.rs                      # Admin chat: forward a request to the bridge with the first key
│   │   ├── docs.rs                      # Admin docs: sample catalogue reader and live runner
│   │   ├── keys.rs                      # Key ledger: load, save, guard, quota check, RPM limit
│   │   ├── logs.rs                      # Request log: ring buffer, JSONL append, file rotation
│   │   ├── mod.rs
│   │   └── web.rs                       # Admin web panel: serve the embedded assets
│   ├── bridge/
│   │   ├── anthropic.rs                 # Anthropic shape parser and SSE event builder
│   │   ├── media.rs                     # Media parser: image and file extraction from request content
│   │   ├── mod.rs
│   │   ├── openai.rs                    # OpenAI shape parser and SSE chunk builder
│   │   ├── prompt.rs                    # Prompt assembler: system block, transcript, role mapping
│   │   ├── server.rs                    # HTTP server, route table, chat and model handlers, account picker
│   │   └── tests.rs                     # Integration tests for the bridge routes
│   ├── net/
│   │   ├── cloudflared.rs               # Cloudflare tunnel: binary download, start, stop, status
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
│   │   ├── chat.rs                      # Chat turn: send with files, poll, SSE collect, prefix diff, echo guard
│   │   ├── client.rs                    # Today AI HTTP client: token cache, session, get, post, put
│   │   ├── mod.rs
│   │   ├── oauth.rs                     # Google OAuth PKCE: authorize URL, code exchange, token refresh
│   │   └── pricing.rs                   # Pricing and model list: plan, options, model switch
│   ├── config.rs                        # Config loader and schema
│   └── main.rs                          # Entry point, CLI parser, mode dispatch, probe and trace runner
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
├── data.txt                             # Session cookies and OAuth tokens, one per line (gitignored)
├── keys.json                            # API key store (gitignored, auto-created)
├── proxy.txt                            # Proxy list (gitignored, optional)
├── README.md                            # This file
├── run.bat                              # Windows run helper: same modes as run.sh
└── run.sh                               # Run helper: build, run, bg, screen, stop, login, login-poll, login-code, probe, trace, tunnel, status, keys
```

---

## Disclaimer

This tool is built for educational and technical exploration purposes. Use it wisely and at your own responsibility.

---

<div align="center">
<img width="100%" alt="footer" src="https://capsule-render.vercel.app/api?type=waving&height=120&section=footer"/>
</div>