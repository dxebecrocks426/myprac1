# Funding Rate Calculation System

**GoDark DEX Component** - High-frequency funding rate calculation and hourly payment distribution for perpetual futures.

## Overview

The Funding Rate Calculation System calculates funding rates every second (86,400 calculations per day) and distributes hourly payments between long and short position holders. This mechanism ensures perpetual contract prices converge with spot prices through economic incentives.

## Key Features

- **1-Second Calculation Interval** - Precise timing for funding rate updates
- **Hourly Payment Distribution** - Aggregates 3600 samples and distributes payments
- **50+ Symbol Support** - Parallel processing for multiple trading pairs
- **Oracle Integration** - Pyth Network with Switchboard fallback
- **High Performance** - Sub-50ms calculation latency per symbol
- **Redis Caching** - Fast access to current rates
- **Historical Tracking** - Complete funding rate history and statistics

## Project Structure

```
funding-rate/
├── programs/
│   └── funding-rate/          # Anchor program (Solana smart contract)
├── funding-service/            # Rust backend service
├── migrations/                 # Database migrations
├── tests/                      # Integration and stress tests
└── docs/                       # Documentation
```

## Quick Start

### Prerequisites

- Rust 1.75+
- Anchor framework 0.29+
- Solana CLI tools
- PostgreSQL
- Redis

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
   cd programs/funding-rate
   anchor build
   ```

3. **Run tests:**
   ```bash
   anchor test
   ```

4. **Start funding service:**
   ```bash
   cd funding-service
   cargo run
   ```

## Components

### 1. Anchor Program (`programs/funding-rate/`)
- Solana smart contract for on-chain funding rate state
- Funding rate calculation and storage
- Hourly payment application
- Historical rate tracking

### 2. Funding Service (`funding-service/`)
- Funding Rate Calculator - 1-second calculation loop
- Oracle Manager - Pyth/Switchboard integration
- Rate Aggregator - Hourly aggregation of samples
- Payment Distributor - Hourly payment distribution
- History Manager - Historical data and statistics
- Redis Cache - Fast rate access

### 3. Database (`migrations/`)
- Funding rate history
- Payment records
- Statistics and metrics

## Performance Targets

- **Calculation Latency:** < 50ms per symbol
- **1-Second Interval:** Precise timing (no drift)
- **Symbol Support:** 50+ simultaneous
- **Payment Distribution:** 10,000+ positions within 1 minute

## Funding Rate Formula

```
Premium Index = (Mark Price - Index Price) / Index Price
Interest Rate = 0.01% / 86400 seconds
Funding Rate = Premium Index + Interest Rate
Clamped Rate = max(-0.05%, min(0.05%, Funding Rate))

Hourly Payment = Position Size × Avg(Funding Rates over hour) × 1 hour
```

## Documentation

See `docs/` directory for comprehensive documentation:
- [Architecture](./docs/architecture.md)
- [Funding Mechanics](./docs/funding-mechanics.md)
- [API Specification](./docs/api-spec.md)
- [Deployment Guide](./docs/deployment.md)
- [Smart Contract Docs](./docs/smart-contract.md)

## License

Confidential - GoQuant recruitment assignment

