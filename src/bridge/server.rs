use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures::stream::StreamExt;
use serde_json::{json, Value};
use tokio::sync::{mpsc, RwLock};
use tokio_stream::wrappers::ReceiverStream;
use tower_http::cors::CorsLayer;
use uuid::Uuid;

use crate::admin::api::outcome_status;
use crate::admin::keys::{Ledger, Outcome};
use crate::admin::logs::{Entry, Logs};
use crate::bridge::anthropic;
use crate::bridge::media::Media;
use crate::bridge::openai;
use crate::support::log::{clean_text, lg, lr, ly};
use crate::today::chat::{answers, common_prefix, is_echo, pick_latest};
use crate::today::client::Account;
use crate::today::Client;

pub struct BridgeState {
    pub client: Arc<Client>,
    pub pool: RwLock<Vec<Arc<Account>>>,
    pub keys: Arc<Ledger>,
    pub logs: Arc<Logs>,
    pub admin_key: String,
    pub started: Instant,
    pub settings: crate::config::Settings,
    models: Mutex<(Vec<String>, Option<Instant>)>,
    plan: Mutex<(String, Option<Instant>)>,
    cursor: AtomicUsize,
    sticky: Mutex<HashMap<String, (usize, u64)>>,
    pub pending: Mutex<Option<String>>,
    gates: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
}

impl BridgeState {
    pub fn new(
        cfg: Arc<crate::config::Config>,
        client: Arc<Client>,
        accounts: Vec<Arc<Account>>,
        keys: Arc<Ledger>,
    ) -> BridgeState {
        BridgeState {
            admin_key: cfg.admin_key.clone(),
            client,
            pool: RwLock::new(accounts),
            keys,
            logs: Arc::new(Logs::new(std::path::Path::new(
                crate::support::consts::LOG_FILE,
            ))),
            started: Instant::now(),
            settings: cfg.settings.clone(),
            models: Mutex::new((Vec::new(), None)),
            plan: Mutex::new((String::new(), None)),
            cursor: AtomicUsize::new(0),
            sticky: Mutex::new(HashMap::new()),
            pending: Mutex::new(None),
            gates: Mutex::new(HashMap::new()),
        }
    }

    pub async fn models_snapshot(&self) -> Vec<String> {
        self.model_list().await
    }

    pub async fn plan_label(&self) -> String {
        {
            let cache = self.plan.lock().unwrap();
            if let Some(at) = cache.1 {
                if at.elapsed() < Duration::from_secs(120) && !cache.0.is_empty() {
                    return cache.0.clone();
                }
            }
        }
        let first = {
            let pool = self.pool.read().await;
            pool.first().cloned()
        };
        let mut label = String::from("unknown");
        if let Some(account) = first {
            if let Ok(pricing) = self.client.pricing(&account).await {
                if !pricing.plan.is_empty() {
                    label = pricing.plan;
                }
            }
        }
        let mut cache = self.plan.lock().unwrap();
        cache.0 = label.clone();
        cache.1 = Some(Instant::now());
        label
    }

    pub async fn model_list(&self) -> Vec<String> {
        {
            let cache = self.models.lock().unwrap();
            if let Some(at) = cache.1 {
                if at.elapsed() < Duration::from_secs(300) && !cache.0.is_empty() {
                    return cache.0.clone();
                }
            }
        }
        let first = {
            let pool = self.pool.read().await;
            pool.first().cloned()
        };
        let mut out = Vec::new();
        if let Some(account) = first {
            if let Ok(pricing) = self.client.pricing(&account).await {
                out = pricing.options.iter().map(|item| item.id.clone()).collect();
            }
            if out.is_empty() {
                if let Ok(models) = self.client.models(&account).await {
                    out = models;
                }
            }
        }
        if out.is_empty() {
            out = crate::support::consts::MODELS
                .iter()
                .map(|id| id.to_string())
                .collect();
        }
        let mut cache = self.models.lock().unwrap();
        cache.0 = out.clone();
        cache.1 = Some(Instant::now());
        out
    }

