# Liquidation Engine Deployment Guide

## Prerequisites

- Rust 1.75+
- Anchor framework 0.29+
- Solana CLI
- PostgreSQL 14+
- Redis (optional, for queue caching)

## Environment Setup

### 1. Install Dependencies

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Anchor
cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
avm install latest
avm use latest

# Install Solana CLI
sh -c "$(curl -sSfL https://release.solana.com/stable/install)"
```

### 2. Setup Database

```bash
createdb godark_liquidations

cd liquidation-service
export DATABASE_URL="postgresql://postgres:postgres@localhost/godark_liquidations"
sqlx migrate run
```

### 3. Configure Environment

Create `.env` file:

```bash
DATABASE_URL=postgresql://postgres:postgres@localhost/godark_liquidations
SOLANA_RPC_URL=http://127.0.0.1:8899
LIQUIDATOR_KEYPAIR_PATH=./liquidator-keypair.json
POSITION_MANAGEMENT_API_URL=http://localhost:8080
REDIS_URL=redis://localhost:6379
RUST_LOG=liquidation_service=debug,info
```

## Building

```bash
# Build Anchor program
cd programs/liquidation-engine
anchor build

# Build Rust service
cd ../../liquidation-service
cargo build --release
```

## Deployment

### Local Development

```bash
# Start Solana localnet
solana-test-validator

# Deploy program
cd programs/liquidation-engine
anchor deploy

# Start service
cd ../../liquidation-service
cargo run
```

## Testing

```bash
# Anchor tests
cd programs/liquidation-engine
anchor test

# Rust tests
cd ../../liquidation-service
cargo test
```

---

**Last Updated:** January 2025

