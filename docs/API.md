# API reference

Everything the bridge answers, on one port. Client routes speak OpenAI and
Anthropic shapes. Admin routes speak a small json shape of their own.

Base url in the examples: `http://127.0.0.1:8787`

## Authentication

Client routes accept either header:

```
Authorization: Bearer sk-today-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
x-api-key: sk-today-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
```

Admin routes take a different secret that never matches a client key:

```
X-Admin-Key: the value of admin_key in config.json
```

`/healthz`, `/readyz` and `/admin` need no key. Every other route does.

## Errors

Client routes answer with the OpenAI error envelope:

```json
{ "error": { "type": "invalid_request_error", "message": "the request carries no api key" } }
```

| status | when | type |
| --- | --- | --- |
| 400 | the body is not parseable or carries no message | `invalid_request_error` |
| 401 | no key, unknown key, revoked key | `invalid_request_error` |
| 429 | the per minute limit of the key | `rate_limit_exceeded` |
| 429 | the token or request quota is used up | `insufficient_quota` |
| 502 | the upstream turn failed or timed out | `api_error` |

Admin routes answer with `{ "error": { "message": "..." } }`.

## Health

### GET /healthz

`/admin/models` returns the model list for the panel picker. `/admin/chat` forwards an OpenAI request to the bridge with the first active key and streams the answer back, so the panel chat never needs a key of its own. `/admin/docs` returns the sample catalogue and `/admin/docs/run` executes one sample server side with `{"id": "chat"}`.

Every call is appended to `database/logs.jsonl`, so the history survives a restart. The file is capped at 24 MB and rotates to `logs.1.jsonl`. Filter with `range` (`24h`, `3d`, `7d`, `30d`, `all`) or with an explicit `from` and `to` epoch pair.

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

`200` while at least one account can serve, otherwise `503`:

```json
{ "status": "empty", "accounts": 1, "usable": 0 }
```

Point a container health check or a load balancer here, not at `/healthz`.

## Models

### GET /v1/models

```json
{
  "object": "list",
  "data": [
    { "id": "today-auto", "object": "model", "created": 1796604900, "owned_by": "today" }
  ]
}
```

The list is read from the account, cached for five minutes, and falls back to
`today-auto` when the account does not answer.

A model name that is not in the list is not an error. The bridge asks the account
to switch to it, and when the account has no such option the turn runs on whatever
the account already had selected.

## OpenAI compatible

### POST /v1/chat/completions

Request, the fields that are read:

```json
{
  "model": "today-auto",
  "stream": false,
  "messages": [
    { "role": "system", "content": "be brief" },
    { "role": "user", "content": "hello" }
  ]
}
```

`system` and `developer` messages become a leading instruction block, `assistant`
and `user` messages become the transcript, `tool` messages are folded in as plain
text. String content and content part arrays are both accepted, image parts are
replaced with a marker because the upstream turn is text only.

Whole answer:

```json
{
  "id": "chatcmpl-8f0c",
  "object": "chat.completion",
  "created": 1796604900,
  "model": "today-auto",
  "choices": [
    { "index": 0, "message": { "role": "assistant", "content": "hi" }, "finish_reason": "stop" }
  ],
  "usage": { "prompt_tokens": 4, "completion_tokens": 12, "total_tokens": 16 }
}
```

Streamed answer, `text/event-stream`, one chunk per new slice of text:

```
data: {"id":"chatcmpl-8f0c","object":"chat.completion.chunk","choices":[{"index":0,"delta":{"content":"hi"},"finish_reason":null}]}

data: {"id":"chatcmpl-8f0c","object":"chat.completion.chunk","choices":[{"index":0,"delta":{},"finish_reason":"stop"}]}

data: [DONE]
```

A failure inside a stream arrives as one error frame followed by `[DONE]`:

```
data: {"error": {"message": "the assistant reply did not arrive before the timeout"}}
```

## Anthropic compatible

### POST /v1/messages

```json
{
  "model": "claude-sonnet-4-5",
  "max_tokens": 1024,
  "stream": false,
  "system": "be brief",
  "messages": [{ "role": "user", "content": "hello" }]
}
```

Answer:

```json
{
  "id": "msg_8f0c",
  "type": "message",
  "role": "assistant",
  "model": "claude-sonnet-4-5",
  "content": [{ "type": "text", "text": "hi" }],
  "stop_reason": "end_turn",
  "stop_sequence": null,
  "usage": { "input_tokens": 4, "output_tokens": 12, "max_tokens": 1024 }
}
```

Streamed answer, the event names a Claude client expects:

```
event: message_start
data: {"type":"message_start","message":{"id":"msg_8f0c","type":"message","role":"assistant","model":"...","content":[],"usage":{"input_tokens":4,"output_tokens":0}}}

event: content_block_start
data: {"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}

event: content_block_delta
data: {"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"hi"}}

event: content_block_stop
data: {"type":"content_block_stop","index":0}

event: message_delta
data: {"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"output_tokens":12}}

event: message_stop
data: {"type":"message_stop"}
```

