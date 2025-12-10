# Deployment Guide

## Prerequisites

- Rust 1.75+
- Anchor framework 0.29+
- Solana CLI tools
- PostgreSQL 14+
- Redis 7+

## Environment Setup

### 1. Database Setup

```bash
# Create database
createdb godark_oracle

# Run migrations
psql godark_oracle < migrations/001_initial_schema.sql
```

### 2. Redis Setup

```bash
# Start Redis
redis-server

# Or use Docker
docker run -d -p 6379:6379 redis:7
```

### 3. Environment Variables

Create `.env` file:

```bash
SOLANA_RPC_URL=https://api.mainnet-beta.solana.com
DATABASE_URL=postgresql://postgres:postgres@localhost/godark_oracle
REDIS_URL=redis://127.0.0.1:6379
```

## Building

### Anchor Program

```bash
cd programs/oracle-integration
anchor build
anchor deploy
```

### Backend Service

```bash
cd oracle-service
cargo build --release
```

## Running

### Development

```bash
cd oracle-service
cargo run
```

### Production

```bash
cd oracle-service
./target/release/oracle-service
```

## Monitoring

### Health Checks

- API: `GET /oracle/health`
- Database: Check connection pool
- Redis: Check connection

### Metrics

- Price update latency
- Cache hit rate
- Oracle source health
- Error rates

## Configuration

### Oracle Config (On-Chain)

Initialize oracle config for each symbol:

```rust
initialize_oracle_config(
    symbol: "SOLUSD",
    pyth_feed: <pyth_feed_pubkey>,
    switchboard_aggregator: <switchboard_aggregator_pubkey>,
    max_staleness: 30,
    max_confidence: 1000,
    max_deviation: 100,
)
```

### Service Config

- `max_staleness_seconds`: 30
- `max_deviation_bps`: 100 (1%)
- `max_price_jump_percentage`: 5%

## Troubleshooting

### Price Updates Not Working

1. Check RPC connection
2. Verify oracle feed addresses
3. Check database connection
4. Review logs for errors

### High Latency

1. Check RPC endpoint performance
2. Verify Redis is running
3. Check database query performance
4. Review network latency

### Oracle Failures

1. Check source health status
2. Verify feed addresses are correct
3. Check for RPC rate limits
4. Review circuit breaker status

