use std::path::Path;

use serde_json::{json, Value};

use crate::support::error::{AppError, AppResult};
use crate::today::client::{describe, Account};

fn http() -> AppResult<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(45))
        .build()
        .map_err(|err| AppError::http(format!("the login client could not be built: {}", err)))
}

pub async fn send_otp(web: &str, email: &str) -> AppResult<()> {
    let client = http()?;
    let url = format!("{}/api/auth/email-otp/send-verification-otp", web);
    let response = client
        .post(&url)
        .header("content-type", "application/json")
        .header("origin", web)
        .json(&json!({ "email": email, "type": "sign-in" }))
        .send()
        .await
        .map_err(|err| AppError::http(format!("the otp request failed: {}", err)))?;
    let status = response.status().as_u16();
    let text = response.text().await.unwrap_or_default();
    if status >= 400 {
        let value: Value = serde_json::from_str(&text).unwrap_or_default();
        let code = value.get("code").and_then(Value::as_str).unwrap_or("");
        if code == "auth.email_registration_blocked" {
            return Err(AppError::auth(String::from(
                "this email domain cannot be used to register on the intl region",
            )));
        }
        return Err(AppError::auth(format!(
            "the otp request was refused with status {} and {}",
            status,
            describe(&value)
        )));
    }
    Ok(())
}

pub async fn verify_otp(web: &str, email: &str, code: &str) -> AppResult<String> {
    let client = http()?;
    let url = format!("{}/api/auth/sign-in/email-otp", web);
    let response = client
        .post(&url)
        .header("content-type", "application/json")
        .header("origin", web)
        .json(&json!({ "email": email, "otp": code }))
        .send()
        .await
        .map_err(|err| AppError::http(format!("the otp verify request failed: {}", err)))?;
    let status = response.status().as_u16();
    let cookie = collect_cookie(&response);
    let text = response.text().await.unwrap_or_default();
    if status >= 400 {
        let value: Value = serde_json::from_str(&text).unwrap_or_default();
        return Err(AppError::auth(format!(
            "the otp was refused with status {} and {}",
            status,
            describe(&value)
        )));
    }
    if cookie.is_empty() {
        return Err(AppError::auth(String::from(
            "the sign in answered without a session cookie",
        )));
    }
    Ok(cookie)
}

pub async fn social_url(web: &str) -> AppResult<String> {
    let client = http()?;
    let url = format!("{}/api/auth/sign-in/social", web);
    let response = client
        .post(&url)
        .header("content-type", "application/json")
        .header("origin", web)
        .json(&json!({ "provider": "google", "callbackURL": web }))
        .send()
        .await
        .map_err(|err| AppError::http(format!("the social login request failed: {}", err)))?;
    let status = response.status().as_u16();
    let text = response.text().await.unwrap_or_default();
    if status >= 400 {
        let value: Value = serde_json::from_str(&text).unwrap_or_default();
        return Err(AppError::auth(format!(
            "the social login was refused with status {} and {}",
            status,
            describe(&value)
        )));
    }
    let value: Value = serde_json::from_str(&text)
        .map_err(|err| AppError::json(format!("the social answer was not valid json: {}", err)))?;
    let link = value.get("url").and_then(Value::as_str).unwrap_or("");
    if link.is_empty() {
        return Err(AppError::auth(String::from(
            "the social answer carried no url",
        )));
    }
    Ok(link.to_string())
}

fn collect_cookie(response: &reqwest::Response) -> String {
    let mut pairs = Vec::new();
    for header in response.headers().get_all("set-cookie") {
        let Ok(raw) = header.to_str() else {
            continue;
        };
        let head = raw.split(';').next().unwrap_or("").trim();
        if head.is_empty() {
            continue;
        }
        if let Some((name, _)) = head.split_once('=') {
            if name.trim().is_empty() {
                continue;
            }
        }
        pairs.push(head.to_string());
    }
    pairs.join("; ")
}

pub fn normalise_cookie(raw: &str) -> String {
    if raw.contains('=') {
        return raw.to_string();
    }
    format!("__Secure-better-auth.session_token={}", raw)
}

pub fn append_account(path: &Path, cookie: &str) -> AppResult<()> {
    let mut text = std::fs::read_to_string(path).unwrap_or_default();
    if !text.ends_with('\n') && !text.is_empty() {
        text.push('\n');
    }
    text.push_str(&normalise_cookie(cookie));
    text.push('\n');
    std::fs::write(path, text)
        .map_err(|err| AppError::io(format!("{} could not be written: {}", path.display(), err)))
}

pub fn device_id(cookie: &str) -> String {
    let digest = crate::today::client::stable_hash(cookie.as_bytes());
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        (digest >> 32) as u32,
        (digest >> 16) as u16,
        digest as u16,
        (digest >> 48) as u16,
        digest & 0xffff_ffff_ffff
    )
}

pub async fn resolve_uid(client: &crate::today::Client, account: &Account) -> AppResult<String> {
    let value = client.get(account, "/v1/users/me", &[]).await?;
    let data = crate::today::client::unwrap_data(&value);
    let user = data.get("user").unwrap_or(data);
    let uid = user
        .get("id")
        .or_else(|| user.get("userId"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if uid.is_empty() {
        return Err(AppError::auth(String::from(
            "the profile answer carried no user id",
        )));
    }
    Ok(uid.to_string())
}

pub async fn rewrite_accounts(
    path: &Path,
    pool: &tokio::sync::RwLock<Vec<std::sync::Arc<Account>>>,
) -> AppResult<()> {
    let rows = {
        let guard = pool.read().await;
        guard
            .iter()
            .map(|account| {
                if account.is_oauth() {
                    account.oauth_line()
                } else {
                    account.cookie.clone()
                }
            })
            .collect::<Vec<String>>()
    };
    let mut text = String::new();
    for row in rows {
        text.push_str(&row);
        text.push('\n');
    }
    std::fs::write(path, text)
        .map_err(|err| AppError::io(format!("{} could not be written: {}", path.display(), err)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bare_token_gains_the_cookie_name() {
        assert_eq!(
            normalise_cookie("abc123"),
            "__Secure-better-auth.session_token=abc123"
        );
    }

    #[test]
    fn a_full_cookie_line_is_kept_as_it_is() {
        assert_eq!(normalise_cookie("a=b; c=d"), "a=b; c=d");
    }

    #[test]
    fn blank_lines_and_comment_lines_are_skipped() {
        let text = "\n# note\nabc\n";
        let rows: Vec<&str> = text
            .lines()
            .map(|row| row.trim())
            .filter(|row| !row.is_empty() && !row.starts_with('#'))
            .collect();
        assert_eq!(rows.len(), 1);
    }

    #[test]
    fn the_device_id_is_stable_for_the_same_cookie() {
        assert_eq!(device_id("abc"), device_id("abc"));
        assert_ne!(device_id("abc"), device_id("abd"));
    }
}
