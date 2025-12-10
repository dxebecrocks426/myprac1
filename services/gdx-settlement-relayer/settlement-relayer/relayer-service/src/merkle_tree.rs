use crate::database::Trade;
use sha2::{Sha256, Digest};
use crate::error::{Result, SettlementError};

pub struct MerkleTree {
    root: [u8; 32],
    leaves: Vec<[u8; 32]>,
    levels: Vec<Vec<[u8; 32]>>,
}

impl MerkleTree {
    pub fn new() -> Self {
        Self {
            root: [0u8; 32],
            leaves: Vec::new(),
            levels: Vec::new(),
        }
    }

    /// Build Merkle tree from trade batch
    pub fn build_from_trades(&mut self, trades: &[Trade]) -> Result<()> {
        if trades.is_empty() {
            return Err(SettlementError::MerkleTree(
                "Cannot build Merkle tree from empty trade batch".to_string(),
            ));
        }

        // Hash each trade to create leaves
        self.leaves = trades
            .iter()
            .map(|trade| Self::hash_trade(trade))
            .collect();

        // Build tree levels bottom-up
        self.levels = vec![self.leaves.clone()];
        
        let mut current_level = self.leaves.clone();
        
        while current_level.len() > 1 {
            let mut next_level = Vec::new();
            
            // Pair up nodes and hash them
            for chunk in current_level.chunks(2) {
                if chunk.len() == 2 {
                    let hash = Self::hash_pair(&chunk[0], &chunk[1]);
                    next_level.push(hash);
                } else {
                    // Odd number of nodes - hash with itself
                    let hash = Self::hash_pair(&chunk[0], &chunk[0]);
                    next_level.push(hash);
                }
            }
            
            self.levels.push(next_level.clone());
            current_level = next_level;
        }
        
        // Root is the last (and only) element of the top level
        self.root = current_level[0];
        
        Ok(())
    }

    /// Get Merkle root
    pub fn get_root(&self) -> [u8; 32] {
        self.root
    }

    /// Generate Merkle proof for a trade at given index
    pub fn get_proof(&self, index: usize) -> Vec<[u8; 32]> {
        let mut proof = Vec::new();
        let mut current_index = index;
        
        for level in &self.levels[..self.levels.len() - 1] {
            let sibling_index = if current_index % 2 == 0 {
                current_index + 1
            } else {
                current_index - 1
            };
            
            if sibling_index < level.len() {
                proof.push(level[sibling_index]);
            }
            
            current_index /= 2;
        }
        
        proof
    }

    /// Hash a trade into a 32-byte hash
    fn hash_trade(trade: &Trade) -> [u8; 32] {
        let mut hasher = Sha256::new();
        
        // Serialize trade data
        let data = format!(
            "{}{}{}{}{}{}",
            trade.user_id,
            trade.symbol,
            trade.side,
            trade.quantity,
            trade.price,
            trade.timestamp
        );
        
        hasher.update(data.as_bytes());
        hasher.finalize().into()
    }

    /// Hash a pair of hashes
    fn hash_pair(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(left);
        hasher.update(right);
        hasher.finalize().into()
    }
}

#[derive(Clone)]
pub struct MerkleTreeBuilder;

impl MerkleTreeBuilder {
    pub fn new() -> Self {
        Self
    }

    pub fn build(&self, trades: &[Trade]) -> Result<MerkleTree> {
        let mut tree = MerkleTree::new();
        tree.build_from_trades(trades)?;
        Ok(tree)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merkle_tree_single_trade() {
        let trade = Trade {
            id: "1".to_string(),
            user_id: "user1".to_string(),
            symbol: "BTC-USDT-PERP".to_string(),
            side: "LONG".to_string(),
            quantity: 10.0,
            price: 50000.0,
            timestamp: 1000,
            status: "PENDING".to_string(),
            created_at: chrono::Utc::now(),
        };
        
        let builder = MerkleTreeBuilder::new();
        let tree = builder.build(&[trade]).unwrap();
        
        // Root should be the hash of the single trade
        assert_ne!(tree.get_root(), [0u8; 32]);
    }

    #[test]
    fn test_merkle_tree_multiple_trades() {
        let trades = vec![
            Trade {
                id: "1".to_string(),
                user_id: "user1".to_string(),
                symbol: "BTC-USDT-PERP".to_string(),
                side: "LONG".to_string(),
                quantity: 10.0,
                price: 50000.0,
                timestamp: 1000,
                status: "PENDING".to_string(),
                created_at: chrono::Utc::now(),
            },
            Trade {
                id: "2".to_string(),
                user_id: "user2".to_string(),
                symbol: "ETH-USDT-PERP".to_string(),
                side: "SHORT".to_string(),
                quantity: 5.0,
                price: 3000.0,
                timestamp: 1001,
                status: "PENDING".to_string(),
                created_at: chrono::Utc::now(),
            },
        ];
        
        let builder = MerkleTreeBuilder::new();
        let tree = builder.build(&trades).unwrap();
        
        assert_ne!(tree.get_root(), [0u8; 32]);
        assert_eq!(tree.leaves.len(), 2);
    }
}

