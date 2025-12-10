use thiserror::Error;

#[derive(Error, Debug)]
pub enum OracleServiceError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Solana RPC error: {0}")]
    SolanaRpc(String),

    #[error("Pyth error: {0}")]
    Pyth(String),

    #[error("Switchboard error: {0}")]
    Switchboard(String),

    #[error("Price stale: {0} seconds old")]
    PriceStale(i64),

    #[error("Confidence too high: {0}")]
    ConfidenceTooHigh(String),

    #[error("Outlier detected: {0}")]
    OutlierDetected(String),

    #[error("No prices available")]
    NoPricesAvailable,

    #[error("Redis error: {0}")]
    Redis(#[from] redis::RedisError),

    #[error("Invalid price: {0}")]
    InvalidPrice(String),

    #[error("Oracle source unavailable: {0}")]
    SourceUnavailable(String),
}

pub type Result<T> = std::result::Result<T, OracleServiceError>;

