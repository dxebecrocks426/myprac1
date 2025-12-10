# Deployment Guide

## Prerequisites

### Required Software

- **Rust 1.75+** - [Install Rust](https://www.rust-lang.org/tools/install)
- **Anchor Framework 0.29+** - [Install Anchor](https://www.anchor-lang.com/docs/installation)
- **Solana CLI** - [Install Solana](https://docs.solana.com/cli/install-solana-cli-tools)
- **Node.js 18+** (for Anchor tests) - [Install Node.js](https://nodejs.org/)

**Note:** SQLite is used for the database and is embedded in the Rust service - no separate database installation required.

### System Requirements

- **CPU:** 2+ cores
- **Memory:** 2GB+ RAM
- **Storage:** 10GB+ free space
- **Network:** Low latency connection to Solana RPC endpoint

---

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

# Verify installations
rustc --version
anchor --version
solana --version
```

### 2. Configure Environment Variables

**Note:** SQLite database is created automatically when the service starts. No manual database setup is required.

Create `.env` file in `relayer-service/`:

```bash
# Solana Configuration
SOLANA_RPC_URL=http://127.0.0.1:8899  # Localnet
# SOLANA_RPC_URL=https://api.devnet.solana.com  # Devnet
# SOLANA_RPC_URL=https://api.mainnet-beta.solana.com  # Mainnet

# Relayer Keypair (base58 encoded)
RELAYER_KEYPAIR=your_base58_encoded_keypair_here

# Database Configuration (SQLite - created automatically)
DATABASE_URL=sqlite:./relayer.db

# Service Configuration
BATCH_WINDOW_MS=1000
MAX_BATCH_SIZE=50
MAX_RETRIES=3

# Logging
RUST_LOG=relayer_service=debug,info
```

### 4. Generate Relayer Keypair

```bash
# Generate new keypair
solana-keygen new -o relayer-keypair.json

# Get public key
solana-keygen pubkey relayer-keypair.json

# Export as base58 (for RELAYER_KEYPAIR env var)
# Use a tool or script to convert keypair.json to base58
```

---

## Building the Project

### 1. Build Anchor Program

```bash
cd programs/settlement-relayer
anchor build
```

This will:
- Compile the Rust program
- Generate the IDL (Interface Definition Language)
- Create the program binary

### 2. Build Relayer Service

```bash
cd relayer-service
cargo build --release
```

---

## Deployment Steps

### Local Development

#### 1. Start Solana Localnet

```bash
# Terminal 1: Start local validator
solana-test-validator

# Terminal 2: Set cluster to localnet
solana config set --url localhost
```

#### 2. Deploy Anchor Program

```bash
cd programs/settlement-relayer

# Deploy to localnet
anchor deploy

# Or using anchor test (deploys automatically)
anchor test
```

#### 3. Update Program ID

After deployment, update the program ID in:
- `programs/settlement-relayer/src/lib.rs` - `declare_id!()`
- `Anchor.toml` - `[programs.localnet]`

#### 4. Start Relayer Service

**Note:** The SQLite database and tables are created automatically when the service starts. No migration step is required.

```bash
cd relayer-service
cargo run
```

The service will start on `http://localhost:8080`

---

### Devnet Deployment

#### 1. Configure for Devnet

```bash
# Set Solana cluster to devnet
solana config set --url https://api.devnet.solana.com

# Airdrop SOL (for transaction fees)
solana airdrop 2 $(solana address)
```

#### 2. Update Anchor.toml

```toml
[provider]
cluster = "Devnet"
wallet = "~/.config/solana/id.json"

[programs.devnet]
settlement_relayer = "YOUR_PROGRAM_ID"
```

#### 3. Deploy Program

```bash
cd programs/settlement-relayer
anchor build
anchor deploy --provider.cluster devnet
```

#### 4. Update Environment Variables

```bash
export SOLANA_RPC_URL="https://api.devnet.solana.com"
export RELAYER_KEYPAIR="your_devnet_keypair_base58"
```

#### 5. Start Service

```bash
cd relayer-service
cargo run --release
```

---

### Mainnet Deployment

**⚠️ WARNING:** Mainnet deployment requires careful security considerations.

#### 1. Security Checklist

- [ ] Relayer keypair stored securely (hardware wallet recommended)
- [ ] Database credentials secured
- [ ] RPC endpoint uses authentication
- [ ] Rate limiting enabled
- [ ] Monitoring and alerting configured
- [ ] Backup and recovery procedures tested

#### 2. Deploy Program

```bash
# Set to mainnet
solana config set --url https://api.mainnet-beta.solana.com

# Build and deploy
cd programs/settlement-relayer
anchor build
anchor deploy --provider.cluster mainnet
```

#### 3. Production Configuration

Use environment-specific configuration:

```bash
# Production .env
SOLANA_RPC_URL=https://your-rpc-endpoint.com
RELAYER_KEYPAIR=<secure_keypair>
DATABASE_URL=sqlite:/var/lib/godark/relayer.db  # Use absolute path for production
BATCH_WINDOW_MS=1000
MAX_BATCH_SIZE=50
RUST_LOG=relayer_service=info
```

#### 4. Run as Service

**Using systemd:**

Create `/etc/systemd/system/settlement-relayer.service`:

```ini
[Unit]
Description=Settlement Relayer Service
After=network.target

[Service]
Type=simple
User=godark
WorkingDirectory=/opt/godark/settlement-relayer/relayer-service
EnvironmentFile=/opt/godark/settlement-relayer/.env
ExecStart=/opt/godark/settlement-relayer/relayer-service/target/release/relayer-service
Restart=always
RestartSec=10

[Install]
WantedBy=multi-user.target
```

Enable and start:

```bash
sudo systemctl enable settlement-relayer
sudo systemctl start settlement-relayer
sudo systemctl status settlement-relayer
```

**Using Docker:**

Create `Dockerfile`:

```dockerfile
FROM rust:1.75 as builder
WORKDIR /app
COPY relayer-service/Cargo.toml relayer-service/Cargo.lock ./
COPY relayer-service/src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/relayer-service /usr/local/bin/
CMD ["relayer-service"]
```

Build and run:

```bash
docker build -t settlement-relayer .
docker run -d \
  --name settlement-relayer \
  --env-file .env \
  -p 8080:8080 \
  settlement-relayer
```

---

## Verification

### 1. Health Check

```bash
curl http://localhost:8080/health
```

Should return `200 OK`

### 2. Submit Test Trade

```bash
curl -X POST http://localhost:8080/trades \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": "7xKXtg2CZ3qZ4WNVwpbKxJbJ6vT1nYZE8",
    "symbol": "BTC-USDT-PERP",
    "side": "LONG",
    "quantity": 10.0,
    "price": 50000.0,
    "timestamp": 1704067200000
  }'
```

### 3. Check Settlement Status

```bash
# Get statistics
curl http://localhost:8080/settlement/stats

# Check batch status (use batch_id from database)
curl http://localhost:8080/settlement/status/BATCH_ID
```

### 4. Verify On-Chain

```bash
# Check transaction on Solana Explorer
# https://explorer.solana.com/tx/SIGNATURE

# Or using CLI
solana confirm SIGNATURE
```

---

## Monitoring

### Logs

```bash
# View logs (systemd)
sudo journalctl -u settlement-relayer -f

# View logs (Docker)
docker logs -f settlement-relayer
```

### Metrics

Monitor these metrics:
- Trades per second
- Settlement latency
- Success/failure rates
- Database connection pool
- Solana RPC latency

### Alerts

Set up alerts for:
- Settlement failures
- High latency (> 3 seconds)
- Database connection issues
- RPC endpoint failures

---

## Troubleshooting

### Common Issues

#### 1. Program Deployment Fails

**Error:** `Error: Account not found`

**Solution:**
- Ensure Solana CLI is configured correctly
- Check wallet has sufficient SOL for rent
- Verify program ID matches Anchor.toml

#### 2. Database Connection Fails

**Error:** `Connection refused` or `Unable to open database file`

**Solution:**
- Verify DATABASE_URL is correct (format: `sqlite:./relayer.db` or `sqlite:/absolute/path/to/relayer.db`)
- Ensure the directory for the database file exists and is writable
- Check file permissions on the database file and parent directory
- The database and tables are created automatically on first run - no manual setup needed

#### 3. Transaction Submission Fails

**Error:** `Transaction failed`

**Solution:**
- Check relayer keypair has sufficient SOL
- Verify RPC endpoint is accessible
- Check compute budget is sufficient
- Review transaction logs for details

#### 4. High Latency

**Symptoms:** Settlement takes > 3 seconds

**Solution:**
- Check Solana network congestion
- Verify RPC endpoint latency
- Review batch size configuration
- Check database performance

---

## Backup & Recovery

### Database Backup

```bash
# Backup SQLite database (simply copy the file)
cp relayer.db backup_$(date +%Y%m%d).db

# Or use sqlite3 for SQL dump
sqlite3 relayer.db .dump > backup_$(date +%Y%m%d).sql

# Restore database
cp backup_20250101.db relayer.db
# Or restore from SQL dump
sqlite3 relayer.db < backup_20250101.sql
```

### Keypair Backup

**⚠️ CRITICAL:** Store relayer keypair securely:
- Use hardware wallet for production
- Encrypt keypair files
- Store backups in secure location
- Never commit keypairs to git

---

## Scaling

### Horizontal Scaling

To run multiple relayer instances:

1. Use load balancer for API endpoints
2. **Note:** SQLite doesn't support concurrent writes from multiple processes. For multiple instances:
   - Use a shared database file with WAL mode (SQLite's Write-Ahead Logging)
   - Or use a single relayer instance with horizontal scaling at the API level
   - Or migrate to PostgreSQL for production multi-instance deployments
3. Consider sharding by symbol or time window
4. Implement leader election for batch processing

### Vertical Scaling

Increase resources:
- More CPU cores for parallel processing
- More RAM for larger trade queues
- Faster network for lower latency
- SSD storage for database

---

## Security Best Practices

1. **Key Management**
   - Use hardware wallets for production
   - Rotate keypairs regularly
   - Never expose private keys

2. **Network Security**
   - Use HTTPS for API endpoints
   - Implement rate limiting
   - Use firewall rules
   - Enable DDoS protection

3. **Database Security**
   - Use file system permissions to restrict database file access
   - Regular backups (copy database file)
   - Monitor for suspicious activity
   - For production, consider using encrypted SQLite or migrating to PostgreSQL

4. **Monitoring**
   - Log all operations
   - Monitor for anomalies
   - Set up alerts
   - Regular security audits

---

**Last Updated:** January 2025

