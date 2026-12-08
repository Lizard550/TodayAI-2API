use serde_json::{json, Value};

use crate::support::error::{AppError, AppResult};
use crate::support::hash;

pub const CLIENT_ID: &str = "Bh2VwEojzfuJw4kBGuLQf3wxGEoupUnx";
pub const REDIRECT_URI: &str = "today-connector://auth/callback";
pub const SCOPE: &str = "openid profile email offline_access";

fn http() -> AppResult<reqwest::Client> {
    reqwest::Client::builder()
        .build()
        .map_err(|err| AppError::http(format!("the http layer could not start: {}", err)))
}

pub fn verifier() -> String {
    let bytes: Vec<u8> = (0..32).map(|_| rand::random::<u8>()).collect();
    hash::base64_url(&bytes)
}

pub fn authorize_url(verifier: &str) -> String {
    let query = [
        format!("client_id={}", CLIENT_ID),
        format!("redirect_uri={}", urlencoding::encode(REDIRECT_URI)),
        String::from("response_type=code"),
        format!("scope={}", urlencoding::encode(SCOPE)),
        String::from("code_challenge_method=S256"),
        format!("code_challenge={}", hash::challenge(verifier)),
        String::from("idp_hint=google"),
        String::from("prompt=login"),
        format!(
            "resource={}",
            urlencoding::encode(&crate::config::token_audience())
        ),
    ];
    format!(
        "{}/api/auth/oauth2/authorize?{}",
        crate::config::web_origin(),
        query.join("&")
    )
}

pub fn code_from(input: &str) -> Option<String> {
    let raw = input.trim();
    if raw.is_empty() {
        return None;
    }
    let after_code = match raw.split_once("code=") {
        Some((_, rest)) => rest,
        None => raw,
    };
    let code = after_code
        .split('&')
        .next()
        .unwrap_or(after_code)
        .trim()
        .to_string();
    if code.is_empty() || code.contains("error=") {
        return None;
    }
    Some(code)
}

#[derive(Clone)]
pub struct Tokens {
    pub access: String,
    pub refresh: String,
    pub expires_at: u64,
}

fn read_tokens(value: &Value) -> Option<Tokens> {
    let access = value
        .get("access_token")
        .and_then(Value::as_str)
        .or_else(|| value.get("token").and_then(Value::as_str))?
        .to_string();
    let refresh = value
        .get("refresh_token")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let lifetime = value
        .get("expires_in")
        .and_then(Value::as_u64)
        .unwrap_or(3600);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|span| span.as_secs())
        .unwrap_or(0);
    Some(Tokens {
        access,
        refresh,
        expires_at: now + lifetime,
    })
}

async fn post_form(body: Vec<(String, String)>) -> AppResult<Value> {
    let url = format!("{}/api/auth/oauth2/token", crate::config::web_origin());
    let response = http()?
        .post(&url)
        .header("content-type", "application/x-www-form-urlencoded")
        .header("origin", crate::config::web_origin())
        .form(&body)
        .send()
        .await
        .map_err(|err| {
            AppError::http(format!(
                "the token endpoint refused the connection: {}",
                err
            ))
        })?;
    let status = response.status().as_u16();
    let text = response.text().await.unwrap_or_default();
    let value: Value = serde_json::from_str(&text).unwrap_or_else(|_| json!({}));
    if status >= 400 {
        return Err(AppError::auth(format!(
            "the token endpoint answered status {} and {}",
            status,
            crate::today::client::describe(&value)
        )));
    }
    Ok(value)
}

pub async fn exchange(code: &str, verifier: &str) -> AppResult<Tokens> {
    let value = post_form(vec![
        (
            String::from("grant_type"),
            String::from("authorization_code"),
        ),
        (String::from("code"), code.to_string()),
        (String::from("client_id"), String::from(CLIENT_ID)),
        (String::from("redirect_uri"), String::from(REDIRECT_URI)),
        (String::from("code_verifier"), verifier.to_string()),
    ])
    .await?;
    read_tokens(&value)
        .ok_or_else(|| AppError::auth(String::from("the token answer carried no access token")))
}

pub async fn refresh(refresh_token: &str) -> AppResult<Tokens> {
    let value = post_form(vec![
        (String::from("grant_type"), String::from("refresh_token")),
        (String::from("refresh_token"), refresh_token.to_string()),
        (String::from("client_id"), String::from(CLIENT_ID)),
    ])
    .await?;
    read_tokens(&value)
        .ok_or_else(|| AppError::auth(String::from("the refresh answer carried no access token")))
}

pub fn encode(tokens: &Tokens) -> String {
    format!(
        "oauth|{}|{}|{}",
        tokens.access, tokens.refresh, tokens.expires_at
    )
}

pub fn decode(line: &str) -> Option<Tokens> {
    let rest = line.strip_prefix("oauth|")?;
    let mut parts = rest.split('|');
    let access = parts.next()?.to_string();
    let refresh = parts.next().unwrap_or("").to_string();
    let expires_at = parts
        .next()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);
    if access.is_empty() {
        return None;
    }
    Some(Tokens {
        access,
        refresh,
        expires_at,
    })
}

pub async fn save_refreshed(account: &crate::today::client::Account, tokens: &Tokens) {
    let path = std::path::Path::new(crate::support::consts::DATA_FILE);
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let old_line = account.oauth_line();
    if old_line.is_empty() {
        return;
    }
    let new_line = encode(tokens);
    let mut out = String::new();
    let mut swapped = false;
    for row in text.lines() {
        if row.trim() == old_line {
            out.push_str(&new_line);
            out.push('\n');
            swapped = true;
        } else {
            out.push_str(row);
            out.push('\n');
        }
    }
    if swapped {
        let _ = std::fs::write(path, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pasted_callback_link_yields_its_code() {
        assert_eq!(
            code_from("today-connector://auth/callback?code=abc123&state=xyz").as_deref(),
            Some("abc123")
        );
        assert_eq!(code_from("abc123").as_deref(), Some("abc123"));
        assert_eq!(
            code_from("today-connector://auth/callback?error=access_denied"),
            None
        );
        assert_eq!(code_from("   "), None);
    }

    #[test]
    fn a_token_line_survives_a_round_trip() {
        let tokens = Tokens {
            access: String::from("at-value"),
            refresh: String::from("rt-value"),
            expires_at: 1796600000,
        };
        let line = encode(&tokens);
        let back = decode(&line).unwrap();
        assert_eq!(back.access, "at-value");
        assert_eq!(back.refresh, "rt-value");
        assert_eq!(back.expires_at, 1796600000);
        assert!(decode("__Secure-better-auth.session_token=abc").is_none());
    }

    #[test]
    fn the_authorize_link_carries_the_known_client_and_callback() {
        let verifier = verifier();
        let link = authorize_url(&verifier);
        assert!(link.contains(CLIENT_ID));
        assert!(link.contains("code_challenge_method=S256"));
        assert!(link.contains(&hash::challenge(&verifier)));
        assert!(link.contains("today-connector%3A%2F%2Fauth%2Fcallback"));
        assert!(link.contains("idp_hint=google"));
    }
}
