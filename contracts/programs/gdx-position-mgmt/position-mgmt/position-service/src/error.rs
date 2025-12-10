use thiserror::Error;

#[derive(Error, Debug)]
pub enum PositionError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Solana RPC error: {0}")]
    SolanaRpc(String),

    #[error("Transaction failed: {0}")]
    TransactionFailed(String),

    #[error("Invalid position data: {0}")]
    InvalidPosition(String),

    #[error("Insufficient margin: {0}")]
    InsufficientMargin(String),

    #[error("Leverage exceeded: {0}")]
    LeverageExceeded(String),

    #[error("Oracle error: {0}")]
    Oracle(String),

    #[error("Calculation error: {0}")]
    Calculation(String),
}

pub type Result<T> = std::result::Result<T, PositionError>;