    pub fn gate(&self, uid: &str) -> Arc<tokio::sync::Mutex<()>> {
        let mut table = self.gates.lock().unwrap();
        table
            .entry(uid.to_string())
            .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(())))
            .clone()
    }

    fn next_slot(&self, secret: &str, total: usize) -> usize {
        if total == 0 {
            return 0;
        }
        if self.settings.round_robin_accounts {
            let block = self.settings.sticky_chats_per_account.max(1) as usize;
            let turn = self.cursor.fetch_add(1, Ordering::Relaxed);
            return (turn / block) % total;
        }
        let mut table = self.sticky.lock().unwrap();
        let slot = table.entry(secret.to_string()).or_insert((0, 0));
        let limit = self.settings.sticky_chats_per_account;
        if limit > 0 && slot.1 >= limit {
            slot.0 = (slot.0 + 1) % total;
            slot.1 = 0;
        }
        slot.1 += 1;
        slot.0 as usize % total
    }

    pub async fn slot_for(&self, secret: &str) -> usize {
        let total = self.pool.read().await.len();
        self.next_slot(secret, total)
    }

    pub async fn pick_account_at(
        &self,
        secret: &str,
        skip: &[String],
        seed: Option<usize>,
    ) -> Option<Arc<Account>> {
        let pool = self.pool.read().await;
        let total = pool.len();
        if total == 0 {
            return None;
        }
        let start = match seed {
            Some(value) => value % total,
            None => self.next_slot(secret, total),
        };
        for offset in 0..total {
            let account = &pool[(start + offset) % total];
            if account.is_cooling() {
                continue;
            }
            if skip.iter().any(|label| label == &account.masked()) {
                continue;
            }
            return Some(account.clone());
        }
        None
    }
}

pub enum TurnEvent {
    Delta(String),
    Reasoning(String),
    Done(String),
    Failed(String),
}

pub fn router(state: Arc<BridgeState>) -> Router {
    Router::new()
        .route("/healthz", get(health))
        .route("/readyz", get(ready))
        .route("/v1/models", get(models))
        .route("/v1/chat/completions", post(chat_completions))
        .route("/v1/messages", post(messages))
        .route("/v1/messages/count_tokens", post(count_tokens))
        .with_state(state.clone())
        .layer(axum::middleware::from_fn(peer_ip))
        .layer(CorsLayer::permissive())
        .merge(crate::admin::api::router(state.clone()))
        .merge(crate::admin::web::router())
}

async fn health(State(state): State<Arc<BridgeState>>) -> impl IntoResponse {
    let pool = state.pool.read().await;
    let usable = pool.iter().filter(|account| !account.is_cooling()).count();
    Json(json!({
        "status": "ok",
        "service": "todaybridge",
        "version": crate::config::APP_VERSION,
        "build": crate::config::APP_BUILD,
        "uptime": state.started.elapsed().as_secs(),
        "accounts": pool.len(),
        "usable": usable,
        "requests": state.logs.total()
    }))
}

async fn ready(State(state): State<Arc<BridgeState>>) -> Response {
    let pool = state.pool.read().await;
    let usable = pool.iter().filter(|account| !account.is_cooling()).count();
    let body = json!({
        "status": if usable > 0 { "ready" } else { "empty" },
        "accounts": pool.len(),
        "usable": usable
    });
    if usable == 0 {
        return (StatusCode::SERVICE_UNAVAILABLE, Json(body)).into_response();
    }
    Json(body).into_response()
}

fn secret_from(headers: &HeaderMap) -> String {
    if let Some(value) = headers.get("x-api-key").and_then(|item| item.to_str().ok()) {
        if !value.trim().is_empty() {
            return value.trim().to_string();
        }
    }
    let raw = headers
        .get("authorization")
        .and_then(|item| item.to_str().ok())
        .unwrap_or("");
    raw.trim()
        .strip_prefix("Bearer ")
        .or_else(|| raw.trim().strip_prefix("bearer "))
        .unwrap_or("")
        .trim()
        .to_string()
}

async fn authorised(state: &BridgeState, headers: &HeaderMap) -> Result<String, Response> {
    let secret = secret_from(headers);
    if !state.admin_key.is_empty() && secret == state.admin_key {
        return Ok(secret);
    }
    if secret.is_empty() {
        return Err(refusal(
            StatusCode::UNAUTHORIZED,
            "the request carries no api key",
        ));
    }
    match state.keys.check(&secret).await {
        Outcome::Allowed => Ok(secret),
        other => {
            let (status, kind, message) = outcome_status(&other);
            Err(refusal_kind(status, kind, message))
        }
    }
}

