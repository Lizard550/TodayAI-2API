use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::json;
use tower::ServiceExt;

use crate::admin::keys::{self, Key, Ledger, Quota};
use crate::bridge::server::{router, BridgeState};
use crate::config::Config;
use crate::net::Proxy;
use crate::today::Client;

async fn state_with_key() -> (Arc<BridgeState>, String, std::path::PathBuf) {
    let path = std::env::temp_dir().join(format!("tbrouter_{}.json", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let ledger = Arc::new(Ledger::load(&path).unwrap());
    let secret = keys::new_secret();
    let now = keys::now_secs();
    ledger
        .add(Key {
            id: keys::new_id(),
            secret: secret.clone(),
            name: String::from("test"),
            status: String::from("active"),
            rpm: 0,
            quota: Quota::default(),
            created: now,
        })
        .await
        .unwrap();
    let mut config = Config::default();
    config.admin_key = String::from("admin-secret");
    let client = Client::new(config.clone(), &[] as &[Proxy]).unwrap();
    let state = Arc::new(BridgeState::new(
        Arc::new(config),
        Arc::new(client),
        Vec::new(),
        ledger,
    ));
    (state, secret, path)
}

#[tokio::test]
async fn the_health_route_answers_without_a_key() {
    let (state, _, path) = state_with_key().await;
    let response = router(state)
        .oneshot(
            Request::builder()
                .uri("/healthz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["service"], "todaybridge");
    assert!(value["version"].as_str().unwrap().len() > 3);
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn the_readiness_route_reports_an_empty_pool() {
    let (state, _, path) = state_with_key().await;
    let response = router(state)
        .oneshot(
            Request::builder()
                .uri("/readyz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn the_token_counter_answers_for_a_message_body() {
    let (state, secret, path) = state_with_key().await;
    let body = json!({
        "model": "today-auto",
        "max_tokens": 64,
        "messages": [{ "role": "user", "content": "count these words for me" }]
    })
    .to_string();
    let response = router(state)
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/messages/count_tokens")
                .header("x-api-key", secret)
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert!(value["input_tokens"].as_u64().unwrap() > 0);
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn the_panel_is_served_without_a_key() {
    let (state, _, path) = state_with_key().await;
    let response = router(state)
        .oneshot(
            Request::builder()
                .uri("/admin")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("Bridge admin"));
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn a_request_without_a_key_is_refused() {
    let (state, _, path) = state_with_key().await;
    let response = router(state)
        .oneshot(
            Request::builder()
                .uri("/v1/models")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn a_revoked_key_is_refused_with_its_own_message() {
    let (state, secret, path) = state_with_key().await;
    let id = state.keys.list().await[0].id.clone();
    state.keys.set_status(&id, "revoked").await.unwrap();
    let response = router(state)
        .oneshot(
            Request::builder()
                .uri("/v1/models")
                .header("authorization", format!("Bearer {}", secret))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn the_admin_route_needs_the_admin_key() {
    let (state, secret, path) = state_with_key().await;
    let response = router(state)
        .oneshot(
            Request::builder()
                .uri("/admin/keys")
                .header("x-admin-key", secret)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn the_admin_route_lists_keys_for_the_admin() {
    let (state, _, path) = state_with_key().await;
    let response = router(state)
        .oneshot(
            Request::builder()
                .uri("/admin/keys")
                .header("x-admin-key", "admin-secret")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["keys"].as_array().unwrap().len(), 1);
    assert!(value["keys"][0]["secret_masked"]
        .as_str()
        .unwrap()
        .contains("sk-today"));
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn the_key_routes_read_the_id_from_the_path() {
    let (state, _, path) = state_with_key().await;
    let id = state.keys.list().await[0].id.clone();
    let response = router(state.clone())
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/admin/keys/{}", id))
                .header("x-admin-key", "admin-secret")
                .header("content-type", "application/json")
                .body(Body::from(json!({ "status": "revoked" }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(state.keys.list().await[0].status, "revoked");

    let response = router(state.clone())
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/admin/keys/{}/topup", id))
                .header("x-admin-key", "admin-secret")
                .header("content-type", "application/json")
                .body(Body::from(json!({ "tokens": "500K" }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(state.keys.list().await[0].quota.tokens, 500_000);

    let response = router(state.clone())
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/admin/keys/{}", id))
                .header("x-admin-key", "admin-secret")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(state.keys.list().await.is_empty());
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn a_chat_request_without_messages_is_a_bad_request() {
    let (state, secret, path) = state_with_key().await;
    let body = json!({ "model": "today-auto" }).to_string();
    let response = router(state)
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/chat/completions")
                .header("authorization", format!("Bearer {}", secret))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn an_anthropic_request_without_accounts_fails_cleanly() {
    let (state, secret, path) = state_with_key().await;
    let body = json!({ "messages": [{ "role": "user", "content": "hi" }] }).to_string();
    let response = router(state)
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/messages")
                .header("x-api-key", secret)
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
    let _ = std::fs::remove_file(path);
}

async fn state_with_pool(settings: crate::config::Settings, size: usize) -> Arc<BridgeState> {
    let path = std::env::temp_dir().join(format!("tbpool_{}.json", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let ledger = Arc::new(Ledger::load(&path).unwrap());
    let mut config = Config::default();
    config.admin_key = String::from("admin-secret");
    config.settings = settings;
    let client = Client::new(config.clone(), &[] as &[Proxy]).unwrap();
    let accounts: Vec<Arc<crate::today::client::Account>> = (0..size)
        .map(|index| {
            Arc::new(crate::today::client::Account::new(
                format!("cookie-{}", index),
                format!("device-{}", index),
                format!("user-{}", index),
                None,
            ))
        })
        .collect();
    Arc::new(BridgeState::new(
        Arc::new(config),
        Arc::new(client),
        accounts,
        ledger,
    ))
}

#[tokio::test]
async fn a_round_robin_pool_moves_to_the_next_account() {
    let state = state_with_pool(crate::config::Settings::default(), 2).await;
    let first = state.pick_account_at("key-a", &[], None).await.unwrap();
    let second = state.pick_account_at("key-a", &[], None).await.unwrap();
    let third = state.pick_account_at("key-a", &[], None).await.unwrap();
    assert_ne!(first.masked(), second.masked());
    assert_eq!(first.masked(), third.masked());
}

#[tokio::test]
async fn a_round_robin_pool_spreads_sticky_chats_across_accounts() {
    let mut settings = crate::config::Settings::default();
    settings.round_robin_accounts = true;
    settings.sticky_chats_per_account = 1;
    let state = state_with_pool(settings, 2).await;
    let a = state.pick_account_at("key-a", &[], None).await.unwrap();
    let b = state.pick_account_at("key-a", &[], None).await.unwrap();
    let c = state.pick_account_at("key-a", &[], None).await.unwrap();
    assert_ne!(a.masked(), b.masked());
    assert_eq!(a.masked(), c.masked());
}

#[tokio::test]
async fn a_retry_keeps_the_account_chosen_for_the_turn() {
    let mut settings = crate::config::Settings::default();
    settings.round_robin_accounts = true;
    settings.sticky_chats_per_account = 1;
    let state = state_with_pool(settings, 2).await;
    let seed = state.slot_for("key-a").await;
    let first = state
        .pick_account_at("key-a", &[], Some(seed))
        .await
        .unwrap();
    let second = state
        .pick_account_at("key-a", &[], Some(seed))
        .await
        .unwrap();
    assert_eq!(first.masked(), second.masked());
}

#[tokio::test]
async fn a_sticky_pool_keeps_one_account_for_the_given_chats() {
    let mut settings = crate::config::Settings::default();
    settings.round_robin_accounts = false;
    settings.sticky_chats_per_account = 2;
    let state = state_with_pool(settings, 2).await;
    let a = state.pick_account_at("key-a", &[], None).await.unwrap();
    let b = state.pick_account_at("key-a", &[], None).await.unwrap();
    let c = state.pick_account_at("key-a", &[], None).await.unwrap();
    assert_eq!(a.masked(), b.masked());
    assert_ne!(a.masked(), c.masked());
}

#[tokio::test]
async fn a_second_key_sticks_to_its_own_account() {
    let mut settings = crate::config::Settings::default();
    settings.round_robin_accounts = false;
    settings.sticky_chats_per_account = 3;
    let state = state_with_pool(settings, 2).await;
    let a = state.pick_account_at("key-a", &[], None).await.unwrap();
    let b = state.pick_account_at("key-b", &[], None).await.unwrap();
    assert_eq!(a.masked(), b.masked());
}

fn proxy_client(settings: crate::config::Settings) -> Client {
    let mut config = Config::default();
    config.settings = settings;
    let list = [
        Proxy {
            url: String::from("http://u:p@127.0.0.1:1080"),
        },
        Proxy {
            url: String::from("http://u:p@127.0.0.2:1080"),
        },
    ];
    Client::new(config, &list).unwrap()
}

#[test]
fn a_proxy_pool_can_be_rotated_per_account() {
    let client = proxy_client(crate::config::Settings::default());
    let first = client.proxy_for(0).unwrap();
    let second = client.proxy_for(1).unwrap();
    assert_ne!(first, second);
    assert_eq!(client.proxy_for(2).unwrap(), first);
}

#[test]
fn a_sticky_proxy_pool_reuses_one_proxy_for_the_given_accounts() {
    let mut settings = crate::config::Settings::default();
    settings.sticky_uses_per_proxy = 2;
    let client = proxy_client(settings);
    assert_eq!(client.proxy_for(0).unwrap(), client.proxy_for(1).unwrap());
    assert_ne!(client.proxy_for(0).unwrap(), client.proxy_for(2).unwrap());
}

#[test]
fn a_fixed_proxy_is_used_for_every_account() {
    let mut settings = crate::config::Settings::default();
    settings.round_robin_proxy = false;
    let client = proxy_client(settings);
    assert_eq!(client.proxy_for(0).unwrap(), client.proxy_for(3).unwrap());
}

#[tokio::test]
async fn an_account_in_cooldown_is_skipped_for_the_next_turn() {
    let state = state_with_pool(crate::config::Settings::default(), 2).await;
    let first = state.pick_account_at("key-a", &[], None).await.unwrap();
    first.cool_down(600);
    let second = state.pick_account_at("key-a", &[], None).await.unwrap();
    assert_ne!(first.masked(), second.masked());
}

#[test]
fn a_quota_rejection_is_told_apart_from_other_upstream_errors() {
    let quota = crate::support::error::AppError::upstream(String::from(
        "the chat api refused the turn with status 429 and quota_denied",
    ));
    let other = crate::support::error::AppError::upstream(String::from(
        "the chat api refused the turn with status 500 and server_error",
    ));
    assert!(quota.is_quota());
    assert!(!other.is_quota());
}
