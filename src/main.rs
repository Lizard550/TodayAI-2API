mod admin;
mod bridge;
mod config;
mod net;
mod support;
mod today;

use std::path::Path;
use std::sync::Arc;

use clap::{Parser, Subcommand};

use crate::admin::keys::{self, Key, Ledger, Quota};
use crate::config::{Config, DEFAULT_PORT};
use crate::support::consts::{DATA_FILE, KEYS_FILE, LOGIN_STATE, PROXY_FILE};
use crate::support::log::{arm, lg, lr, ly, mask_secret};
use crate::today::auth;
use crate::today::chat::Turn;
use crate::today::client::Account;
use crate::today::Client;

#[derive(Parser)]
#[command(
    name = "todaybridge",
    version,
    about = "OpenAI and Anthropic compatible bridge for Today"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Run,
    Probe,
    Trace {
        text: String,
    },
    Key {
        #[command(subcommand)]
        action: KeyAction,
    },
    Login {
        #[arg(long)]
        email: Option<String>,
        #[arg(long)]
        oauth: bool,
        #[arg(long)]
        cookie: Option<String>,
    },
    LoginPoll {
        #[arg(long)]
        code: String,
    },
    LoginCode {
        #[arg(long)]
        link: String,
    },
    Tunnel {
        #[command(subcommand)]
        action: TunnelAction,
    },
}

#[derive(Subcommand)]
enum TunnelAction {
    Start {
        #[arg(long)]
        port: Option<u16>,
    },
    Stop,
    Status,
}

#[derive(Subcommand)]
enum KeyAction {
    Add {
        #[arg(default_value = "default")]
        name: String,
        #[arg(long, default_value = "")]
        tokens: String,
        #[arg(long, default_value = "")]
        requests: String,
        #[arg(long, default_value_t = 0)]
        rpm: u64,
        #[arg(long, default_value = "none")]
        reset: String,
    },
    List,
    Revoke {
        target: String,
    },
}

#[tokio::main]
async fn main() {
    arm();
    let cli = Cli::parse();
    match cli.command {
        Commands::Run => run_server().await,
        Commands::Probe => run_probe().await,
        Commands::Trace { text } => run_trace(text).await,
        Commands::Key { action } => run_key(action).await,
        Commands::Login {
            email,
            oauth,
            cookie,
        } => run_login(email, oauth, cookie).await,
        Commands::LoginPoll { code } => run_login_poll(code).await,
        Commands::LoginCode { link } => run_login_code(link).await,
        Commands::Tunnel { action } => run_tunnel(action).await,
    }
}

async fn run_tunnel(action: TunnelAction) {
    let configured = Config::load()
        .map(|cfg| cfg.bridge.port)
        .unwrap_or(DEFAULT_PORT);
    match action {
        TunnelAction::Start { port } => {
            let target = port.unwrap_or(configured);
            if let Some(found) = crate::net::cloudflared::verify(target).await {
                ly(&format!("A tunnel is already live for port {}", found.port));
                lg(&format!("{}/v1", found.url));
                return;
            }
            match crate::net::cloudflared::start(target).await {
                Ok(found) => {
                    ly(&format!("The tunnel is live for port {}", found.port));
                    lg(&format!("{}/v1", found.url));
                    lg("Stop it with ./run.sh kill tunnel");
                }
                Err(err) => lr(&err.to_string()),
            }
        }
        TunnelAction::Stop => {
            if crate::net::cloudflared::stop() {
                lg("The tunnel was stopped");
            } else {
                ly("No tunnel was running");
            }
        }
        TunnelAction::Status => {
            if let Some(found) = crate::net::cloudflared::verify(configured).await {
                lg("A tunnel is live for the configured port");
                lg(&format!("{}/v1", found.url));
                lg(&format!("Port {} with process {}", found.port, found.pid));
            } else if let Some(other) = crate::net::cloudflared::verify_any().await {
                ly(&format!(
                    "A tunnel is live for port {}, but config.json points at {}",
                    other.port, configured
                ));
                lg(&format!("{}/v1", other.url));
            } else if crate::net::cloudflared::any_status().is_some() {
                lr("A tunnel process exists but the public link does not answer");
                ly("Check database/tunnel.log and restart the tunnel");
            } else {
                ly("No tunnel is live");
            }
        }
    }
}

