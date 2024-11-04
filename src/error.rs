use std::fmt;

#[derive(Debug)]
pub enum RouterError {
    PoolDecode(String),
    UnknownVenue(String),
    NoRoute,
    Rpc(String),
}

impl fmt::Display for RouterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RouterError::PoolDecode(s) => write!(f, "pool decode: {}", s),
            RouterError::UnknownVenue(s) => write!(f, "unknown venue: {}", s),
            RouterError::NoRoute => write!(f, "no route found"),
            RouterError::Rpc(s) => write!(f, "rpc: {}", s),
        }
    }
}

impl std::error::Error for RouterError {}

pub type Result<T> = std::result::Result<T, RouterError>;
