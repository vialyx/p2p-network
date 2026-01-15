mod blockchain;
mod p2p;

use p2p::P2PNode;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== P2P Blockchain Network ===");
    println!("This is a mini blockchain with P2P networking and security features");
    println!("Features:");
    println!("  - Basic blockchain with proof of work");
    println!("  - P2P networking for blockchain synchronization");
    println!("  - Sybil attack mitigation (connection limits per IP)");
    println!("  - Peer reputation system");
    println!("  - Message validation");
    println!();

    // Get port from command line or use default
    let args: Vec<String> = env::args().collect();
    let port = if args.len() > 1 {
        args[1].parse::<u16>().unwrap_or(8080)
    } else {
        8080
    };

    let listen_addr = format!("127.0.0.1:{}", port).parse()?;
    let node = P2PNode::new(listen_addr);

    // Add some initial blocks
    println!("Creating initial blockchain...");
    node.add_block("First transaction: Alice -> Bob 10 coins".to_string()).await?;
    node.add_block("Second transaction: Bob -> Charlie 5 coins".to_string()).await?;
    
    // Display blockchain
    let chain = node.get_blockchain().await;
    println!("\nInitial Blockchain (length: {}):", chain.len());
    for block in &chain {
        println!("  Block #{}: {} (hash: {}...)", 
            block.index, 
            block.data,
            &block.hash[..16]
        );
    }

    // Connect to peer if specified
    if args.len() > 2 {
        let peer_addr = args[2].parse()?;
        println!("\nConnecting to peer at {}...", peer_addr);
        match node.connect_to_peer(peer_addr).await {
            Ok(_) => println!("Successfully connected to peer"),
            Err(e) => println!("Failed to connect to peer: {}", e),
        }
        
        // Display updated blockchain
        let chain = node.get_blockchain().await;
        println!("\nUpdated Blockchain (length: {}):", chain.len());
        for block in &chain {
            println!("  Block #{}: {} (hash: {}...)", 
                block.index, 
                block.data,
                &block.hash[..16]
            );
        }
    }

    println!("\nStarting P2P node on {}...", listen_addr);
    println!("To connect another node, run: cargo run <port> {}", listen_addr);
    println!("Press Ctrl+C to stop\n");

    // Start the node
    node.start().await?;

    Ok(())
}