async fn run_key(action: KeyAction) {
    let ledger = match Ledger::load(Path::new(KEYS_FILE)) {
        Ok(ledger) => ledger,
        Err(err) => {
            lr(&format!("The key store could not be opened: {}", err));
            std::process::exit(1);
        }
    };
    match action {
        KeyAction::Add {
            name,
            tokens,
            requests,
            rpm,
            reset,
        } => {
            let token_limit = match keys::parse_amount(&tokens) {
                Ok(value) => value,
                Err(err) => {
                    lr(&format!("The token amount was not accepted: {}", err));
                    return;
                }
            };
            let request_limit = match keys::parse_amount(&requests) {
                Ok(value) => value,
                Err(err) => {
                    lr(&format!("The request amount was not accepted: {}", err));
                    return;
                }
            };
            let window = match reset.as_str() {
                "none" | "daily" | "weekly" | "monthly" => reset.clone(),
                _ => {
                    lr("The reset window must be none, daily, weekly or monthly");
                    return;
                }
            };
            let secret = keys::new_secret();
            let now = keys::now_secs();
            let key = Key {
                id: keys::new_id(),
                secret: secret.clone(),
                name,
                status: String::from("active"),
                rpm,
                quota: Quota {
                    tokens: token_limit,
                    requests: request_limit,
                    used_tokens: 0,
                    used_requests: 0,
                    reset: window,
                    reset_time: String::from("03:00"),
                    last_reset: now,
                },
                created: now,
            };
            match ledger.add(key).await {
                Ok(()) => {
                    lg("A new api key was created for the bridge");
                    println!("{}", secret);
                    ly("Copy the secret now because it is not shown again");
                }
                Err(err) => lr(&format!("The api key could not be saved: {}", err)),
            }
        }
        KeyAction::List => {
            let keys = ledger.list().await;
            if keys.is_empty() {
                ly("The key store is empty so no caller can connect");
                return;
            }
            for key in keys {
                println!(
                    "{:<20} {:<16} {:<8} {}",
                    mask_secret(&key.secret),
                    key.name,
                    key.status,
                    key.id
                );
            }
        }
        KeyAction::Revoke { target } => match ledger.set_status(&target, "revoked").await {
            Ok(true) => lg(&format!("The api key {} was revoked", target)),
            Ok(false) => lr("No api key matched the given id"),
            Err(err) => lr(&format!("The api key could not be revoked: {}", err)),
        },
    }
}

async fn run_login(email: Option<String>, oauth: bool, cookie: Option<String>) {
    let config = match Config::load() {
        Ok(config) => config,
        Err(err) => {
            lr(&format!("The configuration could not be loaded: {}", err));
            std::process::exit(1);
        }
    };
    let _ = config;
    if let Some(cookie) = cookie {
        match auth::append_account(Path::new(DATA_FILE), &cookie) {
            Ok(()) => {
                lg("The session cookie was stored in data.txt");
                ly("Restart the bridge so the new account joins the pool");
            }
            Err(err) => lr(&format!("The account could not be stored: {}", err)),
        }
        return;
    }
    if oauth {
        let verifier = crate::today::oauth::verifier();
        let link = crate::today::oauth::authorize_url(&verifier);
        let state = serde_json::json!({ "mode": "oauth", "verifier": verifier });
        if let Err(err) = std::fs::write(LOGIN_STATE, state.to_string()) {
            lr(&format!("The login state could not be written: {}", err));
            return;
        }
        lg("The Google login link is ready and stays valid a few minutes");
        println!("{}", link);
        ly("After the Google consent screen paste the callback link into login code");
        return;
    }
    let Some(email) = email else {
        lr("Provide an email address or the oauth flag");
        return;
    };
    match auth::send_otp(&crate::config::web_origin(), &email).await {
        Ok(()) => {
            let state = serde_json::json!({ "email": email });
            if let Err(err) = std::fs::write(LOGIN_STATE, state.to_string()) {
                lr(&format!("The login state could not be written: {}", err));
                return;
            }
            lg(&format!("A login code was sent to {}", email));
            ly("Run the login poll command with the code from the email");
        }
        Err(err) => lr(&format!("The login code could not be sent: {}", err)),
    }
}

