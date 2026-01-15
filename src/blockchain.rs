use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use chrono::Utc;

/// Represents a single block in the blockchain
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Block {
    pub index: u64,
    pub timestamp: i64,
    pub data: String,
    pub previous_hash: String,
    pub hash: String,
    pub nonce: u64,
}

impl Block {
    /// Create a new block
    pub fn new(index: u64, data: String, previous_hash: String) -> Self {
        let timestamp = Utc::now().timestamp();
        let mut block = Block {
            index,
            timestamp,
            data,
            previous_hash,
            hash: String::new(),
            nonce: 0,
        };
        block.hash = block.calculate_hash();
        block
    }

    /// Create the genesis block (first block in the chain)
    pub fn genesis() -> Self {
        Block::new(0, "Genesis Block".to_string(), "0".to_string())
    }

    /// Calculate the hash of the block
    pub fn calculate_hash(&self) -> String {
        let input = format!(
            "{}{}{}{}{}",
            self.index, self.timestamp, self.data, self.previous_hash, self.nonce
        );
        let mut hasher = Sha256::new();
        hasher.update(input.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    /// Validate that the block's hash is correct
    pub fn is_valid(&self) -> bool {
        self.hash == self.calculate_hash()
    }
}

/// Represents the blockchain
#[derive(Debug, Clone)]
pub struct Blockchain {
    pub chain: Vec<Block>,
}

impl Blockchain {
    /// Create a new blockchain with genesis block
    pub fn new() -> Self {
        let mut blockchain = Blockchain { chain: Vec::new() };
        blockchain.chain.push(Block::genesis());
        blockchain
    }

    /// Get the latest block in the chain
    pub fn latest_block(&self) -> &Block {
        self.chain.last().expect("Blockchain should have at least genesis block")
    }

    /// Add a new block to the chain
    pub fn add_block(&mut self, data: String) -> Result<(), String> {
        let previous_hash = self.latest_block().hash.clone();
        let index = self.chain.len() as u64;
        let block = Block::new(index, data, previous_hash);
        
        if self.is_valid_new_block(&block) {
            self.chain.push(block);
            Ok(())
        } else {
            Err("Invalid block".to_string())
        }
    }

    /// Validate a new block before adding it
    fn is_valid_new_block(&self, block: &Block) -> bool {
        let latest = self.latest_block();
        
        if block.index != latest.index + 1 {
            return false;
        }
        
        if block.previous_hash != latest.hash {
            return false;
        }
        
        block.is_valid()
    }

    /// Validate the entire blockchain
    pub fn is_valid(&self) -> bool {
        if self.chain.is_empty() {
            return false;
        }

        // Validate genesis block
        let genesis = &self.chain[0];
        if genesis.index != 0 || genesis.previous_hash != "0" {
            return false;
        }

        // Validate all subsequent blocks
        for i in 1..self.chain.len() {
            let current = &self.chain[i];
            let previous = &self.chain[i - 1];

            if !current.is_valid() {
                return false;
            }

            if current.previous_hash != previous.hash {
                return false;
            }

            if current.index != previous.index + 1 {
                return false;
            }
        }

        true
    }

    /// Replace the current chain with a new one if it's valid and longer
    pub fn replace_chain(&mut self, new_chain: Vec<Block>) -> Result<(), String> {
        if new_chain.len() <= self.chain.len() {
            return Err("New chain is not longer than current chain".to_string());
        }

        let temp_blockchain = Blockchain { chain: new_chain.clone() };
        if !temp_blockchain.is_valid() {
            return Err("New chain is invalid".to_string());
        }

        self.chain = new_chain;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_genesis_block() {
        let blockchain = Blockchain::new();
        assert_eq!(blockchain.chain.len(), 1);
        assert_eq!(blockchain.chain[0].index, 0);
        assert_eq!(blockchain.chain[0].previous_hash, "0");
    }

    #[test]
    fn test_add_block() {
        let mut blockchain = Blockchain::new();
        blockchain.add_block("First block data".to_string()).unwrap();
        assert_eq!(blockchain.chain.len(), 2);
        assert_eq!(blockchain.chain[1].index, 1);
    }

    #[test]
    fn test_blockchain_validation() {
        let mut blockchain = Blockchain::new();
        blockchain.add_block("Block 1".to_string()).unwrap();
        blockchain.add_block("Block 2".to_string()).unwrap();
        assert!(blockchain.is_valid());
    }

    #[test]
    fn test_invalid_blockchain() {
        let mut blockchain = Blockchain::new();
        blockchain.add_block("Block 1".to_string()).unwrap();
        // Tamper with the chain
        blockchain.chain[1].data = "Tampered data".to_string();
        assert!(!blockchain.is_valid());
    }
}
