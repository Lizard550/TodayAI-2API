use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::Router;

pub const INDEX_HTML: &str = include_str!("../../assets/web/index.html");
pub const TOKENS_CSS: &str = include_str!("../../assets/web/css/tokens.css");
pub const GLASS_CSS: &str = include_str!("../../assets/web/css/glass.css");
pub const LAYOUT_CSS: &str = include_str!("../../assets/web/css/layout.css");
pub const MOTION_CSS: &str = include_str!("../../assets/web/css/motion.css");
pub const MD_JS: &str = include_str!("../../assets/web/js/md.js");
pub const API_JS: &str = include_str!("../../assets/web/js/api.js");
pub const STORE_JS: &str = include_str!("../../assets/web/js/store.js");
pub const COMPONENTS_JS: &str = include_str!("../../assets/web/js/components.js");
pub const DOCS_JS: &str = include_str!("../../assets/web/js/docs.js");
pub const CHAT_JS: &str = include_str!("../../assets/web/js/chat.js");
pub const MAIN_JS: &str = include_str!("../../assets/web/js/main.js");

pub fn router() -> Router {
    Router::new()
        .route("/", get(page))
        .route("/admin", get(page))
        .route("/admin/", get(page))
        .route("/admin/assets/css/tokens.css", get(css_tokens))
        .route("/admin/assets/css/glass.css", get(css_glass))
        .route("/admin/assets/css/layout.css", get(css_layout))
        .route("/admin/assets/css/motion.css", get(css_motion))
        .route("/admin/assets/js/i18n.js", get(js_i18n))
        .route("/admin/assets/js/prefs.js", get(js_prefs))
        .route("/admin/assets/js/mock.js", get(js_mock))
        .route("/admin/assets/js/md.js", get(js_md))
        .route("/admin/assets/js/api.js", get(js_api))
        .route("/admin/assets/js/store.js", get(js_store))
        .route("/admin/assets/js/components.js", get(js_components))
        .route("/admin/assets/js/docs.js", get(js_docs))
        .route("/admin/assets/js/chat.js", get(js_chat))
        .route("/admin/assets/js/main.js", get(js_main))
}

async fn page() -> Response {
    Html(INDEX_HTML).into_response()
}

fn text(kind: &'static str, body: &'static str) -> Response {
    (
        StatusCode::OK,
        [
            ("content-type", kind),
            ("cache-control", "no-store, max-age=0"),
        ],
        body,
    )
        .into_response()
}

async fn css_tokens() -> Response {
    text("text/css; charset=utf-8", TOKENS_CSS)
}

async fn css_glass() -> Response {
    text("text/css; charset=utf-8", GLASS_CSS)
}

async fn css_layout() -> Response {
    text("text/css; charset=utf-8", LAYOUT_CSS)
}

async fn css_motion() -> Response {
    text("text/css; charset=utf-8", MOTION_CSS)
}

async fn js_i18n() -> Response {
    text(
        "application/javascript; charset=utf-8",
        include_str!("../../assets/web/js/i18n.js"),
    )
}

async fn js_prefs() -> Response {
    text(
        "application/javascript; charset=utf-8",
        include_str!("../../assets/web/js/prefs.js"),
    )
}

async fn js_mock() -> Response {
    text(
        "application/javascript; charset=utf-8",
        include_str!("../../assets/web/js/mock.js"),
    )
}

async fn js_md() -> Response {
    text("application/javascript; charset=utf-8", MD_JS)
}

async fn js_api() -> Response {
    text("application/javascript; charset=utf-8", API_JS)
}

async fn js_store() -> Response {
    text("application/javascript; charset=utf-8", STORE_JS)
}

async fn js_components() -> Response {
    text("application/javascript; charset=utf-8", COMPONENTS_JS)
}

async fn js_docs() -> Response {
    text("application/javascript; charset=utf-8", DOCS_JS)
}

async fn js_chat() -> Response {
    text("application/javascript; charset=utf-8", CHAT_JS)
}

async fn js_main() -> Response {
    text("application/javascript; charset=utf-8", MAIN_JS)
}
