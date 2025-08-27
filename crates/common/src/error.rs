use thiserror::Error;

#[derive(Error, Debug)]
pub enum TunnelError {
    #[error("Configuration error: {0}")]
    Config(String),
    
    #[error("Network error: {0}")]
    Network(String),
    
    #[error("SSH error: {0}")]
    Ssh(String),
    
    #[error("Authentication error: {0}")]
    Auth(String),
    
    #[error("Process error: {0}")]
    Process(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    
    #[error("HTTP error: {0}")]
    Http(String),
    
    #[error("Tunnel not found: {0}")]
    TunnelNotFound(String),
    
    #[error("Invalid token")]
    InvalidToken,
}