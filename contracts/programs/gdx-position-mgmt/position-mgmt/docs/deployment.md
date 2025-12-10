# Position Management Deployment Guide

## Prerequisites

- Rust 1.75+
- Anchor framework 0.29+
- Solana CLI
- PostgreSQL 14+
- Node.js 18+ (for Anchor tests)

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
createdb godark_positions

cd position-service
export DATABASE_URL="postgresql://postgres:postgres@localhost/godark_positions"
sqlx migrate run
```

### 3. Configure Environment

Create `.env` file:

```bash
DATABASE_URL=postgresql://postgres:postgres@localhost/godark_positions
SOLANA_RPC_URL=http://127.0.0.1:8899
PYTH_RPC_URL=https://hermes.pyth.network
RUST_LOG=position_service=debug,info
```

## Building

```bash
# Build Anchor program
cd programs/position-management
anchor build

# Build Rust service
cd ../../position-service
cargo build --release
```

## Deployment

### Local Development

```bash
# Start Solana localnet
solana-test-validator

# Deploy program
cd programs/position-management
anchor deploy

# Start service
cd ../../position-service
cargo run
```

## Testing

```bash
# Anchor tests
cd programs/position-management
anchor test

# Rust tests
cd ../../position-service
cargo test
```

---

**Last Updated:** January 2025

