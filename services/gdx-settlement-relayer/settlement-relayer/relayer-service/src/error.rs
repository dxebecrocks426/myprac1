use thiserror::Error;

#[derive(Error, Debug)]
pub enum SettlementError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Solana RPC error: {0}")]
    SolanaRpc(String),

    #[error("Transaction failed: {0}")]
    TransactionFailed(String),

    #[error("Batch processing error: {0}")]
    BatchProcessing(String),

    #[error("Merkle tree error: {0}")]
    MerkleTree(String),

    #[error("Invalid trade data: {0}")]
    InvalidTrade(String),
}

pub type Result<T> = std::result::Result<T, SettlementError>;

