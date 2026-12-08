use std::fmt;

#[derive(Debug, Clone)]
pub enum AppError {
    Config(String),
    Http(String),
    Json(String),
    Io(String),
    Upstream(String),
    Auth(String),
    Denied(String),
}

pub type AppResult<T> = Result<T, AppError>;

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Config(msg) => write!(f, "{}", msg),
            AppError::Http(msg) => write!(f, "{}", msg),
            AppError::Upstream(msg) => write!(f, "{}", msg),
            AppError::Json(msg) => write!(f, "{}", msg),
            AppError::Io(msg) => write!(f, "{}", msg),
            AppError::Auth(msg) => write!(f, "{}", msg),
            AppError::Denied(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for AppError {}

impl AppError {
    pub fn config(msg: String) -> Self {
        AppError::Config(msg)
    }

    pub fn http(msg: String) -> Self {
        AppError::Http(msg)
    }

    pub fn upstream(msg: String) -> Self {
        AppError::Upstream(msg)
    }

    pub fn json(msg: String) -> Self {
        AppError::Json(msg)
    }

    pub fn io(msg: String) -> Self {
        AppError::Io(msg)
    }

    pub fn auth(msg: String) -> Self {
        AppError::Auth(msg)
    }

    pub fn denied(msg: String) -> Self {
        AppError::Denied(msg)
    }

    pub fn is_denied(&self) -> bool {
        matches!(self, AppError::Denied(_))
    }

    pub fn is_quota(&self) -> bool {
        match self {
            AppError::Upstream(msg) => msg.contains("status 429"),
            _ => false,
        }
    }
}
