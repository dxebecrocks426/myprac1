use thiserror::Error;

#[derive(Error, Debug)]
pub enum VaultServiceError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Solana RPC error: {0}")]
    SolanaRpc(String),

    #[error("Transaction error: {0}")]
    Transaction(String),

    #[error("Vault not found: {0}")]
    VaultNotFound(String),

    #[error("Insufficient balance")]
    InsufficientBalance,

    #[error("Invalid amount")]
    InvalidAmount,

    #[error("Unauthorized program: {0}")]
    UnauthorizedProgram(String),

    #[error("CPI error: {0}")]
    CpiError(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Invalid pubkey: {0}")]
    InvalidPubkey(String),
}

pub type Result<T> = std::result::Result<T, VaultServiceError>;
