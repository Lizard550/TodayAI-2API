use std::sync::Arc;

use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::admin::keys::{self, Key, Outcome, Quota};
use crate::bridge::server::BridgeState;
use crate::support::log::clean_text;
use crate::today::auth;
use crate::today::client::Account;

#[derive(Debug, Deserialize)]
pub struct CreateKey {
    pub name: String,
    #[serde(default)]
    pub tokens: String,
    #[serde(default)]
    pub requests: String,
    #[serde(default)]
    pub rpm: u64,
    #[serde(default)]
    pub reset: String,
}

#[derive(Debug, Deserialize)]
pub struct StatusBody {
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct TopupBody {
    pub tokens: String,
}

#[derive(Debug, Deserialize)]
pub struct OtpBody {
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct VerifyBody {
    pub email: String,
    pub otp: String,
}

#[derive(Debug, Deserialize)]
pub struct CookieBody {
    pub cookie: String,
}

pub fn router(state: Arc<BridgeState>) -> Router {
    Router::new()
        .route("/admin/keys", get(list_keys).post(create_key))
        .route("/admin/keys/:id", delete(delete_key).put(update_key))
        .route("/admin/keys/:id/topup", post(topup_key))
        .route("/admin/keys/:id/reset", post(reset_key))
        .route("/admin/accounts", get(list_accounts).post(add_cookie))
        .route("/admin/accounts/:index", delete(delete_account))
        .route("/admin/login/otp", post(send_otp))
        .route("/admin/login/verify", post(verify_otp))
        .route("/admin/login/social", post(social_link))
        .route("/admin/login/oauth", post(oauth_link))
        .route("/admin/login/code", post(oauth_code))
        .route("/admin/state", get(state_report))
        .route("/admin/logs", get(list_logs).delete(clear_logs))
        .route("/admin/models", get(list_models))
        .route("/admin/chat", post(chat_send))
        .route("/admin/docs", get(list_docs))
        .route("/admin/docs/run", post(run_doc))
        .with_state(state)
}

async fn list_models(State(state): State<Arc<BridgeState>>, headers: HeaderMap) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    crate::admin::chat::models(state).await
}

async fn chat_send(
    State(state): State<Arc<BridgeState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    crate::admin::chat::send(state, body).await
}

async fn list_docs(State(state): State<Arc<BridgeState>>, headers: HeaderMap) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    Json(serde_json::json!({ "samples": crate::admin::docs::samples() })).into_response()
}

async fn run_doc(
    State(state): State<Arc<BridgeState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    crate::admin::docs::run(state, body).await
}

async fn guard(state: &BridgeState, headers: &HeaderMap) -> Result<(), Response> {
    let provided = headers
        .get("x-admin-key")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .trim();
    if provided.is_empty() || state.admin_key.is_empty() || provided != state.admin_key {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": { "message": "the admin key is missing or invalid" } })),
        )
            .into_response());
    }
    Ok(())
}

fn bad(message: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({ "error": { "message": message } })),
    )
        .into_response()
}

fn broke(message: &str) -> Response {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({ "error": { "message": message } })),
    )
        .into_response()
}

async fn list_keys(State(state): State<Arc<BridgeState>>, headers: HeaderMap) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    let keys = state.keys.list().await;
    let view: Vec<Value> = keys
        .iter()
        .map(|key| {
            json!({
                "id": key.id,
                "name": key.name,
                "status": key.status,
                "rpm": key.rpm,
                "secret_masked": keys::mask(&key.secret),
                "quota": {
                    "tokens": key.quota.tokens,
                    "requests": key.quota.requests,
                    "used_tokens": key.quota.used_tokens,
                    "used_requests": key.quota.used_requests,
                    "reset": key.quota.reset,
                    "last_reset": key.quota.last_reset
                },
                "created": key.created
            })
        })
        .collect();
    Json(json!({ "keys": view })).into_response()
}

