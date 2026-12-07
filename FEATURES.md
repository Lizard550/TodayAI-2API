# Features and roadmap

This file tracks what the bridge does today, what the closest projects in the
same space do, and what comes next. The comparison is honest on purpose: a
feature only counts as done when a test or a manual check backs it.

## Status

| Area | Feature | State |
| --- | --- | --- |
| Protocol | `POST /v1/chat/completions`, stream and whole | done |
| Protocol | `POST /v1/messages`, stream and whole | done |
| Protocol | `POST /v1/messages/count_tokens` | done |
| Protocol | `GET /v1/models` from the account | done |
| Protocol | real SSE with keep alive and prefix diffing | done |
| Protocol | usage counters from real text | done |
| Protocol | `POST /v1/responses` for Codex style clients | next |
| Protocol | tool calling, OpenAI tools and Anthropic tool_use | blocked upstream |
| Protocol | image blocks passed to the model | next |
| Accounts | pool from `data.txt`, round robin | done |
| Accounts | cooldown after a refusal, skip while cooling | done |
| Accounts | three attempts per turn with failover | done |
| Accounts | token cache with early refresh | done |
| Accounts | proxy per account | done |
| Accounts | email code login and Google OAuth | done |
| Accounts | add and remove from the panel, hot reload | done |
| Accounts | background health probe per account | next |
| Accounts | quota aware pick, prefer the account with room | next |
| Keys | `sk-today-` secret, mask after creation | done |
| Keys | token and request quota, reset window | done |
| Keys | per minute rate limit | done |
| Keys | top up, reset, revoke, delete | done |
| Keys | expiry date per key | next |
| Keys | model whitelist per key | next |
| Keys | source ip whitelist per key | next |
| Keys | spend history per key | next |
| Ops | panel embedded in the binary | done |
| Ops | request log view with filters | done |
| Ops | `requests.jsonl` append log | done |
| Ops | `/healthz` with identity and counters | done |
| Ops | `/readyz` with 503 on an empty pool | done |
| Ops | CORS for browser clients | done |
| Ops | Dockerfile and compose | done |
| Ops | usage dashboard with charts | next |
| Ops | export the log as a zip for a date range | next |
| Ops | release workflow with binaries and image | next |
| Ops | config edited from the panel | later |

## What similar gateways do

Read from public projects in this space, kept here so the gaps are not guesswork.
Only the patterns are listed.

Account handling seen in multi account gateways

- soft cooldown on 429 with exponential backoff, hard cooldown on a quota error
- in flight lease and a circuit breaker so a broken account stops taking traffic
- sticky routing per conversation so a multi turn chat stays on one account
- background keep alive and refresh so a session does not expire while idle
- quota aware pick, prefer the account with the most room

Keys seen in self hosted gateways

- child keys with an expiry date, a model whitelist and a source ip whitelist
- per key spend history and a per key rate limit
- a distinction between the owner key and keys handed to a client

Protocol work seen in adapters

- accepting `POST /v1/responses` next to chat completions, for Codex style clients
- system prompt modes: pass the client prompt through, append or replace
- scrubbing client fingerprint lines before the request leaves the gateway

Operations seen in mature gateways

- per request log line with time to first byte, token rate and account id
- usage dashboard with calls per hour, tokens per key and top models
- log export for a date range and log rotation
- a site status endpoint that a panel shows and a load balancer can poll

## Next in line

1. `/v1/responses` so Codex CLI works without a converter in front
2. key expiry, model whitelist and ip whitelist, the three fields people ask for first
3. background account probe with a per account state shown in the panel
4. usage dashboard: calls per hour, tokens per key, top models, error rate
5. log export as a zip for a date range, plus rotation of `requests.jsonl`
6. container image published from the manual build workflow, no tag triggered jobs

## Not planned

- batch account signup or resale helpers
- decrypting or re packing the app
- executing app side tools from the bridge, the phone owns them