fn refusal(status: StatusCode, message: &str) -> Response {
    refusal_kind(status, "invalid_request_error", message)
}

fn refusal_kind(status: StatusCode, kind: &str, message: &str) -> Response {
    let body = json!({ "error": { "type": kind, "message": message } });
    (status, Json(body)).into_response()
}

pub const DENIED_TAG: &str = "denied::";

fn code_for(message: &str) -> u16 {
    if message.starts_with(DENIED_TAG) {
        400
    } else {
        502
    }
}

fn failure(message: &str) -> Response {
    if let Some(text) = message.strip_prefix(DENIED_TAG) {
        return refusal_kind(
            StatusCode::BAD_REQUEST,
            "invalid_request_error",
            text.trim(),
        );
    }
    refusal_kind(
        StatusCode::BAD_GATEWAY,
        "api_error",
        &clean_text(message, "the turn could not be completed"),
    )
}

async fn models(State(state): State<Arc<BridgeState>>, headers: HeaderMap) -> Response {
    if let Err(response) = authorised(&state, &headers).await {
        return response;
    }
    let list = state.model_list().await;
    let created = crate::admin::keys::now_secs();
    let data: Vec<Value> = list
        .iter()
        .map(|id| json!({ "id": id, "object": "model", "created": created, "owned_by": "today" }))
        .collect();
    Json(json!({ "object": "list", "data": data })).into_response()
}