async fn create_key(
    State(state): State<Arc<BridgeState>>,
    headers: HeaderMap,
    Json(body): Json<CreateKey>,
) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    let name = body.name.trim().to_string();
    if name.is_empty() {
        return bad("the key needs a name");
    }
    let tokens = match keys::parse_amount(&body.tokens) {
        Ok(value) => value,
        Err(err) => return bad(&err.to_string()),
    };
    let requests = match keys::parse_amount(&body.requests) {
        Ok(value) => value,
        Err(err) => return bad(&err.to_string()),
    };
    let reset = match body.reset.as_str() {
        "" | "none" => String::from("none"),
        "daily" | "weekly" | "monthly" => body.reset.clone(),
        _ => return bad("the reset window is not known"),
    };
    let secret = keys::new_secret();
    let now = keys::now_secs();
    let key = Key {
        id: keys::new_id(),
        secret: secret.clone(),
        name,
        status: String::from("active"),
        rpm: body.rpm,
        quota: Quota {
            tokens,
            requests,
            used_tokens: 0,
            used_requests: 0,
            reset,
            reset_time: String::from("03:00"),
            last_reset: now,
        },
        created: now,
    };
    let id = key.id.clone();
    if let Err(err) = state.keys.add(key).await {
        return broke(&err.to_string());
    }
    Json(json!({ "id": id, "secret": secret, "masked": keys::mask(&secret) })).into_response()
}

async fn delete_key(
    State(state): State<Arc<BridgeState>>,
    headers: HeaderMap,
    AxumPath(id): AxumPath<String>,
) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    match state.keys.remove(&id).await {
        Ok(true) => Json(json!({ "deleted": id })).into_response(),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": { "message": "no key matched the given id" } })),
        )
            .into_response(),
        Err(err) => broke(&err.to_string()),
    }
}

async fn update_key(
    State(state): State<Arc<BridgeState>>,
    headers: HeaderMap,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<StatusBody>,
) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    if body.status != "active" && body.status != "revoked" {
        return bad("the status must be active or revoked");
    }
    match state.keys.set_status(&id, &body.status).await {
        Ok(true) => Json(json!({ "id": id, "status": body.status })).into_response(),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": { "message": "no key matched the given id" } })),
        )
            .into_response(),
        Err(err) => broke(&err.to_string()),
    }
}

async fn topup_key(
    State(state): State<Arc<BridgeState>>,
    headers: HeaderMap,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<TopupBody>,
) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    let tokens = match keys::parse_amount(&body.tokens) {
        Ok(value) => value,
        Err(err) => return bad(&err.to_string()),
    };
    match state.keys.topup(&id, tokens).await {
        Ok(true) => Json(json!({ "id": id, "tokens_added": tokens })).into_response(),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": { "message": "no key matched the given id" } })),
        )
            .into_response(),
        Err(err) => broke(&err.to_string()),
    }
}

async fn reset_key(
    State(state): State<Arc<BridgeState>>,
    headers: HeaderMap,
    AxumPath(id): AxumPath<String>,
) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    match state.keys.reset_counters(&id).await {
        Ok(true) => Json(json!({ "id": id, "reset": true })).into_response(),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": { "message": "no key matched the given id" } })),
        )
            .into_response(),
        Err(err) => broke(&err.to_string()),
    }
}

async fn list_accounts(State(state): State<Arc<BridgeState>>, headers: HeaderMap) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    let pool = state.pool.read().await;
    let mut out = Vec::new();
    for (index, account) in pool.iter().enumerate() {
        out.push(json!({
            "index": index,
            "label": account.masked(),
            "uid": account.uid,
            "proxy": account.proxy.is_some(),
            "cooling": account.is_cooling()
        }));
    }
    Json(json!({ "accounts": out })).into_response()
}

async fn add_cookie(
    State(state): State<Arc<BridgeState>>,
    headers: HeaderMap,
    Json(body): Json<CookieBody>,
) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    let cookie = body.cookie.trim();
    if cookie.is_empty() {
        return bad("the cookie field is empty");
    }
    match store_account(&state, cookie).await {
        Ok(label) => Json(json!({ "saved": true, "label": label })).into_response(),
        Err(message) => bad(&message),
    }
}

async fn delete_account(
    State(state): State<Arc<BridgeState>>,
    headers: HeaderMap,
    AxumPath(index): AxumPath<usize>,
) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    let removed = {
        let mut pool = state.pool.write().await;
        if index >= pool.len() {
            None
        } else {
            Some(pool.remove(index))
        }
    };
    let Some(account) = removed else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": { "message": "no account matched the given index" } })),
        )
            .into_response();
    };
    match auth::rewrite_accounts(
        std::path::Path::new(crate::support::consts::DATA_FILE),
        &state.pool,
    )
    .await
    {
        Ok(()) => Json(json!({ "deleted": account.masked() })).into_response(),
        Err(err) => broke(&err.to_string()),
    }
}

