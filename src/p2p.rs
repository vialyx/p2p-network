use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use crate::blockchain::{Block, Blockchain};

/// Maximum number of connections per peer to mitigate Sybil attacks
const MAX_CONNECTIONS_PER_IP: usize = 3;

/// Maximum total number of peer connections
const MAX_TOTAL_CONNECTIONS: usize = 50;

/// Minimum reputation score before accepting messages
const MIN_REPUTATION: i32 = -10;

/// Buffer size for reading messages from peers
const MESSAGE_BUFFER_SIZE: usize = 4096;

/// Buffer size for large blockchain synchronization messages
const SYNC_BUFFER_SIZE: usize = 65536;

/// Messages that can be sent between peers
#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum Message {
    /// Request the blockchain from a peer
    GetBlockchain,
    /// Response containing the blockchain
    Blockchain(Vec<Block>),
    /// Announce a new block
    NewBlock(Block),
    /// Ping to check if peer is alive
    Ping,
    /// Pong response to ping
    Pong,
    /// Request list of known peers
    GetPeers,
    /// Response with list of peers
    Peers(Vec<String>),
}

/// Represents a peer in the network
#[derive(Debug, Clone)]
pub struct Peer {
    pub address: SocketAddr,
    pub reputation: i32,
    pub connection_count: usize,
}

impl Peer {
    pub fn new(address: SocketAddr) -> Self {
        Peer {
            address,
            reputation: 0,
            connection_count: 1,
        }
    }

    /// Increase reputation (good behavior)
    pub fn increase_reputation(&mut self) {
        self.reputation = (self.reputation + 1).min(100);
    }

    /// Decrease reputation (bad behavior)
    pub fn decrease_reputation(&mut self) {
        self.reputation -= 5;
    }

    /// Check if peer is trusted
    pub fn is_trusted(&self) -> bool {
        self.reputation >= MIN_REPUTATION
    }
}

/// P2P Network node
pub struct P2PNode {
    /// Local blockchain
    pub blockchain: Arc<RwLock<Blockchain>>,
    /// Connected peers with reputation tracking
    pub peers: Arc<RwLock<HashMap<SocketAddr, Peer>>>,
    /// Known peer addresses
    pub known_peers: Arc<RwLock<HashSet<SocketAddr>>>,
    /// Local listening address
    pub listen_addr: SocketAddr,
}

impl P2PNode {
    /// Create a new P2P node
    pub fn new(listen_addr: SocketAddr) -> Self {
        P2PNode {
            blockchain: Arc::new(RwLock::new(Blockchain::new())),
            peers: Arc::new(RwLock::new(HashMap::new())),
            known_peers: Arc::new(RwLock::new(HashSet::new())),
            listen_addr,
        }
    }

    /// Start listening for incoming connections
    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error>> {
        let listener = TcpListener::bind(self.listen_addr).await?;
        println!("P2P Node listening on {}", self.listen_addr);

        loop {
            let (socket, addr) = listener.accept().await?;
            
            // Check if we should accept this connection (Sybil attack mitigation)
            if !self.should_accept_connection(addr).await {
                println!("Rejected connection from {} (security policy)", addr);
                continue;
            }

            let blockchain = Arc::clone(&self.blockchain);
            let peers = Arc::clone(&self.peers);
            let known_peers = Arc::clone(&self.known_peers);

            tokio::spawn(async move {
                if let Err(e) = Self::handle_connection(socket, addr, blockchain, peers, known_peers).await {
                    eprintln!("Error handling connection from {}: {}", addr, e);
                }
            });
        }
    }

    /// Check if we should accept a new connection (Sybil attack mitigation)
    async fn should_accept_connection(&self, addr: SocketAddr) -> bool {
        let peers = self.peers.read().await;
        
        // Check total connection limit
        if peers.len() >= MAX_TOTAL_CONNECTIONS {
            return false;
        }

        // Check connections per IP
        let ip = addr.ip();
        let connections_from_ip = peers.values()
            .filter(|p| p.address.ip() == ip)
            .map(|p| p.connection_count)
            .sum::<usize>();

        connections_from_ip < MAX_CONNECTIONS_PER_IP
    }