fn start_turn(
    state: Arc<BridgeState>,
    secret: String,
    prompt: String,
    media: Vec<Media>,
    model: String,
    label: Arc<Mutex<String>>,
    used: Arc<Mutex<String>>,
) -> mpsc::Receiver<TurnEvent> {
    let (tx, rx) = mpsc::channel::<TurnEvent>(256);
    tokio::spawn(async move {
        let mut skip: Vec<String> = Vec::new();
        let mut account: Option<Arc<Account>> = None;
        let mut held: Option<tokio::sync::OwnedMutexGuard<()>> = None;
        let mut last = String::from("no account was available for this turn");
        let total = state.pool.read().await.len().max(1) as u32;
        let mut budget = 3u32.min(total);
        let mut attempts = 0u32;
        let mut out_of_quota = 0u32;
        let seed = state.slot_for(&secret).await;
        while attempts < budget {
            attempts += 1;
            let Some(candidate) = state.pick_account_at(&secret, &skip, Some(seed)).await else {
                break;
            };
            let name = candidate.masked();
            let gate = state.gate(&candidate.uid);
            let hold = gate.lock_owned().await;
            match state.client.prepare(&candidate, &model).await {
                Ok(effective) => {
                    used.lock().unwrap().clone_from(&effective);
                    label.lock().unwrap().clone_from(&name);
                    account = Some(candidate);
                    held = Some(hold);
                    break;
                }
                Err(err) => {
                    drop(hold);
                    if err.is_denied() {
                        let _ = tx
                            .send(TurnEvent::Failed(DENIED_TAG.to_string() + &err.to_string()))
                            .await;
                        return;
                    }
                    last = err.to_string();
                    if err.is_quota() {
                        ly(&format!(
                            "The turn moved past account {} because its app quota is used up",
                            name
                        ));
                        out_of_quota += 1;
                        if total > budget {
                            budget = total;
                        }
                    } else {
                        candidate.cool_down(45);
                    }
                    skip.push(name);
                }
            }
        }
        let Some(account) = account else {
            let message = if skip.is_empty() {
                String::from("the account is cooling down, try again in a moment")
            } else if out_of_quota >= total {
                String::from("every account in the pool is out of app quota right now, add another account or wait for the reset")
            } else {
                last
            };
            let _ = tx.send(TurnEvent::Failed(message)).await;
            return;
        };
        let _guard = held;
        let seen: Vec<String> = Vec::new();
        let mut uploads: Vec<Value> = Vec::new();
        for item in &media {
            match state.client.upload(&account, item).await {
                Ok(file) => uploads.push(file),
                Err(err) => {
                    account.cool_down(20);
                    let _ = tx.send(TurnEvent::Failed(err.to_string())).await;
                    return;
                }
            }
        }
        let turn = match state
            .client
            .send_with(&account, &prompt, None, &uploads)
            .await
        {
            Ok(turn) => turn,
            Err(err) => {
                account.cool_down(30);
                let _ = tx.send(TurnEvent::Failed(err.to_string())).await;
                return;
            }
        };
        let prompt_cost = estimate_tokens(&prompt);
        let interval = Duration::from_millis(crate::config::POLL_INTERVAL_MS);
        let deadline = Instant::now() + Duration::from_secs(crate::config::POLL_TIMEOUT_SECS);
        let mut last = String::new();
        if let Some(seed) = turn.initial.clone() {
            let text = seed.text();
            let answered = seed.role.is_empty() || seed.role.to_lowercase().contains("assist");
            if !text.is_empty() && answered && !is_echo(&text, &prompt) {
                if tx.send(TurnEvent::Delta(text.clone())).await.is_err() {
                    return;
                }
                last = text;
                if seed.is_complete() {
                    let _ = state
                        .keys
                        .spend(&secret, prompt_cost + estimate_tokens(&last))
                        .await;
                    let _ = tx.send(TurnEvent::Done(last)).await;
                    return;
                }
            }
        }
        let mut misses = 0u32;
        let mut stable = 0u32;
        let mut quiet = Instant::now();
        let mut sent_reasoning = false;
        loop {
            match state
                .client
                .history(&account, &turn.conversation_id, 24)
                .await
            {
                Ok(items) => {
                    let pieces = answers(&items, &turn);
                    if !pieces.is_empty() {
                        let mut text = String::new();
                        for piece in &pieces {
                            let part = piece.text();
                            if part.is_empty() {
                                continue;
                            }
                            if !text.is_empty() {
                                text.push_str("\n\n");
                            }
                            text.push_str(&part);
                        }
                        if is_echo(&text, &prompt) {
                            misses = 0;
                            tokio::time::sleep(interval).await;
                            continue;
                        }
                        let mut reasoning = String::new();
                        for piece in &pieces {
                            let part = piece.reasoning_text();
                            if !part.is_empty() {
                                if !reasoning.is_empty() {
                                    reasoning.push('\n');
                                }
                                reasoning.push_str(&part);
                            }
                        }
                        if !sent_reasoning && !reasoning.is_empty() {
                            if tx.send(TurnEvent::Reasoning(reasoning)).await.is_err() {
                                return;
                            }
                        }
                        sent_reasoning = true;
                        let changed = text != last;
                        let common = common_prefix(&last, &text);
                        if text.len() > common {
                            if tx
                                .send(TurnEvent::Delta(text[common..].to_string()))
                                .await
                                .is_err()
                            {
                                return;
                            }
                        }
                        last = text.clone();
                        let closed = pieces.iter().any(|piece| piece.is_complete());
                        stable = if changed { 0 } else { stable + 1 };
                        if changed {
                            quiet = Instant::now();
                        }
                        if closed
                            && !last.is_empty()
                            && quiet.elapsed() >= Duration::from_millis(2000)
                        {
                            let _ = state
                                .keys
                                .spend(&secret, prompt_cost + estimate_tokens(&last))
                                .await;
                            let _ = tx.send(TurnEvent::Done(last)).await;
                            return;
                        }
                    }
                }
                Err(err) => {
                    misses += 1;
                    if misses >= 6 && last.is_empty() {
                        let _ = tx.send(TurnEvent::Failed(err.to_string())).await;
                        return;
                    }
                }
            }
            if Instant::now() >= deadline {
                if last.is_empty() {
                    if let Ok(items) = state
                        .client
                        .history(&account, &turn.conversation_id, 24)
                        .await
                    {
                        if let Some(message) = pick_latest(&items, &turn, &seen) {
                            let text = message.text();
                            if !text.is_empty() && !is_echo(&text, &prompt) {
                                last = text;
                            }
                        }
                    }
                }
                if last.is_empty() {
                    let _ = tx
                        .send(TurnEvent::Failed(String::from(
                            "the assistant reply did not arrive before the timeout",
                        )))
                        .await;
                } else {
                    let _ = state
                        .keys
                        .spend(&secret, prompt_cost + estimate_tokens(&last))
                        .await;
                    let _ = tx.send(TurnEvent::Done(last)).await;
                }
                return;
            }
            tokio::time::sleep(interval).await;
        }
    });
    rx
}