async fn run_login_code(link: String) {
    let text = match std::fs::read_to_string(LOGIN_STATE) {
        Ok(text) => text,
        Err(_) => {
            lr("No pending login state was found so run login with the oauth flag first");
            return;
        }
    };
    let value: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    let verifier = value
        .get("verifier")
        .and_then(|item| item.as_str())
        .unwrap_or("");
    if verifier.is_empty() {
        lr("The pending login state carries no oauth verifier");
        return;
    }
    let Some(code) = crate::today::oauth::code_from(&link) else {
        lr("The callback link carries no authorization code");
        return;
    };
    match crate::today::oauth::exchange(&code, verifier).await {
        Ok(tokens) => {
            let line = crate::today::oauth::encode(&tokens);
            match append_line(Path::new(DATA_FILE), &line) {
                Ok(()) => {
                    let _ = std::fs::remove_file(LOGIN_STATE);
                    lg("The google account token was stored in data.txt");
                    ly("Restart the bridge so the new account joins the pool");
                }
                Err(err) => lr(&format!("The account could not be stored: {}", err)),
            }
        }
        Err(err) => lr(&format!("The authorization code was not accepted: {}", err)),
    }
}

fn append_line(path: &Path, line: &str) -> Result<(), String> {
    let mut text = std::fs::read_to_string(path).unwrap_or_default();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(line);
    text.push('\n');
    std::fs::write(path, text).map_err(|err| format!("data.txt could not be written: {}", err))
}

async fn run_login_poll(code: String) {
    let text = match std::fs::read_to_string(LOGIN_STATE) {
        Ok(text) => text,
        Err(_) => {
            lr("No pending login state was found so run login first");
            return;
        }
    };
    let value: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    let email = value
        .get("email")
        .and_then(|item| item.as_str())
        .unwrap_or("");
    if email.is_empty() {
        lr("The pending login state carries no email address");
        return;
    }
    match auth::verify_otp(&crate::config::web_origin(), email, &code).await {
        Ok(cookie) => match auth::append_account(Path::new(DATA_FILE), &cookie) {
            Ok(()) => {
                let _ = std::fs::remove_file(LOGIN_STATE);
                lg(&format!("The account {} was stored in data.txt", email));
                ly("Restart the bridge so the new account joins the pool");
            }
            Err(err) => lr(&format!("The account could not be stored: {}", err)),
        },
        Err(err) => lr(&format!("The login code was not accepted: {}", err)),
    }
}

fn data_stamp() -> (u64, u64) {
    let meta = match std::fs::metadata(DATA_FILE) {
        Ok(meta) => meta,
        Err(_) => return (0, 0),
    };
    let at = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|span| span.as_secs())
        .unwrap_or(0);
    (at, meta.len())
}

fn load_accounts(client: &Client) -> Result<Vec<Account>, String> {
    let text = std::fs::read_to_string(DATA_FILE).unwrap_or_default();
    let mut rows: Vec<String> = Vec::new();
    for row in text.lines() {
        let line = row.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        rows.push(line.to_string());
    }
    if rows.is_empty() {
        return Err(String::from(
            "File data.txt is empty and holds no initData string",
        ));
    }
    let mut out = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let proxy = client.proxy_for(index);
        if let Some(url) = proxy.as_deref() {
            ly(&format!(
                "Using proxy {}",
                crate::net::Proxy {
                    url: String::from(url)
                }
                .masked()
            ));
        }
        let account = match crate::today::oauth::decode(row) {
            Some(tokens) => {
                let seed = format!("oauth{}", index);
                Account::from_tokens(tokens, auth::device_id(&seed), proxy)
            }
            None => {
                let cookie = auth::normalise_cookie(row);
                Account::new(
                    cookie.clone(),
                    auth::device_id(&cookie),
                    String::new(),
                    proxy,
                )
            }
        };
        out.push(account);
    }
    Ok(out)
}

async fn resolve_accounts(client: &Client, accounts: Vec<Account>) -> Vec<Arc<Account>> {
    let mut out = Vec::new();
    for account in accounts {
        let mut uid = String::new();
        for attempt in 1..=3 {
            match auth::resolve_uid(client, &account).await {
                Ok(value) => {
                    uid = value;
                    break;
                }
                Err(err) => {
                    lr(&format!(
                        "The profile lookup attempt {} of 3 failed for account {} and {}",
                        attempt,
                        account.masked(),
                        err
                    ));
                    if attempt < 3 {
                        tokio::time::sleep(std::time::Duration::from_secs(attempt as u64 * 10))
                            .await;
                    }
                }
            }
        }
        if uid.is_empty() {
            lr(&format!(
                "Account {} was skipped because the profile lookup failed",
                account.masked()
            ));
            continue;
        }
        let ready = Account::new(
            account.cookie.clone(),
            account.device_id.clone(),
            uid,
            account.proxy.clone(),
        );
        lg(&format!(
            "Account {} is ready for chat traffic",
            ready.masked()
        ));
        out.push(Arc::new(ready));
    }
    out
}

