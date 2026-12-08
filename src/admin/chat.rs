use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

use crate::bridge::server::BridgeState;

fn port() -> u16 {
    crate::config::Config::load()
        .map(|cfg| cfg.bridge.port)
        .unwrap_or(crate::config::DEFAULT_PORT)
}

async fn first_active(state: &BridgeState) -> Option<String> {
    state
        .keys
        .list()
        .await
        .iter()
        .find(|key| key.status == "active")
        .map(|key| key.secret.clone())
}

pub async fn models(state: Arc<BridgeState>) -> Response {
    Json(json!({ "models": state.model_list().await })).into_response()
}

pub async fn send(state: Arc<BridgeState>, body: Value) -> Response {
    if state.pool.read().await.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": { "message": "no account is loaded, add one on the Accounts page" } })),
        )
            .into_response();
    }
    let Some(secret) = first_active(&state).await else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": { "message": "no active key yet, create one in Keys" } })),
        )
            .into_response();
    };
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(300))
        .build()
    {
        Ok(client) => client,
        Err(err) => return failure(&err.to_string()),
    };
    let target = format!("http://127.0.0.1:{}/v1/chat/completions", port());
    let response = match client
        .post(&target)
        .header("authorization", format!("Bearer {}", secret))
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await
    {
        Ok(response) => response,
        Err(err) => return failure(&err.to_string()),
    };
    let status = response.status();
    let kind = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("text/event-stream; charset=utf-8")
        .to_string();
    let stream = response.bytes_stream();
    let mut builder = Response::builder().status(status).header(header::CONTENT_TYPE, kind);
    builder = builder.header("cache-control", "no-cache");
    builder
        .body(Body::from_stream(stream))
        .unwrap_or_else(|_| failure("the stream could not be opened"))
}

fn failure(message: &str) -> Response {
    (
        StatusCode::BAD_GATEWAY,
        Json(json!({ "error": { "message": message } })),
    )
        .into_response()
}