fn estimate_tokens(text: &str) -> u64 {
    (text.chars().count() as u64 / 4).max(1)
}

async fn collect(mut rx: mpsc::Receiver<TurnEvent>) -> Result<(String, String), String> {
    let mut out = String::new();
    let mut reasoning = String::new();
    while let Some(event) = rx.recv().await {
        match event {
            TurnEvent::Delta(text) => out.push_str(&text),
            TurnEvent::Reasoning(text) => reasoning.push_str(&text),
            TurnEvent::Done(text) => return Ok((text, reasoning)),
            TurnEvent::Failed(err) => return Err(err),
        }
    }
    Ok((out, reasoning))
}

async fn peer_ip(
    peer: Option<ConnectInfo<std::net::SocketAddr>>,
    mut request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    if let Some(ConnectInfo(addr)) = peer {
        if let Ok(value) = axum::http::HeaderValue::from_str(&addr.ip().to_string()) {
            request.headers_mut().insert("x-peer-ip", value);
        }
    }
    next.run(request).await
}

fn client_ip(headers: &HeaderMap) -> String {
    if let Some(value) = headers
        .get("x-forwarded-for")
        .and_then(|item| item.to_str().ok())
    {
        if let Some(first) = value.split(',').next() {
            let first = first.trim();
            if !first.is_empty() {
                return String::from(first);
            }
        }
    }
    if let Some(value) = headers.get("x-real-ip").and_then(|item| item.to_str().ok()) {
        if !value.trim().is_empty() {
            return String::from(value.trim());
        }
    }
    if let Some(value) = headers.get("x-peer-ip").and_then(|item| item.to_str().ok()) {
        if !value.trim().is_empty() {
            return String::from(value.trim());
        }
    }
    String::from("unknown")
}

fn user_agent(headers: &HeaderMap) -> String {
    headers
        .get("user-agent")
        .and_then(|item| item.to_str().ok())
        .unwrap_or("")
        .chars()
        .take(120)
        .collect()
}

fn note(
    state: &BridgeState,
    key: String,
    route: &str,
    model: &str,
    status: u16,
    tokens: u64,
    started: Instant,
    headers: &HeaderMap,
    mode: &str,
    account: &Arc<Mutex<String>>,
) {
    let name = account.lock().unwrap().clone();
    let label = if name.is_empty() {
        String::from("none")
    } else {
        name.clone()
    };
    let elapsed = started.elapsed().as_millis() as u64;
    if status >= 500 {
        lr(&format!(
            "The turn failed with status {} on account {}",
            status, label
        ));
    } else if status >= 400 {
        lr(&format!(
            "The turn was refused with status {} before an account was used",
            status
        ));
    } else {
        lg(&format!(
            "The turn was served by account {} with model {} in {} ms",
            label, model, elapsed
        ));
    }
    state.logs.record(Entry {
        id: short_id(),
        at: crate::admin::keys::now_secs(),
        key,
        route: route.to_string(),
        model: model.to_string(),
        status,
        tokens,
        ms: started.elapsed().as_millis() as u64,
        ip: client_ip(headers),
        ua: user_agent(headers),
        mode: mode.to_string(),
        account: if name.is_empty() {
            String::from("none")
        } else {
            name
        },
    });
}

