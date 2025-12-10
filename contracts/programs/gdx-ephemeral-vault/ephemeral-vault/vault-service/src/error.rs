use thiserror::Error;

#[derive(Error, Debug)]
pub enum VaultServiceError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Solana RPC error: {0}")]
    SolanaRpc(String),

    #[error("Transaction failed: {0}")]
    TransactionFailed(String),

    #[error("Session error: {0}")]
    Session(String),

    #[error("Delegation error: {0}")]
    Delegation(String),

    #[error("Key management error: {0}")]
    KeyManagement(String),

    #[error("Encryption error: {0}")]
    Encryption(String),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Session expired")]
    SessionExpired,

    #[error("Vault not found")]
    VaultNotFound,

    #[error("Insufficient balance: {0}")]
    InsufficientBalance(String),
}

pub type Result<T> = std::result::Result<T, VaultServiceError>;

