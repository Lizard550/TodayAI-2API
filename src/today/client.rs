use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use reqwest::header::{
    HeaderMap, HeaderValue, ACCEPT, ACCEPT_LANGUAGE, AUTHORIZATION, CONTENT_TYPE, COOKIE, ORIGIN,
    USER_AGENT,
};
use reqwest::{Client as Http, Method, StatusCode};
use serde_json::{json, Value};

use crate::config::{self, Config, APP_VERSION, CLIENT_PLATFORM, CLIENT_TIMEZONE};
use crate::net::Proxy;
use crate::support::error::{AppError, AppResult};

pub struct Account {
    pub cookie: String,
    pub device_id: String,
    pub uid: String,
    pub proxy: Option<String>,
    oauth: Option<crate::today::oauth::Tokens>,
    token: Mutex<Option<(String, Instant)>>,
    cooldown: Mutex<Option<Instant>>,
}

impl Account {
    pub fn new(cookie: String, device_id: String, uid: String, proxy: Option<String>) -> Self {
        Account {
            cookie,
            device_id,
            uid,
            proxy,
            oauth: None,
            token: Mutex::new(None),
            cooldown: Mutex::new(None),
        }
    }

    pub fn from_tokens(
        tokens: crate::today::oauth::Tokens,
        device_id: String,
        proxy: Option<String>,
    ) -> Self {
        Account::from_tokens_with_uid(tokens, device_id, String::new(), proxy)
    }

    pub fn from_tokens_with_uid(
        tokens: crate::today::oauth::Tokens,
        device_id: String,
        uid: String,
        proxy: Option<String>,
    ) -> Self {
        Account {
            cookie: String::new(),
            device_id,
            uid,
            proxy,
            oauth: Some(tokens),
            token: Mutex::new(None),
            cooldown: Mutex::new(None),
        }
    }

    pub fn is_oauth(&self) -> bool {
        self.oauth.is_some()
    }

    pub fn oauth_tokens(&self) -> Option<&crate::today::oauth::Tokens> {
        self.oauth.as_ref()
    }

    pub fn oauth_line(&self) -> String {
        match self.oauth.as_ref() {
            Some(tokens) => crate::today::oauth::encode(tokens),
            None => String::new(),
        }
    }

    pub fn masked(&self) -> String {
        if let Some(tokens) = self.oauth.as_ref() {
            let chars: Vec<char> = tokens.access.chars().collect();
            let tail: String = chars[chars.len().saturating_sub(6)..].iter().collect();
            let label = if self.uid.is_empty() {
                String::from("pending")
            } else {
                self.uid.clone()
            };
            return format!("{} ...{}", label, tail);
        }
        let token = self
            .cookie
            .split(';')
            .map(|part| part.trim())
            .find(|part| part.starts_with("__Secure-better-auth.session_token="))
            .and_then(|part| part.split_once('=').map(|pair| pair.1.to_string()))
            .unwrap_or_else(|| self.cookie.clone());
        let chars: Vec<char> = token.chars().collect();
        let tail: String = chars[chars.len().saturating_sub(6)..].iter().collect();
        let label = if self.uid.is_empty() {
            String::from("pending")
        } else {
            self.uid.clone()
        };
        format!("{} ...{}", label, tail)
    }

    pub fn is_cooling(&self) -> bool {
        match *self.cooldown.lock().unwrap() {
            Some(until) => Instant::now() < until,
            None => false,
        }
    }

    pub fn cool_down(&self, seconds: u64) {
        let mut guard = self.cooldown.lock().unwrap();
        *guard = Some(Instant::now() + Duration::from_secs(seconds));
    }

    fn cached_token(&self) -> Option<String> {
        let guard = self.token.lock().unwrap();
        match guard.as_ref() {
            Some((token, expires)) if Instant::now() + Duration::from_secs(60) < *expires => {
                Some(token.clone())
            }
            _ => None,
        }
    }

    fn store_token(&self, token: String, expires: Instant) {
        *self.token.lock().unwrap() = Some((token, expires));
    }

    pub(crate) fn drop_token(&self) {
        *self.token.lock().unwrap() = None;
    }
}

pub struct Client {
    cfg: Config,
    http: HashMap<String, Http>,
    proxies: Vec<Proxy>,
}

impl Client {
    pub fn new(cfg: Config, proxies: &[Proxy]) -> AppResult<Client> {
        let mut http = HashMap::new();
        let direct = build_http(None)?;
        http.insert(String::new(), direct);
        for proxy in proxies {
            http.entry(proxy.url.clone())
                .or_insert(build_http(Some(&proxy.url))?);
        }
        Ok(Client {
            cfg,
            http,
            proxies: proxies.to_vec(),
        })
    }

    pub fn http_for(&self, account: &Account) -> &Http {
        let key = account.proxy.clone().unwrap_or_default();
        self.http
            .get(&key)
            .unwrap_or_else(|| self.http.get("").unwrap())
    }

