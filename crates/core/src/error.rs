use thiserror::Error;

/// All errors produced by the 404ME core.
#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("YAML error in {file}: {source}")]
    Yaml {
        file: String,
        #[source]
        source: serde_yaml::Error,
    },
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("template error: {0}")]
    Template(#[from] minijinja::Error),
    #[error("mail error: {0}")]
    Mail(String),
    #[error("network error: {0}")]
    Net(String),
    #[error("catalog invalid:\n{0}")]
    CatalogInvalid(String),
    #[error("signature check failed: {0}")]
    Signature(String),
    #[error("secret store error: {0}")]
    Secret(String),
    #[error("not found: {0}")]
    NotFound(String),
    /// A rule derived from the legal framework blocks this action (see docs/recht).
    #[error("not allowed: {0}")]
    Policy(String),
    #[error("invalid input: {0}")]
    Invalid(String),
}

pub type Result<T> = std::result::Result<T, Error>;
