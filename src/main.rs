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
#[command(name = "todaybridge", version, about = "OpenAI and Anthropic compatible bridge for Today")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Run,
    Probe,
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
        Commands::Key { action } => run_key(action).await,
        Commands::Login {
            email,
            oauth,
            cookie,
        } => run_login(email, oauth, cookie).await,
        Commands::LoginPoll { code } => run_login_poll(code).await,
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
        match auth::social_url(&crate::config::web_origin()).await {
            Ok(link) => {
                lg("The Google login link is ready and stays valid a few minutes");
                println!("{}", link);
                ly("After the browser login copy the session cookie and run login with cookie");
            }
            Err(err) => lr(&format!("The Google login link could not be created: {}", err)),
        }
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

async fn run_login_poll(code: String) {
    let text = match std::fs::read_to_string(LOGIN_STATE) {
        Ok(text) => text,
        Err(_) => {
            lr("No pending login state was found so run login first");
            return;
        }
    };
    let value: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    let email = value.get("email").and_then(|item| item.as_str()).unwrap_or("");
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

fn load_accounts(client: &Client) -> Result<Vec<Arc<Account>>, String> {
    let text = std::fs::read_to_string(DATA_FILE).unwrap_or_default();
    let cookies = auth::accounts_from_data(&text);
    if cookies.is_empty() {
        return Err(String::from(
            "File data.txt is empty and holds no initData string",
        ));
    }
    let mut out = Vec::new();
    for (index, cookie) in cookies.iter().enumerate() {
        let proxy = client.proxy_for(index);
        if let Some(url) = proxy.as_deref() {
            ly(&format!("Using proxy {}", crate::net::mask_url(url)));
        }
        let account = Account::new(
            cookie.clone(),
            auth::device_id(cookie),
            String::new(),
            proxy,
        );
        out.push(Arc::new(account));
    }
    Ok(out)
}

async fn resolve_accounts(client: &Client, accounts: Vec<Arc<Account>>) -> Vec<Arc<Account>> {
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
                        tokio::time::sleep(std::time::Duration::from_secs(attempt as u64 * 10)).await;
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
        lg(&format!("Account {} is ready for chat traffic", ready.masked()));
        out.push(Arc::new(ready));
    }
    out
}

async fn build_client() -> Result<(Config, Client), String> {
    let config = Config::load().map_err(|err| format!("The configuration could not be loaded: {}", err))?;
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
        Ok(models) => lg(&format!("The account offers {} model entries", models.len())),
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
    ly(&format!("Loaded {} session cookie account entries", accounts.len()));
    let accounts = resolve_accounts(&client, accounts).await;
    if accounts.is_empty() {
        ly("The pool is empty so open the panel and add an account");
    }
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
        Arc::new(client),
        accounts,
        Arc::new(ledger),
    ));
    let app = bridge::server::router(state);
    let addr = format!("{}:{}", crate::config::bind_host(), config.bridge.port);
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(listener) => listener,
        Err(err) => {
            lr(&format!("The bridge port {} could not be bound: {}", addr, err));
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
    if let Err(err) = axum::serve(listener, app).await {
        lr(&format!("The bridge server stopped unexpectedly: {}", err));
    }
    let _ = DEFAULT_PORT;
}
