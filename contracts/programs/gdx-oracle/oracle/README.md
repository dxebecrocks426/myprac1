# Oracle Integration & Price Feed System

**GoDark DEX Component** - Multi-oracle price feed system with validation, failover, and manipulation detection.

## Overview

The Oracle Integration & Price Feed System provides reliable, manipulation-resistant price data for mark price calculation, funding rates, and liquidations. It integrates multiple oracle sources (Pyth Network and Switchboard) with consensus validation and automatic failover mechanisms.

## Key Features

- **Multi-Oracle Support** - Pyth Network and Switchboard integration
- **Consensus Calculation** - Median-based price aggregation
- **Manipulation Detection** - Outlier detection and rejection
- **Automatic Failover** - Seamless switching between oracle sources
- **Health Monitoring** - Real-time oracle health tracking
- **High Performance** - < 500ms price update latency
- **99.9% Uptime** - Reliable price data availability

## Project Structure

```
oracle-integration/
├── programs/
│   └── oracle-integration/      # Anchor program (Solana smart contract)
├── oracle-service/                # Rust backend service
├── migrations/                    # Database migrations
├── tests/                         # Integration and chaos tests
└── docs/                          # Documentation
```

## Quick Start

### Prerequisites

- Rust 1.75+
- Anchor framework 0.29+
- Solana CLI tools
- PostgreSQL 14+
- Redis 7+

### Setup

1. **Build Anchor program:**
   ```bash
   cd programs/oracle-integration
   anchor build
   ```

2. **Run tests:**
   ```bash
   anchor test
   ```

3. **Start oracle service:**
   ```bash
   cd oracle-service
   cargo run
   ```

## Components

### 1. Anchor Program (`programs/oracle-integration/`)
- Solana smart contract for on-chain price validation
- Pyth and Switchboard price reading
- Consensus price validation
- Oracle configuration management

### 2. Oracle Service (`oracle-service/`)
- Pyth Client - Pyth Network integration
- Switchboard Client - Switchboard integration
- Price Aggregator - Consensus calculation
- Oracle Manager - Source coordination
- Health Monitor - Oracle health tracking
- Price Cache - Redis caching
- REST API & WebSocket - Price data access

### 3. Database (`migrations/`)
- Price history
- Oracle health metrics
- Price deviations
- Source reliability statistics
- Price alerts

## Performance Targets

- **Price Update Latency:** < 500ms from oracle
- **Symbol Support:** 50+ simultaneous
- **Query Throughput:** 1000+ queries/second
- **Cache Hit Rate:** > 95%
- **Uptime:** 99.9%

## Documentation

See `docs/` directory for comprehensive documentation:
- [Architecture](./docs/architecture.md)
- [Oracle Integration](./docs/oracle-integration.md)
- [API Specification](./docs/api-spec.md)
- [Deployment Guide](./docs/deployment.md)
- [Smart Contract Docs](./docs/smart-contract.md)

## License

Confidential - GoQuant recruitment assignment

