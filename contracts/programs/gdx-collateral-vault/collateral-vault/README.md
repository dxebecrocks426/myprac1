# Collateral Vault Management System


A non-custodial collateral vault management system for GoDark DEX that securely manages USDT deposits/withdrawals, enables lock/unlock operations via CPI for position management, and integrates with liquidation and settlement systems.

## Overview

The Collateral Vault Management System is the custody layer of GoDark DEX, ensuring secure, non-custodial management of all user funds. It provides:

- PDA-based vault accounts for each user
- SPL Token (USDT) deposit and withdrawal operations
- Cross-program invocations (CPI) for locking/unlocking collateral
- Internal vault-to-vault transfers for settlements/liquidations
- Real-time balance tracking and reconciliation
- Comprehensive transaction history and audit trail

## Architecture

### Components

1. **Anchor Program** (`programs/collateral-vault/`)
   - Solana smart contract for vault operations
   - PDA-based vault accounts
   - SPL Token CPI integration
   - Authorization and security checks

2. **Backend Service** (`vault-service/`)
   - Vault lifecycle management
   - Balance tracking and reconciliation
   - Transaction building and submission
   - CPI management for position operations
   - Vault monitoring and analytics
   - REST API and WebSocket streams

3. **Database** (`vault-service/migrations/`)
   - Vault records
   - Transaction history
   - Balance snapshots
   - Reconciliation logs
   - Audit trail

## Features

- **Non-Custodial**: Users maintain control of their funds
- **PDA-Based**: Each user has a unique vault account
- **SPL Token Integration**: Native USDT support
- **CPI Support**: Lock/unlock operations for position management
- **Real-Time Tracking**: Continuous balance monitoring
- **Reconciliation**: On-chain vs off-chain balance verification
- **Audit Trail**: Complete transaction history

## Performance Targets

- **Vault Support**: 10,000+ concurrent vaults
- **Deposit/Withdrawal Latency**: < 2 seconds
- **Balance Queries**: < 50ms
- **Operations Throughput**: 100+ ops/second
- **TVL Tracking**: Real-time updates

## Getting Started

### Prerequisites

- Rust 1.75+
- Anchor 0.29+
- Solana CLI tools
- PostgreSQL
- Node.js (for tests)

### Setup

1. Clone the repository
2. Install dependencies: `anchor build`
3. Run database migrations: `sqlx migrate run`
4. Start the backend service: `cargo run --bin vault-service`

## Documentation

See the `docs/` directory for detailed documentation:

- `architecture.md` - System architecture and design
- `smart-contract.md` - Anchor program documentation
- `spl-token-integration.md` - SPL Token integration guide
- `api-spec.md` - REST API specification
- `deployment.md` - Deployment guide
- `security-analysis.md` - Security analysis

## Testing

Run Anchor tests:
```bash
anchor test
```

Run integration tests:
```bash
cargo test --test integration_test
```

## License

Proprietary - GoDark DEX

