# Settlement Relayer & Batch Processing System

**GoDark DEX Component** - Bridges off-chain trade execution with on-chain settlement on Solana.

## Overview

This system enables high-frequency trading by batching multiple trades into efficient on-chain transactions while maintaining cryptographic proof of execution. It sits between the matching engine and the blockchain, handling the critical path from trade execution to on-chain settlement.

## Architecture

```
Matching Engine → [Batch Accumulator] → [Net Position Calc] → [Merkle Tree] → 
[Transaction Builder] → Solana RPC → [Settlement Monitor]
```

## Key Features

- **1-second batch windows** - Accumulates trades in 1-second intervals
- **100+ trades/second throughput** - Handles high-frequency trading
- **< 2 second settlement latency** - From batch close to on-chain confirmation
- **Merkle tree verification** - Cryptographic proof of batch integrity
- **Net position calculation** - Minimizes on-chain transactions
- **Automatic retry** - Handles failures with exponential backoff
- **No trade loss** - Persistent storage ensures reliability

## Project Structure

```
settlement-relayer/
├── programs/
│   └── settlement-relayer/      # Anchor program (Solana smart contract)
├── relayer-service/             # Rust backend service
├── migrations/                  # Database migrations
├── tests/                       # Integration and load tests
└── docs/                        # Documentation
```

## Quick Start

### Prerequisites

- Rust 1.75+
- Anchor framework 0.29+
- Solana CLI tools

**Note:** SQLite is used for the database and is embedded in the Rust service - no separate database installation required.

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
   cd programs/settlement-relayer
   anchor build
   ```

3. **Run tests:**
   ```bash
   anchor test
   ```

4. **Start relayer service:**
   ```bash
   cd relayer-service
   cargo run
   ```

## Components

### 1. Anchor Program (`programs/settlement-relayer/`)
- Solana smart contract for on-chain settlement
- PDA-based vault management
- Merkle root verification
- Position account updates

### 2. Relayer Service (`relayer-service/`)
- Batch accumulator (1-second windows)
- Net position calculator
- Merkle tree builder
- Transaction builder & submitter
- Settlement monitor

### 3. Database (`migrations/`)
- Pending trades storage
- Settlement batch tracking
- Settlement history
- Failed settlement retry queue

## Configuration

See `relayer-service/config.toml` for configuration options:
- RPC endpoint
- Batch window duration
- Max batch size
- Retry parameters
- Database connection

## Testing

The settlement-relayer supports three testing methods to ensure consistency across local development, local CI, and GitHub Actions:

### Method 1: Local Testing with Manual Validator

Run tests locally with a manually started validator:

```bash
cd gdx-settlement-relayer/settlement-relayer

# Terminal 1: Start Solana test validator
solana-test-validator --reset

# Terminal 2: Build, deploy, and test
anchor build
anchor deploy
cargo test --manifest-path=./tests/Cargo.toml --test integration_test -- --nocapture
```

**Prerequisites:**
- Solana CLI installed and in PATH
- Anchor CLI installed (`avm use 0.32.1`)
- Validator running on `http://127.0.0.1:8899`

### Method 2: Local CI with nektos/act

Run the full CI pipeline locally using nektos/act (matches GitHub Actions exactly):

```bash
cd gdx
./run-act-settlement-relayer.sh
```

**Prerequisites:**
- Docker installed and running
- nektos/act installed (`brew install act` on macOS)
- Uses `gdx-golden-image:latest` container (same as GitHub Actions)

**Note:** On Apple Silicon (ARM64), the script automatically uses an external validator running on the host for better performance.

### Method 3: GitHub Actions CI

Automatic testing on pull requests and pushes to main branch:

- Uses the same workflow file as nektos/act (`.github/workflows/settlement-relayer-ci.yml`)
- Runs in `gdx-golden-image:latest` container
- Automatically starts validator, builds, deploys, and runs tests

**Workflow:** `.github/workflows/settlement-relayer-ci.yml`

### Test Configuration

Tests read configuration from `tests/config.json`:
```json
{
  "program_id": "Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS",
  "rpc_url": "http://127.0.0.1:8899"
}
```

The CI workflow automatically generates this file with the correct program ID and RPC URL.

## Documentation

Comprehensive documentation is available in the [`docs/`](./docs/) directory:

- **[Architecture](./docs/architecture.md)** - System architecture, components, data flow, and design decisions
- **[API Specification](./docs/api-spec.md)** - REST API endpoints, request/response formats, and integration examples
- **[Deployment Guide](./docs/deployment.md)** - Step-by-step deployment instructions for local, devnet, and mainnet
- **[Smart Contract Docs](./docs/smart-contract.md)** - Solana Anchor program documentation, account structures, and instructions

See [docs/README.md](./docs/README.md) for documentation index.

## Performance Targets

- **Throughput:** 100+ trades/second
- **Batch Window:** 1 second (strictly enforced)
- **Settlement Latency:** < 2 seconds (batch close to on-chain confirmation)
- **Reliability:** No trade loss under any failure scenario

## License

Confidential - GoQuant recruitment assignment