    pub fn proxy_for(&self, index: usize) -> Option<String> {
        if self.proxies.is_empty() {
            return None;
        }
        if !self.cfg.settings.round_robin_proxy {
            return Some(self.proxies[0].url.clone());
        }
        let slot = match self.cfg.settings.sticky_uses_per_proxy {
            0 => index,
            size => index / size as usize,
        };
        crate::net::pick(&self.proxies, slot).map(|proxy| proxy.url.clone())
    }

    pub(crate) fn base_headers(&self, json_body: bool) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("en-US"));
        if json_body {
            headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        }
        headers
    }

    pub(crate) fn app_headers(&self, account: &Account, headers: &mut HeaderMap) {
        if let Ok(value) = HeaderValue::from_str(&APP_VERSION) {
            headers.insert("X-App-Version", value);
        }
        if let Ok(value) = HeaderValue::from_str(&CLIENT_PLATFORM) {
            headers.insert("X-Client-Platform", value);
        }
        if let Ok(value) = HeaderValue::from_str(&account.device_id) {
            headers.insert("X-Device-Id", value);
        }
        if let Ok(value) = HeaderValue::from_str(&CLIENT_TIMEZONE) {
            headers.insert("X-Timezone", value);
        }
        if let Ok(value) = HeaderValue::from_str(&self.cfg.user_agent()) {
            headers.insert(USER_AGENT, value);
        }
        if let Ok(value) = HeaderValue::from_str(&config::web_origin()) {
            headers.insert(ORIGIN, value);
        }
    }

    pub async fn token(&self, account: &Account) -> AppResult<String> {
        if let Some(token) = account.cached_token() {
            return Ok(token);
        }
        if let Some(tokens) = account.oauth_tokens() {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|span| span.as_secs())
                .unwrap_or(0);
            if tokens.expires_at > now + 120 {
                let access = tokens.access.clone();
                let left = tokens.expires_at - now;
                account.store_token(access.clone(), Instant::now() + Duration::from_secs(left));
                return Ok(access);
            }
            if tokens.refresh.is_empty() {
                return Err(AppError::auth(String::from(
                    "the oauth access token expired and no refresh token was stored",
                )));
            }
            let fresh = crate::today::oauth::refresh(&tokens.refresh).await?;
            let left = fresh.expires_at.saturating_sub(now);
            let access = fresh.access.clone();
            account.store_token(access.clone(), Instant::now() + Duration::from_secs(left));
            crate::today::oauth::save_refreshed(account, &fresh).await;
            return Ok(access);
        }
        if account.cookie.trim().is_empty() {
            return Err(AppError::auth(String::from(
                "the account carries neither a cookie nor an oauth token",
            )));
        }
        let body = json!({
            "audience": config::token_audience(),
            "expiresIn": 3600
        });
        let mut last = String::from("the token endpoint was not reached");
        for endpoint in [
            format!("{}/api/token", config::web_origin()),
            format!("{}/api/token", config::token_audience()),
        ] {
            let mut headers = self.base_headers(true);
            self.app_headers(account, &mut headers);
            if let Ok(value) = HeaderValue::from_str(&account.cookie) {
                headers.insert(COOKIE, value);
            }
            let response = self
                .http_for(account)
                .post(&endpoint)
                .headers(headers)
                .json(&body)
                .send()
                .await;
            let response = match response {
                Ok(response) => response,
                Err(err) => {
                    last = format!("the token endpoint refused the connection: {}", err);
                    continue;
                }
            };
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            if status == StatusCode::NOT_FOUND {
                last = String::from("no token endpoint answered");
                continue;
            }
            if !status.is_success() {
                if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
                    return Err(AppError::auth(format!(
                        "the token endpoint rejected the session cookie with status {}",
                        status.as_u16()
                    )));
                }
                let value: Value = serde_json::from_str(&text).unwrap_or_default();
                last = format!(
                    "the token endpoint answered status {} and {}",
                    status.as_u16(),
                    describe(&value)
                );
                continue;
            }
            let parsed: Value = serde_json::from_str(&text).map_err(|err| {
                AppError::json(format!("the token response was not valid json: {}", err))
            })?;
            let token = parsed
                .get("token")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if token.is_empty() {
                last = String::from("the token response carried no token field");
                continue;
            }
            let expires = expiry_of(&token, &parsed);
            account.store_token(token.clone(), expires);
            return Ok(token);
        }
        Err(AppError::auth(last))
    }

    pub async fn api(
        &self,
        account: &Account,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<Value>,
    ) -> AppResult<(u16, Value)> {
        let mut refreshed = false;
        loop {
            let token = self.token(account).await?;
            let mut url = format!("{}{}", config::api_origin(), path);
            if !query.is_empty() {
                let pairs: Vec<String> = query
                    .iter()
                    .map(|(key, value)| {
                        format!(
                            "{}={}",
                            urlencoding::encode(key),
                            urlencoding::encode(value)
                        )
                    })
                    .collect();
                url = format!("{}?{}", url, pairs.join("&"));
            }
            let mut headers = self.base_headers(body.is_some());
            self.app_headers(account, &mut headers);
            if let Ok(value) = HeaderValue::from_str(&format!("Bearer {}", token)) {
                headers.insert(AUTHORIZATION, value);
            }
            if !account.uid.is_empty() {
                if let Ok(value) = HeaderValue::from_str(&account.uid) {
                    headers.insert("X-User-Id", value);
                }
            }
            let mut request = self
                .http_for(account)
                .request(method.clone(), &url)
                .headers(headers);
            if let Some(payload) = &body {
                request = request.json(payload);
            }
            let response = request.send().await.map_err(|err| {
                AppError::http(format!("the api call to {} failed: {}", path, err))
            })?;
            let status = response.status().as_u16();
            let text = response.text().await.unwrap_or_default();
            if status == 401 && !refreshed {
                refreshed = true;
                account.drop_token();
                continue;
            }
            let value = if text.trim().is_empty() {
                json!({})
            } else {
                serde_json::from_str(&text).unwrap_or_else(|_| json!({ "raw": snippet(&text) }))
            };
            return Ok((status, value));
        }
    }

    pub async fn get(
        &self,
        account: &Account,
        path: &str,
        query: &[(&str, String)],
    ) -> AppResult<Value> {
        let (status, value) = self.api(account, Method::GET, path, query, None).await?;
        if status >= 400 {
            return Err(AppError::upstream(format!(
                "the api answered {} for {} with {}",
                status,
                path,
                describe(&value)
            )));
        }
        Ok(value)
    }

    pub async fn post(
        &self,
        account: &Account,
        path: &str,
        body: Value,
    ) -> AppResult<(u16, Value)> {
        self.api(account, Method::POST, path, &[], Some(body)).await
    }

    pub async fn put(&self, account: &Account, path: &str, body: Value) -> AppResult<(u16, Value)> {
        self.api(account, Method::PUT, path, &[], Some(body)).await
    }
}