async fn run_trace(text: String) {
    support::banner::print_banner();
    let (_, client) = match build_client().await {
        Ok(pair) => pair,
        Err(err) => {
            lr(&err);
            std::process::exit(1);
        }
    };
    let accounts = match load_accounts(&client) {
        Ok(accounts) => accounts,
        Err(err) => {
            lr(&err);
            std::process::exit(1);
        }
    };
    let ready = resolve_accounts(&client, accounts).await;
    let Some(account) = ready.first().cloned() else {
        lr("No account answered so nothing can be traced");
        std::process::exit(1);
    };
    lg(&format!("Tracing one turn on account {}", account.masked()));
    let before = client
        .history(&account, "main", 24)
        .await
        .unwrap_or_default();
    ly(&format!(
        "The chat shows {} messages before the turn",
        before.len()
    ));
    let turn = match client.send(&account, &text, None).await {
        Ok(turn) => turn,
        Err(err) => {
            lr(&format!("The send call was refused and {}", err));
            std::process::exit(1);
        }
    };
    lg(&format!(
        "The send answer carried conversation {} and message {}",
        short(&turn.conversation_id),
        short(&turn.user_message_id)
    ));
    match turn.initial.as_ref() {
        Some(seed) => lg(&format!(
            "The send answer already held {} characters in state {}",
            seed.text().chars().count(),
            seed.state
        )),
        None => ly("The send answer held no message of its own"),
    }
    for round in 1..=6 {
        tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
        match client.history(&account, &turn.conversation_id, 24).await {
            Ok(items) => {
                let mut line = format!("Poll {} read {} messages", round, items.len());
                for item in items.iter().rev().take(3) {
                    line.push_str(&format!(
                        " | {} {} final={} textlen={} id={}",
                        item.role,
                        item.state,
                        item.is_final,
                        item.text().chars().count(),
                        short(&item.id)
                    ));
                }
                lg(&line);
            }
            Err(err) => lr(&format!("Poll {} failed and {}", round, err)),
        }
    }
    lg("The trace finished");
}

fn short(value: &str) -> String {
    if value.is_empty() {
        return String::from("empty");
    }
    let chars: Vec<char> = value.chars().collect();
    if chars.len() <= 12 {
        return value.to_string();
    }
    format!("{}...", chars[..10].iter().collect::<String>())
}

async fn build_client() -> Result<(Config, Client), String> {
    let config =
        Config::load().map_err(|err| format!("The configuration could not be loaded: {}", err))?;
    let proxies = net::read(Path::new(PROXY_FILE)).unwrap_or_default();
    let client = Client::new(config.clone(), &proxies)
        .map_err(|err| format!("The http layer could not start: {}", err))?;
    Ok((config, client))
}

async fn run_probe() {
    support::banner::print_banner();
    let (_, client) = match build_client().await {
        Ok(pair) => pair,
        Err(err) => {
            lr(&err);
            std::process::exit(1);
        }
    };
    let accounts = match load_accounts(&client) {
        Ok(accounts) => accounts,
        Err(err) => {
            ly(&err);
            Vec::new()
        }
    };
    let account = &accounts[0];
    let mut turn: Option<Turn> = None;
    let _ = &mut turn;
    match client.token(account).await {
        Ok(_) => lg("The session cookie produced a valid api token"),
        Err(err) => {
            lr(&format!("The api token could not be obtained and {}", err));
            std::process::exit(1);
        }
    }
    match auth::resolve_uid(&client, account).await {
        Ok(uid) => lg(&format!("The profile answers with the user id {}", uid)),
        Err(err) => lr(&format!("The profile could not be read and {}", err)),
    }
    match client.pricing(account).await {
        Ok(pricing) => lg(&format!(
            "The plan is {} and the selected option is {}",
            pricing.plan, pricing.selected_option
        )),
        Err(err) => lr(&format!("The plan could not be read and {}", err)),
    }
    match client.models(account).await {
        Ok(models) => lg(&format!(
            "The account offers {} model entries",
            models.len()
        )),
        Err(err) => lr(&format!("The model list could not be read and {}", err)),
    }
    lg("The probe finished without sending any chat message");
}

