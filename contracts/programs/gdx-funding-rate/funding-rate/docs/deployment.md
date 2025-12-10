# Deployment Guide

## Prerequisites

- Rust 1.75+
- Anchor framework 0.29+
- Solana CLI tools
- PostgreSQL 14+
- Redis 7+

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

### 2. Database Setup

```bash
# Create database
createdb godark_funding

# Run migrations
psql godark_funding < migrations/001_initial_schema.sql
```

### 3. Redis Setup

```bash
# Start Redis
redis-server

# Or use Docker
docker run -d -p 6379:6379 redis:7
```

## Configuration

### Environment Variables

```bash
export DATABASE_URL="postgresql://postgres:postgres@localhost/godark_funding"
export REDIS_URL="redis://127.0.0.1:6379"
export FUNDING_SYMBOLS="BTC/USDT,ETH/USDT,SOL/USDT"
export SOLANA_RPC_URL="https://api.mainnet-beta.solana.com"
export ANCHOR_WALLET="~/.config/solana/id.json"
```

## Deployment Steps

### 1. Build Anchor Program

```bash
cd programs/funding-rate
anchor build
anchor deploy
```

### 2. Build and Run Service

```bash
cd funding-service
cargo build --release
cargo run
```

## Monitoring

- Check calculation metrics in database
- Monitor Redis cache hit rates
- Track payment distribution success rates
- Monitor API response times