    /// Handle an incoming connection
    async fn handle_connection(
        mut socket: TcpStream,
        addr: SocketAddr,
        blockchain: Arc<RwLock<Blockchain>>,
        peers: Arc<RwLock<HashMap<SocketAddr, Peer>>>,
        known_peers: Arc<RwLock<HashSet<SocketAddr>>>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        println!("New connection from {}", addr);

        // Add peer to the list
        {
            let mut peers_map = peers.write().await;
            peers_map.entry(addr)
                .and_modify(|p| p.connection_count += 1)
                .or_insert_with(|| Peer::new(addr));
        }

        let mut buffer = vec![0u8; MESSAGE_BUFFER_SIZE];
        
        loop {
            let n = match socket.read(&mut buffer).await {
                Ok(0) => break, // Connection closed
                Ok(n) => n,
                Err(e) => {
                    eprintln!("Error reading from socket: {}", e);
                    break;
                }
            };

            // Validate peer reputation before processing
            let is_trusted = {
                let peers_map = peers.read().await;
                peers_map.get(&addr)
                    .map(|p| p.is_trusted())
                    .unwrap_or(false)
            };

            if !is_trusted {
                println!("Ignoring message from untrusted peer {}", addr);
                // Decrease reputation for continued bad behavior
                let mut peers_map = peers.write().await;
                if let Some(peer) = peers_map.get_mut(&addr) {
                    peer.decrease_reputation();
                }
                break;
            }

            // Parse message
            let message: Message = match serde_json::from_slice(&buffer[..n]) {
                Ok(msg) => msg,
                Err(e) => {
                    eprintln!("Error parsing message: {}", e);
                    // Decrease reputation for invalid messages
                    let mut peers_map = peers.write().await;
                    if let Some(peer) = peers_map.get_mut(&addr) {
                        peer.decrease_reputation();
                    }
                    continue;
                }
            };

            // Process message
            let response = Self::process_message(
                message,
                &blockchain,
                &peers,
                &known_peers,
                addr,
            ).await;

            // Send response if any
            if let Some(resp) = response {
                let resp_bytes = serde_json::to_vec(&resp)?;
                socket.write_all(&resp_bytes).await?;
                
                // Increase reputation for successful interaction
                let mut peers_map = peers.write().await;
                if let Some(peer) = peers_map.get_mut(&addr) {
                    peer.increase_reputation();
                }
            }
        }

        // Remove peer on disconnect
        {
            let mut peers_map = peers.write().await;
            if let Some(peer) = peers_map.get_mut(&addr) {
                peer.connection_count = peer.connection_count.saturating_sub(1);
                if peer.connection_count == 0 {
                    peers_map.remove(&addr);
                }
            }
        }

        println!("Connection closed from {}", addr);
        Ok(())
    }