fn build_http(proxy: Option<&str>) -> AppResult<Http> {
    let mut builder = Http::builder()
        .timeout(Duration::from_secs(60))
        .connect_timeout(Duration::from_secs(20));
    if let Some(url) = proxy {
        let configured = reqwest::Proxy::all(url).map_err(|err| {
            AppError::config(format!("the proxy entry could not be used: {}", err))
        })?;
        builder = builder.proxy(configured);
    }
    builder
        .build()
        .map_err(|err| AppError::http(format!("the http client could not be built: {}", err)))
}

pub fn snippet(text: &str) -> String {
    let trimmed = text.trim();
    let take: String = trimmed.chars().take(160).collect();
    crate::support::log::clean_text(&take, "an empty body")
}

pub fn describe(value: &Value) -> String {
    if let Some(code) = value.get("code").and_then(Value::as_str) {
        return crate::support::log::clean_text(code, "an unknown code");
    }
    if let Some(error) = value.get("error").and_then(Value::as_str) {
        return crate::support::log::clean_text(error, "an unknown error");
    }
    if let Some(message) = value.get("message").and_then(Value::as_str) {
        return crate::support::log::clean_text(message, "an unknown message");
    }
    String::from("an unknown answer")
}

fn expiry_of(token: &str, body: &Value) -> Instant {
    if let Some(claims) = jwt_claims(token) {
        if let Some(exp) = claims.get("exp").and_then(Value::as_u64) {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|item| item.as_secs())
                .unwrap_or(0);
            if exp > now {
                return Instant::now() + Duration::from_secs(exp - now);
            }
        }
    }
    let expires_in = body.get("expiresIn").and_then(Value::as_u64).unwrap_or(540);
    Instant::now() + Duration::from_secs(expires_in)
}

pub fn jwt_claims(token: &str) -> Option<Value> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    let payload = base64_url_decode(parts[1])?;
    serde_json::from_slice(&payload).ok()
}

fn base64_url_decode(input: &str) -> Option<Vec<u8>> {
    let mut buffer: u32 = 0;
    let mut bits = 0;
    let mut out = Vec::new();
    for ch in input.chars() {
        let value = match ch {
            'A'..='Z' => ch as u32 - 'A' as u32,
            'a'..='z' => ch as u32 - 'a' as u32 + 26,
            '0'..='9' => ch as u32 - '0' as u32 + 52,
            '-' | '+' => 62,
            '_' | '/' => 63,
            '=' => break,
            _ => return None,
        };
        buffer = (buffer << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8 & 0xff);
        }
    }
    Some(out)
}

pub fn unwrap_data(value: &Value) -> &Value {
    value.get("data").unwrap_or(value)
}

pub fn stable_hash(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_jwt_payload_is_read_without_the_signature() {
        let token = "eyJhbGciOiJIUzI1NiJ9.eyJleHAiOjQxMDI0NDQ4MDAsInN1YiI6ImFiYyJ9.c2ln";
        let claims = jwt_claims(token).unwrap();
        assert_eq!(claims.get("sub").unwrap().as_str().unwrap(), "abc");
    }

    #[test]
    fn a_opaque_token_has_no_claims() {
        assert!(jwt_claims("opaque-token-value").is_none());
    }

    #[test]
    fn the_envelope_is_unwrapped_from_the_data_field() {
        let value = json!({ "data": { "items": [] } });
        assert!(unwrap_data(&value).get("items").is_some());
    }
}