async fn run_server() {
    support::banner::print_banner();
    let (config, client) = match build_client().await {
        Ok(pair) => pair,
        Err(err) => {
            lr(&err);
            std::process::exit(1);
        }
    };
    if config.admin_key.is_empty() {
        lr("The admin key is empty so the panel would be open to anyone");
        ly("Set admin_key in config.json before the bridge listens");
        std::process::exit(1);
    }
    let accounts = match load_accounts(&client) {
        Ok(accounts) => accounts,
        Err(err) => {
            ly(&err);
            Vec::new()
        }
    };
    ly(&format!(
        "Loaded {} session cookie account entries",
        accounts.len()
    ));
    let client = Arc::new(client);
    let empty = accounts.is_empty();
    let ledger = match Ledger::load(Path::new(KEYS_FILE)) {
        Ok(ledger) => ledger,
        Err(err) => {
            lr(&format!("The key store could not be opened: {}", err));
            std::process::exit(1);
        }
    };
    if ledger.is_empty().await {
        ly("No api key exists yet so open the panel and create one");
    }
    let state = Arc::new(bridge::server::BridgeState::new(
        Arc::new(config.clone()),
        client.clone(),
        Vec::new(),
        Arc::new(ledger),
    ));
    if empty {
        ly("The pool is empty so open the panel and add an account");
    }
    {
        let boot = state.clone();
        let resolver = client.clone();
        tokio::spawn(async move {
            let ready = resolve_accounts(&resolver, accounts).await;
            let mut pool = boot.pool.write().await;
            *pool = ready;
        });
    }
    {
        let watch_state = state.clone();
        let watch_client = client.clone();
        tokio::spawn(async move {
            let mut last = data_stamp();
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                let now = data_stamp();
                if now == last {
                    continue;
                }
                last = now;
                let rows = match load_accounts(&watch_client) {
                    Ok(rows) => rows,
                    Err(err) => {
                        ly(&err);
                        continue;
                    }
                };
                let old = watch_state.pool.read().await.clone();
                let mut fresh: Vec<Arc<Account>> = Vec::new();
                for mut account in rows {
                    if let Some(hit) = old.iter().find(|item| {
                        item.cookie == account.cookie && item.device_id == account.device_id
                    }) {
                        fresh.push(hit.clone());
                        continue;
                    }
                    if account.uid.is_empty() {
                        account.uid = auth::resolve_uid(&watch_client, &account)
                            .await
                            .unwrap_or_default();
                    }
                    fresh.push(Arc::new(account));
                }
                let count = fresh.len();
                *watch_state.pool.write().await = fresh;
                lg(&format!("The account pool now holds {} entries", count));
            }
        });
    }
    let app = bridge::server::router(state);
    let addr = format!("{}:{}", crate::config::bind_host(), config.bridge.port);
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(listener) => listener,
        Err(err) => {
            lr(&format!(
                "The bridge port {} could not be bound: {}",
                addr, err
            ));
            std::process::exit(1);
        }
    };
    lg(&format!("The bridge is listening on {}", addr));
    ly(&format!(
        "The panel is served on the same port {} with the admin key",
        config.bridge.port
    ));
    tokio::spawn(async {
        if tokio::signal::ctrl_c().await.is_ok() {
            println!();
            lr("Script stopped by user");
            std::process::exit(0);
        }
    });
    let service = app.into_make_service_with_connect_info::<std::net::SocketAddr>();
    tokio::spawn(async move {
        if let Err(err) = axum::serve(listener, service).await {
            lr(&format!("The bridge server stopped unexpectedly: {}", err));
        }
    });
    tokio::time::sleep(std::time::Duration::from_millis(400)).await;
    if let Some(found) = crate::net::cloudflared::status(config.bridge.port) {
        ly("A tunnel is already live for this port");
        if crate::net::cloudflared::responds(&found.url).await {
            lg(&format!("{}/v1", found.url));
        } else {
            ly("The public link has not answered yet so it may still be warming up");
        }
    }
    tokio::time::sleep(std::time::Duration::from_secs(u32::MAX as u64)).await;
    let _ = DEFAULT_PORT;
}
