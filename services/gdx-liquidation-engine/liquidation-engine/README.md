# Liquidation Engine

**GoDark DEX Component** - Real-time position monitoring and automatic liquidation system for perpetual futures trading.

## Overview

The Liquidation Engine is a critical risk management component that monitors undercollateralized positions, executes partial and full liquidations, and manages an insurance fund to protect protocol solvency. It prevents systemic losses from cascading liquidations during volatile market conditions.

## Key Features

- **Real-Time Monitoring** - Scans 10,000+ positions every second
- **Sub-Second Detection** - Identifies liquidatable positions within 100ms
- **Partial & Full Liquidations** - Minimizes market impact with partial liquidations
- **Priority Queue** - Processes most urgent liquidations first
- **Insurance Fund** - Absorbs bad debt from failed liquidations
- **Liquidator Rewards** - 2.5% reward for successful liquidations
- **100+ Concurrent Liquidations** - Handles burst liquidations during volatility

## Project Structure

```
liquidation-engine/
├── programs/
│   └── liquidation-engine/      # Anchor program (Solana smart contract)
├── liquidation-service/         # Rust backend service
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
- Redis (optional, for queue caching)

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
   cd programs/liquidation-engine
   anchor build
   ```

3. **Run tests:**
   ```bash
   anchor test
   ```

4. **Start liquidation service:**
   ```bash
   cd liquidation-service
   cargo run
   ```

## Components

### 1. Anchor Program (`programs/liquidation-engine/`)
- Solana smart contract for on-chain liquidation execution
- Partial and full liquidation instructions
- Insurance fund management
- Liquidation record tracking

### 2. Liquidation Service (`liquidation-service/`)
- Position Scanner - Identifies liquidatable positions
- Liquidation Queue - Priority queue for liquidations
- Liquidation Executor - Transaction building and submission
- Insurance Fund Manager - Bad debt coverage
- Liquidator Rewards - Reward calculation and distribution

### 3. Database (`migrations/`)
- Liquidation history and analytics
- Queue management
- Insurance fund transactions
- Liquidator statistics
- Failed liquidation tracking

## Performance Targets

- **Position Scanning:** 10,000+ positions in < 1 second
- **Liquidation Detection:** < 100ms from price change
- **Liquidation Execution:** < 500ms from detection
- **Concurrent Liquidations:** 100+ simultaneous

## Documentation

See `docs/` directory for comprehensive documentation:
- [Architecture](./docs/architecture.md)
- [Liquidation Mechanics](./docs/liquidation-mechanics.md)
- [API Specification](./docs/api-spec.md)
- [Deployment Guide](./docs/deployment.md)
- [Smart Contract Docs](./docs/smart-contract.md)

## License

Confidential - GoQuant recruitment assignment

