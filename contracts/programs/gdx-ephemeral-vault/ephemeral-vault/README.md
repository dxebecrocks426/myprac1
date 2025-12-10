# Ephemeral Vault System

**GoDark DEX Component** - Temporary session-based wallets with delegation for gasless trading.

## Overview

The Ephemeral Vault System enables gasless trading through temporary, session-based wallets. Users connect their main wallet once per session, and the system creates an ephemeral wallet that receives delegated authority for trading. The ephemeral wallet automatically receives SOL deposits for transaction fees, allowing users to execute 100+ orders per session without constant manual signing.

## Key Features

- **Session-Based Wallets** - Temporary wallets for trading sessions
- **Delegation Authority** - Parent wallet delegates trading permissions
- **Auto-Deposit SOL** - Automatic SOL deposits for transaction fees
- **Gasless Trading** - Execute trades without constant signing
- **Secure Key Management** - Encrypted storage of ephemeral keypairs
- **Automatic Cleanup** - Expired sessions automatically cleaned up
- **1000+ Concurrent Sessions** - Support for high-scale usage

## Project Structure

```
ephemeral-vault/
├── programs/
│   └── ephemeral-vault/          # Anchor program (Solana smart contract)
├── vault-service/                # Rust backend service
├── migrations/                   # Database migrations
├── tests/                        # Integration and stress tests
└── docs/                         # Documentation
```

## Quick Start

### Prerequisites

- Rust 1.75+
- Anchor framework 0.29+
- Solana CLI tools
- PostgreSQL

### Setup

1. **Install dependencies:**
   ```bash
   # Install Anchor
   cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
   avm install latest
   avm use latest

   # Install Solana CLI
   sh -c "$(curl -sSfL https://release.solana.com/stable/install)"
   ```

2. **Build Anchor program:**
   ```bash
   cd programs/ephemeral-vault
   anchor build
   ```

3. **Run tests:**
   ```bash
   anchor test
   ```

4. **Start vault service:**
   ```bash
   cd vault-service
   cargo run
   ```

## Components

### 1. Anchor Program (`programs/ephemeral-vault/`)
- Solana smart contract for on-chain vault management
- Vault creation and delegation
- Auto-deposit for SOL
- Delegated trade execution
- Session expiry and cleanup

### 2. Vault Service (`vault-service/`)
- Session Manager - Ephemeral wallet lifecycle
- Key Manager - Secure keypair storage
- Delegation Manager - Delegation handling
- Auto-Deposit Calculator - SOL deposit automation
- Vault Monitor - Vault monitoring and cleanup
- Transaction Signer - Ephemeral wallet signing

### 3. Database (`migrations/`)
- Session tracking and analytics
- Delegation history
- Transaction history
- Encrypted keypair storage

## Performance Targets

- **Session Creation:** < 500ms
- **Transaction Signing:** < 50ms
- **Concurrent Sessions:** 1000+ simultaneous
- **Orders per Session:** 100+ without manual signing

## Documentation

See `docs/` directory for comprehensive documentation:
- [Architecture](./docs/architecture.md)
- [Session Mechanics](./docs/session-mechanics.md)
- [API Specification](./docs/api-spec.md)
- [Deployment Guide](./docs/deployment.md)
- [Smart Contract Docs](./docs/smart-contract.md)

## License

Confidential - GoQuant recruitment assignment