    /// Process a message from a peer
    async fn process_message(
        message: Message,
        blockchain: &Arc<RwLock<Blockchain>>,
        peers: &Arc<RwLock<HashMap<SocketAddr, Peer>>>,
        known_peers: &Arc<RwLock<HashSet<SocketAddr>>>,
        from: SocketAddr,
    ) -> Option<Message> {
        match message {
            Message::GetBlockchain => {
                let chain = blockchain.read().await;
                Some(Message::Blockchain(chain.chain.clone()))
            }
            Message::Blockchain(new_chain) => {
                // Validate and potentially replace our chain
                let mut chain = blockchain.write().await;
                match chain.replace_chain(new_chain) {
                    Ok(_) => {
                        println!("Blockchain updated from peer {}", from);
                        // Increase reputation for providing valid chain
                        let mut peers_map = peers.write().await;
                        if let Some(peer) = peers_map.get_mut(&from) {
                            peer.increase_reputation();
                        }
                    }
                    Err(e) => {
                        println!("Failed to update blockchain: {}", e);
                        // Decrease reputation for invalid chain
                        let mut peers_map = peers.write().await;
                        if let Some(peer) = peers_map.get_mut(&from) {
                            peer.decrease_reputation();
                        }
                    }
                }
                None
            }
            Message::NewBlock(block) => {
                // Validate and add new block atomically
                let mut chain = blockchain.write().await;
                let latest = chain.latest_block();
                
                if block.index == latest.index + 1 && 
                   block.previous_hash == latest.hash &&
                   block.is_valid() {
                    chain.chain.push(block);
                    drop(chain); // Release lock before modifying peers
                    println!("Added new block from peer {}", from);
                    
                    // Increase reputation for valid block
                    let mut peers_map = peers.write().await;
                    if let Some(peer) = peers_map.get_mut(&from) {
                        peer.increase_reputation();
                    }
                } else {
                    drop(chain); // Release lock before modifying peers
                    println!("Rejected invalid block from peer {}", from);
                    // Decrease reputation for invalid block
                    let mut peers_map = peers.write().await;
                    if let Some(peer) = peers_map.get_mut(&from) {
                        peer.decrease_reputation();
                    }
                }
                None
            }
            Message::Ping => Some(Message::Pong),
            Message::Pong => None,
            Message::GetPeers => {
                let known = known_peers.read().await;
                let peer_list: Vec<String> = known.iter()
                    .map(|addr| addr.to_string())
                    .collect();
                Some(Message::Peers(peer_list))
            }
            Message::Peers(peer_list) => {
                // Add new peers to known peers
                let mut known = known_peers.write().await;
                for peer_str in peer_list {
                    if let Ok(addr) = peer_str.parse::<SocketAddr>() {
                        known.insert(addr);
                    }
                }
                None
            }
        }
    }

    /// Connect to a peer
    pub async fn connect_to_peer(&self, addr: SocketAddr) -> Result<(), Box<dyn std::error::Error>> {
        let mut stream = TcpStream::connect(addr).await?;
        
        // Request blockchain
        let msg = Message::GetBlockchain;
        let msg_bytes = serde_json::to_vec(&msg)?;
        stream.write_all(&msg_bytes).await?;

        // Read response
        let mut buffer = vec![0u8; SYNC_BUFFER_SIZE];
        let n = stream.read(&mut buffer).await?;
        
        if n > 0 {
            if let Ok(Message::Blockchain(chain)) = serde_json::from_slice(&buffer[..n]) {
                let mut blockchain = self.blockchain.write().await;
                let _ = blockchain.replace_chain(chain);
            }
        }

        // Add to known peers
        let mut known = self.known_peers.write().await;
        known.insert(addr);

        Ok(())
    }

    /// Add a block to the blockchain
    pub async fn add_block(&self, data: String) -> Result<(), String> {
        let mut blockchain = self.blockchain.write().await;
        blockchain.add_block(data)
    }

    /// Get the current blockchain
    pub async fn get_blockchain(&self) -> Vec<Block> {
        let blockchain = self.blockchain.read().await;
        blockchain.chain.clone()
    }

    /// Get peer statistics
    pub async fn get_peer_stats(&self) -> Vec<(SocketAddr, i32)> {
        let peers = self.peers.read().await;
        peers.iter()
            .map(|(addr, peer)| (*addr, peer.reputation))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_peer_reputation() {
        let mut peer = Peer::new("127.0.0.1:8080".parse().unwrap());
        assert_eq!(peer.reputation, 0);
        
        peer.increase_reputation();
        assert_eq!(peer.reputation, 1);
        
        peer.decrease_reputation();
        assert_eq!(peer.reputation, -4);
    }

    #[tokio::test]
    async fn test_peer_trust() {
        let mut peer = Peer::new("127.0.0.1:8080".parse().unwrap());
        assert!(peer.is_trusted());
        
        // Decrease reputation below threshold
        for _ in 0..3 {
            peer.decrease_reputation();
        }
        assert!(!peer.is_trusted());
    }
}
