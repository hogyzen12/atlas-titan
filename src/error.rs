//! Error types for Atlas

use thiserror::Error;

pub type Result<T> = std::result::Result<T, AtlasError>;

#[derive(Error, Debug)]
pub enum AtlasError {
    #[error("Configuration error: {0}")]
    Config(String),
    
    #[error("Keypair error: {0}")]
    Keypair(String),
    
    #[error("RPC error: {0}")]
    Rpc(String),
    
    #[error("Titan API error: {0}")]
    TitanApi(String),
    
    #[error("Transaction error: {0}")]
    Transaction(String),
    
    #[error("WebSocket error: {0}")]
    WebSocket(String),
    
    #[error("Serialization error: {0}")]
    Serialization(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Other error: {0}")]
    Other(String),
}