async fn chat_completions(
    State(state): State<Arc<BridgeState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let started = Instant::now();
    let secret = match authorised(&state, &headers).await {
        Ok(secret) => secret,
        Err(response) => return response,
    };
    let key = state.keys.label(&secret).await;
    let request = match openai::parse(&body) {
        Ok(request) => request,
        Err(err) => {
            note(
                &state,
                key,
                "/v1/chat/completions",
                "unknown",
                400,
                0,
                started,
                &headers,
                "error",
                &Arc::new(Mutex::new(String::new())),
            );
            return refusal(StatusCode::BAD_REQUEST, &err.to_string());
        }
    };
    let id = format!("chatcmpl-{}", short_id());
    let prompt_tokens = estimate_tokens(&request.prompt);
    let model = request.model.clone();
    let mode = if request.stream { "stream" } else { "json" };
    let label = Arc::new(Mutex::new(String::new()));
    let used = Arc::new(Mutex::new(model.clone()));
    let rx = start_turn(
        state.clone(),
        secret,
        request.prompt.clone(),
        request.media.clone(),
        model.clone(),
        label.clone(),
        used.clone(),
    );
    if !request.stream {
        return match collect(rx).await {
            Ok((text, reasoning)) => {
                let model = used.lock().unwrap().clone();
                let completion_tokens = estimate_tokens(&text) + estimate_tokens(&reasoning);
                note(
                    &state,
                    key,
                    "/v1/chat/completions",
                    &model,
                    200,
                    prompt_tokens + completion_tokens,
                    started,
                    &headers,
                    mode,
                    &label,
                );
                Json(openai::completion(
                    &id,
                    &model,
                    &text,
                    &reasoning,
                    prompt_tokens,
                    completion_tokens,
                ))
                .into_response()
            }
            Err(err) => {
                note(
                    &state,
                    key,
                    "/v1/chat/completions",
                    &model,
                    code_for(&err),
                    0,
                    started,
                    &headers,
                    mode,
                    &label,
                );
                failure(&err.to_string())
            }
        };
    }
    let stream_state = state.clone();
    let stream_key = key.clone();
    let stream_model = model.clone();
    let stream_label = label.clone();
    let stream_headers = headers.clone();
    let include_usage = request.include_usage;
    let stream = ReceiverStream::new(rx).flat_map(move |event| {
        let mut frames: Vec<Event> = Vec::new();
        match event {
            TurnEvent::Delta(text) => {
                frames.push(
                    Event::default()
                        .data(openai::chunk(&id, &stream_model, &text, None).to_string()),
                );
            }
            TurnEvent::Reasoning(text) => {
                frames.push(
                    Event::default()
                        .data(openai::reasoning_chunk(&id, &stream_model, &text).to_string()),
                );
            }
            TurnEvent::Done(text) => {
                frames.push(
                    Event::default()
                        .data(openai::chunk(&id, &stream_model, "", Some("stop")).to_string()),
                );
                if include_usage {
                    frames.push(
                        Event::default().data(
                            openai::usage_chunk(
                                &id,
                                &stream_model,
                                prompt_tokens,
                                estimate_tokens(&text),
                            )
                            .to_string(),
                        ),
                    );
                }
                frames.push(Event::default().data("[DONE]"));
                note(
                    &stream_state,
                    stream_key.clone(),
                    "/v1/chat/completions",
                    &stream_model,
                    200,
                    prompt_tokens + estimate_tokens(&text),
                    started,
                    &stream_headers,
                    "stream",
                    &stream_label,
                );
            }
            TurnEvent::Failed(err) => {
                let denied = err.strip_prefix(DENIED_TAG);
                let message = match denied {
                    Some(text) => text.trim().to_string(),
                    None => clean_text(&err, "the turn failed"),
                };
                let code = if denied.is_some() { 400 } else { 502 };
                frames.push(
                    Event::default().data(json!({ "error": { "message": message } }).to_string()),
                );
                frames.push(Event::default().data("[DONE]"));
                note(
                    &stream_state,
                    stream_key.clone(),
                    "/v1/chat/completions",
                    &stream_model,
                    code,
                    0,
                    started,
                    &stream_headers,
                    "stream",
                    &stream_label,
                );
            }
        }
        futures::stream::iter(frames.into_iter().map(Ok::<Event, Infallible>))
    });
    Sse::new(stream)
        .keep_alive(KeepAlive::default())
        .into_response()
}

async fn count_tokens(
    State(state): State<Arc<BridgeState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(response) = authorised(&state, &headers).await {
        return response;
    }
    let request = match anthropic::parse(&body) {
        Ok(request) => request,
        Err(err) => return refusal(StatusCode::BAD_REQUEST, &err.to_string()),
    };
    Json(json!({ "input_tokens": estimate_tokens(&request.prompt) })).into_response()
}