async fn send_otp(
    State(state): State<Arc<BridgeState>>,
    headers: HeaderMap,
    Json(body): Json<OtpBody>,
) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    let email = body.email.trim();
    if email.is_empty() || !email.contains('@') {
        return bad("the email address looks incomplete");
    }
    match auth::send_otp(&crate::config::web_origin(), email).await {
        Ok(()) => Json(json!({ "sent": true, "email": email })).into_response(),
        Err(err) => bad(&clean_text(&err.to_string(), "the code could not be sent")),
    }
}

async fn verify_otp(
    State(state): State<Arc<BridgeState>>,
    headers: HeaderMap,
    Json(body): Json<VerifyBody>,
) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    let email = body.email.trim();
    let code = body.otp.trim();
    if email.is_empty() || code.is_empty() {
        return bad("the email and the code are both required");
    }
    match auth::verify_otp(&crate::config::web_origin(), email, code).await {
        Ok(cookie) => match store_account(&state, &cookie).await {
            Ok(label) => Json(json!({ "saved": true, "label": label })).into_response(),
            Err(message) => bad(&message),
        },
        Err(err) => bad(&clean_text(&err.to_string(), "the code was not accepted")),
    }
}

async fn social_link(State(state): State<Arc<BridgeState>>, headers: HeaderMap) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    match auth::social_url(&crate::config::web_origin()).await {
        Ok(link) => Json(json!({ "link": link })).into_response(),
        Err(err) => bad(&clean_text(
            &err.to_string(),
            "the link could not be created",
        )),
    }
}

async fn oauth_link(State(state): State<Arc<BridgeState>>, headers: HeaderMap) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    let verifier = crate::today::oauth::verifier();
    let link = crate::today::oauth::authorize_url(&verifier);
    *state.pending.lock().unwrap() = Some(verifier);
    Json(json!({ "link": link })).into_response()
}

async fn oauth_code(
    State(state): State<Arc<BridgeState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    let raw = body
        .get("link")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let Some(code) = crate::today::oauth::code_from(raw) else {
        return bad("the callback link carries no authorization code");
    };
    let verifier = match state.pending.lock().unwrap().clone() {
        Some(value) => value,
        None => return bad("no oauth login was started so open the link first"),
    };
    let tokens = match crate::today::oauth::exchange(&code, &verifier).await {
        Ok(tokens) => tokens,
        Err(err) => {
            return bad(&clean_text(&err.to_string(), "the code was not accepted"));
        }
    };
    *state.pending.lock().unwrap() = None;
    match store_tokens(&state, tokens).await {
        Ok(label) => Json(json!({ "saved": true, "label": label })).into_response(),
        Err(err) => bad(&err),
    }
}

async fn store_tokens(
    state: &BridgeState,
    tokens: crate::today::oauth::Tokens,
) -> Result<String, String> {
    let proxy = {
        let pool = state.pool.read().await;
        state.client.proxy_for(pool.len())
    };
    let seed = format!("oauth{}", crate::admin::keys::now_secs());
    let candidate = Account::from_tokens(tokens.clone(), auth::device_id(&seed), proxy.clone());
    let uid = auth::resolve_uid(&state.client, &candidate)
        .await
        .map_err(|err| clean_text(&err.to_string(), "the token could not be verified"))?;
    let ready = Arc::new(Account::from_tokens_with_uid(
        tokens,
        candidate.device_id.clone(),
        uid,
        proxy,
    ));
    let label = ready.masked();
    {
        let mut pool = state.pool.write().await;
        pool.push(ready);
    }
    auth::rewrite_accounts(
        std::path::Path::new(crate::support::consts::DATA_FILE),
        &state.pool,
    )
    .await
    .map_err(|err| err.to_string())?;
    Ok(label)
}

async fn list_logs(
    State(state): State<Arc<BridgeState>>,
    headers: HeaderMap,
    Query(query): Query<LogQuery>,
) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    let limit = query.limit.unwrap_or(200).clamp(1, 5000);
    let (from, to) = window(&query);
    let needle = query.q.clone().unwrap_or_default();
    let items = state.logs.query(from, to, limit, &needle);
    Json(json!({ "logs": items, "total": state.logs.total(), "from": from, "to": to }))
        .into_response()
}

