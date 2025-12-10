use thiserror::Error;

#[derive(Error, Debug)]
pub enum LiquidationError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Solana RPC error: {0}")]
    SolanaRpc(String),

    #[error("Transaction failed: {0}")]
    TransactionFailed(String),

    #[error("Position not liquidatable: {0}")]
    NotLiquidatable(String),

    #[error("Oracle error: {0}")]
    Oracle(String),

    #[error("Insurance fund insufficient: {0}")]
    InsufficientInsuranceFund(String),

    #[error("Queue error: {0}")]
    Queue(String),

    #[error("Calculation error: {0}")]
    Calculation(String),
}

pub type Result<T> = std::result::Result<T, LiquidationError>;

