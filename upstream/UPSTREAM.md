# Upstream

How the bridge talks to the Today service. Read this before changing anything in
`src/today/`. The shapes here were read from the app itself, so a change on the
service side breaks this file first.

## Origins

```
web       https://today.ai
api       https://today.ai/api/cloud
audience  https://api.today.ai
auth      https://today.ai/api/auth
```

These are constants in `src/config.rs`. They can be overridden for a local test
with `TODAY_WEB`, `TODAY_API` and `TODAY_AUDIENCE`, which is how the mock server
in the test setup is used. `config.json` stays untouched.

## Client identity

Every call carries headers that the app sends:

```
X-App-Version:      1.29.1
X-Client-Platform:  android
X-Device-Id:        a stable id derived from the cookie
X-Timezone:         Asia/Shanghai
Origin:             https://today.ai
Authorization:      Bearer <token>
X-User-Id:          <the user id from the token>
```

A device id that changes on every call looks like a new device, so it is derived
once from the cookie and kept for the life of the account.

## Session and token

The durable credential is the better-auth session cookie:

```
__Secure-better-auth.session_token=<value>
```

It lives in `data.txt`, one cookie per line, and it lasts weeks. The short lived
credential is a bearer token:

```
POST /api/token
{ "audience": "https://api.today.ai", "expiresIn": 3600 }
```

The answer carries `token` and `expiresAt`. The bridge caches the token per account
and refreshes it sixty seconds before it expires. A 401 from any endpoint drops the
cached token and tries once more, so a stale token costs one extra round trip, not
a failed turn.

Two fallbacks are tried in order, `WEB/api/token` then `AUDIENCE/api/token`, because
the endpoint has existed on both hosts.

## Login

Email code, two calls:

```
POST /api/auth/email-otp/send-verification-otp   { "email": "...", "type": "sign-in" }
POST /api/auth/sign-in/email-otp                  { "email": "...", "otp": "123456" }
```

The second answer sets the session cookie through `Set-Cookie`. The bridge keeps the
whole cookie string and writes it to `data.txt`.

Google through the connector client, no cookie: the authorize link is built with
PKCE (`code_challenge_method=S256`), the consent lands on `today-connector://auth/callback`,
and the code is exchanged at `POST /api/auth/oauth2/token` for an access token and a
refresh token. The bridge stores those two on a single `oauth|` line in `data.txt` and
refreshes the access token before it expires. That is the route the panel uses.

Google through the social endpoint, cookie route:

```
POST /api/auth/sign-in/social   { "provider": "google", "callbackURL": "https://today.ai" }
```

The answer carries `url`. The operator opens it, finishes the login in a browser and
copies the cookie from the devtools. The bridge cannot complete the Google consent
screen by itself, and it should not try.

One known refusal: `auth.email_registration_blocked`. The intl region will not create
an account for some email domains through the code flow. Google login works there.

## Chat turn

Send a message:

```
POST /v1/messages
{
  "body": { "parts": [{ "id": "<uuid>", "type": "text", "text": "<prompt>" }] },
  "clientMessageId": "<uuid>",
  "isMainChat": true
}
```

The send call accepts `isMainChat` true for the main chat and needs a real `conversationId` otherwise. The history read accepts only `conversationId` and `limit`; sending `isMainChat` there is rejected with `400 common.invalid_request`, which is why the bridge leaves it out.

The answer is not a stream. It carries `threadId`, `messageId` and, in most builds,
a `canonicalMessage` that already holds the first slice of the reply.

Read the reply:

```
GET /v1/conversations/messages?conversationId=main&limit=24
```

Each item carries `role`, `state`, `isFinal`, `clientMessageId`,
`originClientMessageId` and `parts`. The bridge matches the reply by
`originClientMessageId` against the id it sent, so two turns in flight do not
cross.

Because the upstream is polled, the bridge polls every 1200 ms, diffs the newest
assistant text against the previous slice by common prefix, and pushes only the
new tail as an SSE delta. That is why first token latency is about a second even
though the bridge speaks SSE.

A turn that never finishes stops at 240 seconds. If text arrived, the turn is
closed as a stop with the text so far, otherwise it fails with a timeout.

## Model selection

```
GET /v1/model-services/catalog
GET /v1/model-services/selection
PUT /v1/model-services/selection   { "optionId": "model.<id>" }
GET /v1/pricing/status
GET /v1/llm/models
```

The catalog is the real list the app shows: eight official options, each with a
`disabled` flag that marks the models the free plan cannot pick. Selection is
read from `selection.optionId` and written with a plain `PUT` of `optionId`.
The pricing endpoints only cover plan and quota; they cannot switch a model.

A client model name is matched against the catalog after stripping known
prefixes (`today-`, `model.`, `mode.`). A disabled option, or a switch the
server refuses, ends the turn with a 400 so the caller never gets an answer
from the wrong model.

The plan label (`free`, `pro`, ...) is shown in the panel and cached for two
minutes. Model lists are cached for five.

## Failure map

| upstream | bridge does |
| --- | --- |
| 401 on any call | drop the cached token, re-exchange once |
| 401 twice | the account is bad, the turn fails and the panel shows it cooling |
| 429 | the account cools for 600 s, the next account takes the turn |
| 402 or a quota message | the account is out for the day, the turn moves on |
| 404 on the token endpoint | try the other host |
| no reply within 240 s | close with the text so far or fail with a timeout |

Failover is capped at three attempts per turn, and an account that fails while
preparing is skipped for that turn only.

## Quota reality

A free account reports `plan: free` and answers `429 quota_denied` for a chat
message. The bridge handles it as a cooldown like any other 429. Testing against
the real service needs an account with a non-zero allowance, which is why the
repository also ships a mock upstream for the test run.

## Rules for changes

- never log a raw upstream body; log a sentence plus a short field list
- never write the cookie or the token anywhere except `data.txt` and the token cache
- keep the polling constants in `config.rs`, not in the handler
- a new endpoint gets a probe command in `run.sh probe` before it gets a feature

## Files and media

Uploading a file takes two calls.

1. `POST /v1/files` with `multipart/form-data` and a single field named `file`. The answer carries `data.file` with `id`, `url`, `fileRef` (`fileId`, `versionId`), `path`, `storagePath`, `downloadUrl`, `filename`, `mimeType`, `size` and `type`.
2. `POST /v1/messages` with a part that holds the whole upload object:

```json
{
  "body": {
    "parts": [
      { "id": "<uuid>", "type": "text", "text": "what is in this picture" },
      { "id": "<uuid>", "type": "image", "uploadedFile": { "id": "nd_x", "url": "https://api.today.ai/v1/files/nd_x/versions/ver_y", "fileRef": { "fileId": "nd_x", "versionId": "ver_y" }, "filename": "red.png", "mimeType": "image/png", "size": 132, "type": "image", "downloadUrl": "https://api.today.ai/v1/files/nd_x/versions/ver_y" } }
    ]
  },
  "clientMessageId": "<uuid>",
  "isMainChat": true
}
```

The part type is one of `text`, `image`, `file` and `voice`. A media part without the `uploadedFile` object is rejected with `400 Invalid request`. The plan limit is 20 MB per file. The stored `type` decides how the model reads it: `image`, `text`, `pdf`, `file` or `voice`.
