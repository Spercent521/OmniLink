// Error handling module
use thiserror::Error;

pub type Result<T> = std::result::Result<T, OmniLinkError>;

#[derive(Error, Debug)]
pub enum OmniLinkError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Mapping error: {0}")]
    Mapping(String),

    #[error("Network error: {0}")]
    Network(String),

    #[error("Input capture error: {0}")]
    InputCapture(String),

    #[error("Input injection error: {0}")]
    InputInjection(String),

    #[error("Clipboard error: {0}")]
    Clipboard(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] rmp_serde::encode::Error),

    #[error("Deserialization error: {0}")]
    Deserialization(#[from] rmp_serde::decode::Error),

    #[error("TOML parse error: {0}")]
    TomlParse(#[from] toml::de::Error),

    #[error("TOML serialize error: {0}")]
    TomlSerialize(#[from] toml::ser::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Unknown error")]
    Unknown,
}

// Allow converting from anyhow::Error
impl From<anyhow::Error> for OmniLinkError {
    fn from(err: anyhow::Error) -> Self {
        OmniLinkError::Config(err.to_string())
    }
}
