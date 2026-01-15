# P2P Blockchain Network

[![Donate](https://img.shields.io/badge/Donate-PayPal-blue.svg)](https://paypal.me/vialyx)

A mini blockchain implementation with P2P networking and security features, built as a learning project for Week 12 of the Rust/Security/Blockchain study plan.

## Features

### Blockchain
- **Basic blockchain data structure** with blocks linked by cryptographic hashes
- **Hash validation** using SHA-256
- **Chain validation** to ensure integrity
- **Automatic chain synchronization** with peers

### P2P Networking
- **Asynchronous TCP-based networking** using Tokio
- **Peer-to-peer communication** for blockchain synchronization
- **Automatic peer discovery** and management
- **Message protocol** for blockchain operations

### Security Features

This implementation addresses common P2P network attacks:

#### 1. Sybil Attack Mitigation
- **Connection limits per IP**: Maximum 3 connections per IP address
- **Total connection limit**: Maximum 50 total peer connections
- **Reputation system**: Peers earn reputation for good behavior and lose it for bad behavior

#### 2. Peer Reputation System
- Peers start with neutral reputation (0)
- Good behavior (valid messages, valid blocks) increases reputation
- Bad behavior (invalid messages, invalid blocks) decreases reputation
- Peers below minimum reputation threshold (-10) are ignored

#### 3. Message Validation
- All incoming messages are validated before processing
- Invalid messages decrease peer reputation
- Multiple invalid messages can lead to peer blacklisting

#### 4. Blockchain Validation
- New blocks are validated before adding to the chain
- Chain replacement only accepts longer valid chains
- Prevents malicious peers from corrupting the blockchain

## Architecture

```
src/
├── main.rs          # Entry point and demo application
├── blockchain.rs    # Blockchain data structures and validation
└── p2p.rs          # P2P networking and security layer
```

### Key Components

- **Block**: Individual block in the blockchain with index, timestamp, data, previous hash, and current hash
- **Blockchain**: Chain of blocks with validation and synchronization logic
- **P2PNode**: Network node that manages connections, peers, and message routing
- **Peer**: Represents a connected peer with reputation tracking
- **Message**: Protocol for communication between peers

## Building and Running

### Prerequisites
- Rust 1.70 or later
- Cargo

### Build
```bash
cargo build
```

### Run Tests
```bash
cargo test
```

### Run a Single Node
```bash
cargo run
```

This starts a node on the default port 8080.

### Run Multiple Nodes

Start the first node:
```bash
cargo run 8080
```

In another terminal, start a second node that connects to the first:
```bash
cargo run 8081 127.0.0.1:8080
```

In another terminal, start a third node that connects to the second:
```bash
cargo run 8082 127.0.0.1:8081
```

The nodes will automatically synchronize their blockchains!

## Usage Example

When you run the application, you'll see output like:

```
=== P2P Blockchain Network ===
This is a mini blockchain with P2P networking and security features
Features:
  - Basic blockchain with proof of work
  - P2P networking for blockchain synchronization
  - Sybil attack mitigation (connection limits per IP)
  - Peer reputation system
  - Message validation

Creating initial blockchain...

Initial Blockchain (length: 3):
  Block #0: Genesis Block (hash: a7ffc6f8bf1ed76...)
  Block #1: First transaction: Alice -> Bob 10 coins (hash: 5d41402abc4b2a7...)
  Block #2: Second transaction: Bob -> Charlie 5 coins (hash: 7d793037a0760b4...)

Starting P2P node on 127.0.0.1:8080...
To connect another node, run: cargo run <port> 127.0.0.1:8080
Press Ctrl+C to stop

P2P Node listening on 127.0.0.1:8080
```

## Security Considerations

### Implemented Protections

1. **Sybil Attack Prevention**
   - Limits connections per IP to prevent a single attacker from overwhelming the network
   - Total connection cap prevents resource exhaustion
   - Reputation system makes it harder for attackers to maintain influence

2. **Message Validation**
   - All messages are parsed and validated before processing
   - Invalid messages are rejected and decrease peer reputation
   - Prevents malformed message attacks

3. **Blockchain Integrity**
   - All blocks are validated using cryptographic hashes
   - Chain replacement only accepts valid, longer chains
   - Prevents chain poisoning attacks

### Known Limitations

This is a learning project and has several limitations:

- No encryption of network traffic (plaintext JSON messages)
- No authentication mechanism for peers
- Simple reputation system (could be more sophisticated)
- No persistence (blockchain is lost when the node stops)
- No consensus mechanism beyond longest chain
- No transaction validation or digital signatures
- Vulnerable to eclipse attacks if all peers are malicious

## Learning Objectives

This project demonstrates:

✅ Basic blockchain data structures and validation
✅ P2P networking with asynchronous Rust (Tokio)
✅ Sybil attack mitigation strategies
✅ Peer reputation systems
✅ Message validation and security
✅ Network protocol design
✅ Distributed system synchronization

## Dependencies

- `tokio`: Asynchronous runtime for networking
- `serde` & `serde_json`: Serialization/deserialization
- `sha2`: Cryptographic hashing
- `chrono`: Timestamp handling
- `rand`: Random number generation

## Future Enhancements

Potential improvements for learning:

- [ ] Add persistence (save blockchain to disk)
- [ ] Implement proper consensus (Proof of Work, Proof of Stake)
- [ ] Add transaction validation and digital signatures
- [ ] Implement TLS for encrypted communication
- [ ] Add peer authentication mechanism
- [ ] Implement more sophisticated Sybil attack prevention
- [ ] Add metrics and monitoring
- [ ] Implement transaction pool
- [ ] Add smart contract support

## License

This is a learning project created for educational purposes.

## Resources

- [Bitcoin Whitepaper](https://bitcoin.org/bitcoin.pdf)
- [Ethereum Whitepaper](https://ethereum.org/en/whitepaper/)
- [The Sybil Attack](https://www.microsoft.com/en-us/research/publication/the-sybil-attack/)
- [Tokio Async Runtime](https://tokio.rs/)
