# Position Management System

**GoDark DEX Component** - Manages leveraged positions with precise margin calculations, PnL tracking, and risk management.

## Overview

This system is the core of the trading platform, managing user positions with leverage up to 1000x while ensuring protocol solvency. It handles the complete lifecycle of trading positions from opening to closing, including all margin and PnL calculations.

## Key Features

- **Leverage Tiers** - Dynamic leverage limits (20x, 50x, 100x, 500x, 1000x) based on position size
- **Precise Margin Calculations** - Fixed-point arithmetic for accurate margin requirements
- **Real-time PnL Tracking** - Unrealized and realized PnL with funding rate integration
- **Position Monitoring** - Continuous monitoring with < 100ms latency
- **Risk Management** - Liquidation price calculation and margin ratio tracking
- **10,000+ Concurrent Positions** - High-performance position management

## Project Structure

```
position-management/
├── programs/
│   └── position-management/      # Anchor program (Solana smart contract)
├── position-service/             # Rust backend service
├── migrations/                   # Database migrations
├── tests/                        # Integration and load tests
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
   cd programs/position-management
   anchor build
   ```

3. **Run tests:**
   ```bash
   anchor test
   ```

4. **Start position service:**
   ```bash
   cd position-service
   cargo run
   ```

## Components

### 1. Anchor Program (`programs/position-management/`)
- Solana smart contract for on-chain position management
- Leverage tier validation
- Margin calculations
- Position lifecycle management

### 2. Position Service (`position-service/`)
- Position Manager - Lifecycle management
- Margin Calculator - Precise margin calculations
- PnL Tracker - Realized/unrealized PnL
- Position Monitor - Real-time monitoring
- Oracle Client - Price feed integration

### 3. Database (`migrations/`)
- Position storage and history
- Position modifications audit trail
- PnL snapshots
- User statistics
- Risk metrics

## Performance Targets

- **Concurrent Positions:** 10,000+
- **PnL Update Latency:** < 100ms
- **Position Query Latency:** < 50ms
- **Operations/Second:** 100+

## Documentation

-docs/ directory for comprehensive documentation:
- [Architecture](./docs/architecture.md)
- [Mathematical Formulas](./docs/formulas.md)
- [API Specification](./docs/api-spec.md)
- [Deployment Guide](./docs/deployment.md)
- [Smart Contract Docs](./docs/smart-contract.md)
- [Risk Management Guide](./docs/risk-management.md)

## License

Confidential - GoQuant recruitment assignment