A failure arrives as `event: error` with `{"type":"error","error":{"message":"..."}}`.

### POST /v1/messages/count_tokens

Same body as `/v1/messages`, minus the answer:

```json
{ "input_tokens": 4 }
```

The number is an estimate of the composed prompt. It is the same estimate used for
quota accounting, so a client that pre-checks a prompt and the ledger always agree.

## Admin

All admin routes need `X-Admin-Key`. Amounts accept a plain number or a suffix:
`250K`, `3M`, `1B`. An empty string or `unlimited` means no limit.

### GET /admin/state

```json
{
  "accounts": 2,
  "usable": 1,
  "keys": 3,
  "active_keys": 2,
  "models": ["today-auto"],
  "plan": "pro",
  "version": "1.29.1",
  "uptime": 1284,
  "requests": 37
}
```

### Keys

```
GET    /admin/keys
POST   /admin/keys
PUT    /admin/keys/:id
DELETE /admin/keys/:id
POST   /admin/keys/:id/topup
POST   /admin/keys/:id/reset
```

Create:

```json
{ "name": "hermes", "tokens": "2M", "requests": "500", "rpm": 60, "reset": "daily" }
```

`reset` is `none`, `daily`, `weekly` or `monthly`. The answer carries the secret
once, and never again:

```json
{ "id": "id_9c1f20a4", "secret": "sk-today-...", "masked": "sk-today-Vf3...a91c" }
```

Update takes one field:

```json
{ "status": "revoked" }
```

Top up adds to the token allowance, reset clears the counters:

```json
{ "tokens": "500K" }
```

### Logs

```
GET    /admin/models
POST   /admin/chat
GET    /admin/docs
POST   /admin/docs/run
GET    /admin/logs?limit=200&q=hermes&range=24h&from=&to=
DELETE /admin/logs
```

```json
{
  "total": 37,
  "logs": [
    {
      "id": "0dc41016",
      "at": 1796605366,
      "key": "hermes",
      "route": "/v1/chat/completions",
      "model": "today-auto",
      "status": 200,
      "tokens": 14,
      "ms": 4890,
      "ip": "198.51.100.7",
      "ua": "HermesAgent/1.0",
      "mode": "json",
      "account": "user_1 ...a91c"
    }
  ]
}
```

`q` matches key name, route, model, ip and status. Newest first. The memory view
keeps the last thousand calls, `requests.jsonl` keeps everything.

### Accounts

```
GET    /admin/accounts
POST   /admin/accounts
DELETE /admin/accounts/:index
```

Add by cookie:

```json
{ "cookie": "__Secure-better-auth.session_token=..." }
```

The cookie is checked against the token endpoint before it enters the pool, then
written to `data.txt` and given to the running bridge without a restart. The answer
carries the masked label:

```json
{ "saved": true, "label": "user_1 ...a91c" }
```

### Login

```
POST /admin/login/otp      { "email": "name@gmail.com" }
POST /admin/login/verify   { "email": "name@gmail.com", "otp": "123456" }
POST /admin/login/social   {}
```

`otp` answers `{ "sent": true, "email": "..." }`. `verify` verifies the code, stores
the session cookie and answers `{ "saved": true, "label": "user_1 ...a91c" }`.
`oauth` answers `{ "link": "https://..." }` with a PKCE challenge held in memory. The
operator opens it, finishes the Google consent screen and pastes the **callback link**
the browser lands on into `POST /admin/login/code`. The bridge trades that code for an
access token and a refresh token at `/api/auth/oauth2/token` and stores them, so no
cookie is ever copied:

```json
{ "link": "today-connector://auth/callback?code=abc123&state=xyz" }
```

The answer is `{ "saved": true, "label": "user_1 ...a91c" }`. A refresh token is used
when the access token nears its hour, and the new line is written back to `data.txt`.

`social` stays for the older cookie route: it answers a plain sign in link with the
web callback and the operator pastes the cookie from devtools, which is only needed
when a browser on the bridge host cannot be used.

The same two flows exist from the command line, which avoids putting a code into a
browser tab:

```
./run.sh login --email name@gmail.com
./run.sh login-poll --code 123456
./run.sh login --oauth
```

`login` writes `login-state.json` with the email, `login-poll` finishes the flow and
appends the cookie to `data.txt`. `login --oauth` prints the Google link only.

## Quota accounting

Every finished turn charges the key:

```
charge = estimate(prompt) + estimate(answer)
```

`estimate` is one token per four characters, minimum one, which is close enough to
the upstream tokenizer for budgeting. Streamed turns charge on completion or on
timeout with the text received so far. A rejected request charges nothing.

## What is not supported

- tool calling in either shape: the app runs tools on the phone, so the bridge
  cannot return `tool_calls` it did not receive
- image input: parts are replaced with a marker before the turn
- `POST /v1/responses`: planned, see FEATURES.md
- files, audio and video