async fn messages(
    State(state): State<Arc<BridgeState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let started = Instant::now();
    let secret = match authorised(&state, &headers).await {
        Ok(secret) => secret,
        Err(response) => return response,
    };
    let key = state.keys.label(&secret).await;
    let request = match anthropic::parse(&body) {
        Ok(request) => request,
        Err(err) => {
            note(
                &state,
                key,
                "/v1/messages",
                "unknown",
                400,
                0,
                started,
                &headers,
                "error",
                &Arc::new(Mutex::new(String::new())),
            );
            return refusal(StatusCode::BAD_REQUEST, &err.to_string());
        }
    };
    let id = format!("msg_{}", short_id());
    let max_tokens = request.max_tokens;
    let model = request.model.clone();
    let input_tokens = estimate_tokens(&request.prompt);
    let mode = if request.stream { "stream" } else { "json" };
    let label = Arc::new(Mutex::new(String::new()));
    let used = Arc::new(Mutex::new(model.clone()));
    let rx = start_turn(
        state.clone(),
        secret,
        request.prompt.clone(),
        request.media.clone(),
        model.clone(),
        label.clone(),
        used.clone(),
    );
    if !request.stream {
        return match collect(rx).await {
            Ok((text, reasoning)) => {
                let model = used.lock().unwrap().clone();
                let output_tokens = estimate_tokens(&text) + estimate_tokens(&reasoning);
                note(
                    &state,
                    key,
                    "/v1/messages",
                    &model,
                    200,
                    input_tokens + output_tokens,
                    started,
                    &headers,
                    mode,
                    &label,
                );
                Json(anthropic::message(
                    &id,
                    &model,
                    &text,
                    &reasoning,
                    max_tokens,
                    input_tokens,
                    output_tokens,
                ))
                .into_response()
            }
            Err(err) => {
                note(
                    &state,
                    key,
                    "/v1/messages",
                    &model,
                    code_for(&err),
                    0,
                    started,
                    &headers,
                    mode,
                    &label,
                );
                failure(&err.to_string())
            }
        };
    }
    let mut started_sse = false;
    let stream_state = state.clone();
    let stream_key = key.clone();
    let stream_model = model.clone();
    let stream_label = label.clone();
    let stream_headers = headers.clone();
    let stream = ReceiverStream::new(rx).flat_map(move |event| {
        let mut frames: Vec<Event> = Vec::new();
        match event {
            TurnEvent::Delta(text) => {
                if !started_sse {
                    started_sse = true;
                    frames.push(anthropic_event(
                        "message_start",
                        anthropic::message_start(&id, &stream_model, max_tokens, input_tokens),
                    ));
                    frames.push(anthropic_event(
                        "content_block_start",
                        anthropic::content_block_start(),
                    ));
                }
                frames.push(anthropic_event(
                    "content_block_delta",
                    anthropic::content_block_delta(&text),
                ));
            }
            TurnEvent::Done(text) => {
                frames.push(anthropic_event(
                    "content_block_stop",
                    anthropic::content_block_stop(),
                ));
                frames.push(anthropic_event(
                    "message_delta",
                    anthropic::message_delta(estimate_tokens(&text)),
                ));
                frames.push(anthropic_event("message_stop", anthropic::message_stop()));
                note(
                    &stream_state,
                    stream_key.clone(),
                    "/v1/messages",
                    &stream_model,
                    200,
                    input_tokens + estimate_tokens(&text),
                    started,
                    &stream_headers,
                    "stream",
                    &stream_label,
                );
            }
            TurnEvent::Reasoning(_) => {}
            TurnEvent::Failed(err) => {
                frames.push(anthropic_event(
                    "error",
                    anthropic::error_event(&clean_text(&err, "the turn failed")),
                ));
                note(
                    &stream_state,
                    stream_key.clone(),
                    "/v1/messages",
                    &stream_model,
                    502,
                    0,
                    started,
                    &stream_headers,
                    "stream",
                    &stream_label,
                );
            }
        }
        futures::stream::iter(frames.into_iter().map(Ok::<Event, Infallible>))
    });
    Sse::new(stream)
        .keep_alive(KeepAlive::default())
        .into_response()
}

fn anthropic_event(name: &str, payload: Value) -> Event {
    Event::default().event(name).data(payload.to_string())
}

fn short_id() -> String {
    Uuid::new_v4().simple().to_string()[..24].to_string()
}