async fn clear_logs(State(state): State<Arc<BridgeState>>, headers: HeaderMap) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    state.logs.clear();
    Json(json!({ "cleared": true })).into_response()
}

#[derive(Deserialize)]
struct LogQuery {
    limit: Option<usize>,
    q: Option<String>,
    range: Option<String>,
    from: Option<u64>,
    to: Option<u64>,
}

fn window(query: &LogQuery) -> (u64, u64) {
    let now = crate::admin::keys::now_secs();
    if let Some(range) = query.range.as_deref() {
        let span = match range {
            "24h" => 86_400,
            "3d" => 259_200,
            "7d" => 604_800,
            "30d" => 2_592_000,
            _ => 0,
        };
        if span > 0 {
            return (now.saturating_sub(span), now);
        }
    }
    (query.from.unwrap_or(0), query.to.unwrap_or(0))
}

async fn state_report(State(state): State<Arc<BridgeState>>, headers: HeaderMap) -> Response {
    if let Err(response) = guard(&state, &headers).await {
        return response;
    }
    let pool = state.pool.read().await;
    let keys = state.keys.list().await;
    let active = keys.iter().filter(|key| key.status == "active").count();
    let models = state.models_snapshot().await;
    let cfg_port = crate::config::Config::load()
        .map(|cfg| cfg.bridge.port)
        .unwrap_or(0);
    Json(json!({
        "accounts": pool.len(),
        "usable": pool.iter().filter(|account| !account.is_cooling()).count(),
        "keys": keys.len(),
        "active_keys": active,
        "models": models,
        "plan": state.plan_label().await,
        "version": crate::config::APP_VERSION,
        "build": crate::config::APP_BUILD,
        "uptime": state.started.elapsed().as_secs(),
        "requests": state.logs.total(),
        "tunnel": crate::net::cloudflared::verify(cfg_port).await
            .map(|found| json!({ "url": found.url, "port": found.port, "link": format!("{}/v1", found.url) }))
            .unwrap_or(Value::Null)
    }))
    .into_response()
}

async fn store_account(state: &BridgeState, cookie: &str) -> Result<String, String> {
    let proxy = {
        let pool = state.pool.read().await;
        state.client.proxy_for(pool.len())
    };
    let candidate = Account::new(
        auth::normalise_cookie(cookie),
        auth::device_id(cookie),
        String::new(),
        proxy,
    );
    let uid = auth::resolve_uid(&state.client, &candidate)
        .await
        .map_err(|err| clean_text(&err.to_string(), "the session could not be verified"))?;
    let ready = Arc::new(Account::new(
        candidate.cookie.clone(),
        candidate.device_id.clone(),
        uid,
        candidate.proxy.clone(),
    ));
    let label = ready.masked();
    {
        let mut pool = state.pool.write().await;
        pool.push(ready);
    }
    auth::rewrite_accounts(
        std::path::Path::new(crate::support::consts::DATA_FILE),
        &state.pool,
    )
    .await
    .map_err(|err| err.to_string())?;
    Ok(label)
}

pub fn outcome_status(outcome: &Outcome) -> (StatusCode, &'static str, &'static str) {
    match outcome {
        Outcome::Allowed => (StatusCode::OK, "ok", ""),
        Outcome::Unknown => (
            StatusCode::UNAUTHORIZED,
            "invalid_request_error",
            "the api key is unknown",
        ),
        Outcome::Revoked => (
            StatusCode::UNAUTHORIZED,
            "invalid_request_error",
            "the api key was revoked",
        ),
        Outcome::Tokens => (
            StatusCode::TOO_MANY_REQUESTS,
            "insufficient_quota",
            "the token quota of this key is used up",
        ),
        Outcome::Requests => (
            StatusCode::TOO_MANY_REQUESTS,
            "insufficient_quota",
            "the request quota of this key is used up",
        ),
        Outcome::Rate => (
            StatusCode::TOO_MANY_REQUESTS,
            "rate_limit_exceeded",
            "the key is sending requests faster than its limit",
        ),
    }
}
