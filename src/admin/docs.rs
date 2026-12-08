use std::sync::Arc;
use std::time::Instant;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

use crate::bridge::server::BridgeState;

pub const SAMPLES: &str = include_str!("../../assets/docs/samples.json");

pub fn samples() -> Value {
    serde_json::from_str(SAMPLES).unwrap_or_else(|_| json!([]))
}

fn find(id: &str) -> Option<Value> {
    samples()
        .as_array()?
        .iter()
        .find(|item| item.get("id").and_then(Value::as_str) == Some(id))
        .cloned()
}

pub async fn run(state: Arc<BridgeState>, body: Value) -> Response {
    let id = body.get("id").and_then(Value::as_str).unwrap_or("");
    let Some(sample) = find(id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "unknown sample" })),
        )
            .into_response();
    };
    let admin = sample.get("auth").and_then(Value::as_str) == Some("admin");
    let key = if admin {
        state.admin_key.clone()
    } else {
        first_active(&state).await.unwrap_or_default()
    };
    let started = Instant::now();
    let (status, text) = execute(&sample, &key).await;
    let ms = started.elapsed().as_millis() as u64;
    Json(json!({ "id": id, "status": status, "ms": ms, "body": text })).into_response()
}

async fn first_active(state: &BridgeState) -> Option<String> {
    let keys = state.keys.list().await;
    keys.iter()
        .find(|key| key.status == "active")
        .map(|key| key.secret.clone())
}

async fn execute(sample: &Value, key: &str) -> (u16, String) {
    let method = sample
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or("POST");
    let path = sample
        .get("path")
        .and_then(Value::as_str)
        .unwrap_or("/v1/models");
    let port = crate::config::Config::load()
        .map(|cfg| cfg.bridge.port)
        .unwrap_or(crate::config::DEFAULT_PORT);
    let mut target = format!("http://127.0.0.1:{}{}", port, path);
    if let Some(query) = sample.get("query").and_then(Value::as_str) {
        target.push_str(query);
    }
    if sample.get("id").and_then(Value::as_str) == Some("admin_logs") {
        target.push_str("?range=24h&limit=5");
    }
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
    {
        Ok(client) => client,
        Err(err) => return (0, err.to_string()),
    };
    let mut request = match method {
        "GET" => client.get(&target),
        _ => client.post(&target),
    };
    let admin = sample.get("auth").and_then(Value::as_str) == Some("admin");
    if admin {
        request = request.header("x-admin-key", key);
    } else if let Some(extra) = sample.get("headers").and_then(Value::as_object) {
        for (name, value) in extra {
            if let Some(value) = value.as_str() {
                request = request.header(name.as_str(), value.replace("tb_live", key));
            }
        }
    } else if sample.get("id").and_then(Value::as_str) != Some("health") {
        request = request.header("authorization", format!("Bearer {}", key));
    }
    if let Some(body) = sample.get("body").and_then(Value::as_str) {
        request = request
            .header("content-type", "application/json")
            .body(body.to_string());
    }
    match request.send().await {
        Ok(response) => {
            let status = response.status().as_u16();
            let text = response.text().await.unwrap_or_default();
            (status, text)
        }
        Err(err) => (0, err.to_string()),
    }
}
