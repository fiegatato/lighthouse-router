use thiserror::Error;

#[derive(Debug, Error)]
pub enum RouterError {
    #[error("pool decode: {0}")]
    PoolDecode(String),

    #[error("unknown venue: {0}")]
    UnknownVenue(String),

    #[error("no route found")]
    NoRoute,

    #[error("rpc: {0}")]
    Rpc(String),
}

pub type Result<T> = std::result::Result<T, RouterError>;
