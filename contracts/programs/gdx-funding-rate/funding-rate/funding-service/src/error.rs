use thiserror::Error;

#[derive(Error, Debug)]
pub enum FundingServiceError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Solana RPC error: {0}")]
    SolanaRpc(String),

    #[error("Transaction failed: {0}")]
    TransactionFailed(String),

    #[error("Oracle error: {0}")]
    Oracle(String),

    #[error("Calculation error: {0}")]
    Calculation(String),

    #[error("Redis error: {0}")]
    Redis(#[from] redis::RedisError),

    #[error("Invalid price: {0}")]
    InvalidPrice(String),

    #[error("No samples available")]
    NoSamples,

    #[error("Symbol not found: {0}")]
    SymbolNotFound(String),
}

pub type Result<T> = std::result::Result<T, FundingServiceError>;

