# Security

The bridge holds live account sessions and hands out api keys, so this file states
what it protects, what it does not, and how to deploy it without leaking both.

## Threat model

The bridge assumes:

- the operator is trusted and runs it on a host only they control
- clients holding an api key are semi trusted: they get what their key allows, no more
- the network between the bridge and the upstream is not trusted, so it is TLS
- the local disk is trusted once the file permissions are right

The bridge does not assume:

- that a client is honest about the model, the prompt size or its own identity
- that the upstream never changes its shapes
- that the panel can be exposed to the open internet without a key

## Secrets in play

| secret | where it lives | who can read it |
| --- | --- | --- |
| session cookie | `data.txt`, one per line | the bridge process, the operator |
| bearer token | memory only, per account, one hour | the bridge process |
| client api key | `keys.json` | the bridge process, the operator |
| admin key | `config.json` | the operator |

`keys.json` holds the client key itself, not a hash, because the bridge has to
compare it on every call. That is a deliberate trade: a hash would still let an
attacker with the file brute force nothing useful, but the file is the account of
record for quota, so it also has to be readable to be repaired by hand. Treat it
like a password file.

```bash
chmod 600 data.txt keys.json config.json
chmod 700 .
```

`.gitignore` already excludes `data.txt`, `keys.json`, `proxy.txt`,
`login-state.json`, `requests.jsonl` and `*.log`. `config.json` is tracked as a
template with an empty admin key, so keep it empty before a push.

## What the bridge does

- the admin key is required for every admin route, and is compared before any work
- an empty admin key stops the process at startup instead of serving an open panel
- client keys are separate from the admin key, so a leaked client key never opens the panel
- a revoked key is refused on the next call, with its own message
- the panel shows a client key masked after creation, and never re-renders the secret
- the admin key is kept in `sessionStorage`, so closing the tab drops it
- cookies and tokens are never written to the log, only a masked label and a user id
- the request log stores ip and user agent, not the body and not the prompt
- `requests.jsonl` is created by the process itself, with the process umask
- transport to the upstream is TLS through rustls, no openssl dependency
- the container runs a single static binary with no shell tooling in the layer

## What the bridge does not do

- no encryption at rest for `data.txt` or `keys.json`
- no per key ip or model restriction yet, see FEATURES.md
- no audit trail for admin actions, the log records client calls only
- no rate limit on the admin routes themselves
- no CSRF token on the panel, it relies on the admin key header and the same origin
- no protection against an operator who pastes a cookie into a chat window

## Deploying it

The panel and the api share a port. That is convenient locally and wrong on the
public internet, because every admin route sits next to the api.

Pick one:

```bash
# local only, reachable from this host
TODAY_BIND=127.0.0.1 ./todaybridge-bot run
```

`TODAY_BIND` sets the interface the bridge listens on. The default is `0.0.0.0`, which
is what you want inside a container and what you do not want on a public host.

A Caddy block that keeps `/admin` on the private network and publishes only `/v1`:

```
example.com {
  @admin path /admin*
  handle @admin {
    @private remote_ip 127.0.0.1 10.0.0.0/8 192.168.0.0/16
    handle @private {
      reverse_proxy 127.0.0.1:8787
    }
    respond 403
  }
  handle {
    reverse_proxy 127.0.0.1:8787
  }
}
```

Always put TLS in front. The bridge speaks plain http by design, so a cookie or a
key crossing a public link unencrypted is a full compromise of the account.

Docker: keep the published port on loopback and the data folder at `600`.

```yaml
ports:
  - "127.0.0.1:8787:8787"
```

## Reporting

If a cookie or a key leaks, rotate in this order:

1. open the panel, revoke the key, create a new one
2. sign out the account in the app, which kills the session cookie
3. log in again and rewrite `data.txt`
4. change `admin_key`, restart, and clear `requests.jsonl` if it holds anything private

Deleting the leaked key alone is not enough if the cookie leaked with it: the
cookie is the credential the upstream trusts, not the key.
