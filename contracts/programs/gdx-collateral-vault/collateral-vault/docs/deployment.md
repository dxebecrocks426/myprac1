# Collateral Vault Management System - Deployment Guide

## Prerequisites

- Rust 1.75+
- Anchor 0.29+
- Solana CLI tools
- PostgreSQL 14+
- Node.js 18+ (for tests)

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
# Create PostgreSQL database
createdb godark_vault

# Run migrations
cd vault-service
sqlx migrate run
```

### 3. Environment Variables

Create `.env` file:

```bash
# Solana
SOLANA_RPC_URL=https://api.devnet.solana.com
PROGRAM_ID=CollVault111111111111111111111111111111111

# Database
DATABASE_URL=postgresql://postgres:postgres@localhost/godark_vault

# Service
PORT=3000
LOG_LEVEL=info
```

## Building

### Anchor Program

```bash
cd collateral-vault
anchor build
```

### Backend Service

```bash
cd vault-service
cargo build --release
```

## Deployment

### 1. Deploy Anchor Program

```bash
# Deploy to devnet
anchor deploy --provider.cluster devnet

# Or deploy to mainnet
anchor deploy --provider.cluster mainnet
```

### 2. Update Program ID

After deployment, update the program ID in:
- `Anchor.toml`
- `programs/collateral-vault/src/lib.rs`
- Backend service configuration

### 3. Initialize Vault Authority

```bash
# Initialize vault authority PDA with authorized programs
solana program invoke <PROGRAM_ID> \
  --accounts <ACCOUNTS> \
  --instruction update_authorized_programs \
  -- <AUTHORIZED_PROGRAMS>
```

### 4. Start Backend Service

```bash
cd vault-service
cargo run --release
```

## Monitoring

### Health Checks

- API health: `GET /health`
- Database connection: Check logs
- RPC connection: Check logs

### Metrics

- TVL tracking
- Transaction throughput
- Balance reconciliation status
- Vault count

## Configuration

### Performance Tuning

- Database connection pool size
- RPC client timeout
- Balance tracking interval
- Vault monitoring frequency

### Security

- API rate limiting
- CORS configuration
- Authentication (if needed)
- Key management

## Troubleshooting

### Common Issues

1. **Database Connection Errors**
   - Check DATABASE_URL
   - Verify PostgreSQL is running
   - Check network connectivity

2. **RPC Errors**
   - Verify SOLANA_RPC_URL
   - Check RPC endpoint health
   - Consider using multiple RPC endpoints

3. **Transaction Failures**
   - Check SOL balance for fees
   - Verify program is deployed
   - Check account ownership

## Backup and Recovery

### Database Backups

```bash
# Backup database
pg_dump godark_vault > backup.sql

# Restore database
psql godark_vault < backup.sql
```

### On-Chain State

- All vault state is on-chain
- Database is for indexing and querying
- Can rebuild database from on-chain state

