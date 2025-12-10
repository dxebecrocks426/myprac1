# Funding Rate Calculation System Architecture

## System Overview

The Funding Rate Calculation System is a high-frequency service that calculates funding rates every second and distributes hourly payments to perpetual futures positions. It ensures price convergence between perpetual contracts and spot markets.

## Architecture Diagram

```
┌─────────────────────────────────────────────────────────────┐
│                    Funding Rate Service                      │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐   │
│  │  1-Second   │    │   Hourly     │    │   Hourly     │   │
│  │  Calculator │───▶│  Aggregator  │───▶│  Payment     │   │
│  │   Loop      │    │              │    │  Distributor │   │
│  └──────────────┘    └──────────────┘    └──────────────┘   │
│         │                    │                    │         │
│         ▼                    ▼                    ▼         │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐   │
│  │   Oracle     │    │   Database   │    │   Position   │   │
│  │   Manager    │    │   (Postgres) │    │   Manager    │   │
│  └──────────────┘    └──────────────┘    └──────────────┘   │
│         │                    │                              │
│         ▼                    ▼                              │
│  ┌──────────────┐    ┌──────────────┐                       │
│  │   Redis      │    │   History    │                       │
│  │   Cache      │    │   Manager    │                       │
│  └──────────────┘    └──────────────┘                       │
│                                                               │
└─────────────────────────────────────────────────────────────┘
         │                    │                    │
         ▼                    ▼                    ▼
┌──────────────┐    ┌──────────────┐    ┌──────────────┐
│   REST API  │    │  WebSocket   │    │   Anchor     │
│             │    │   Streams     │    │   Program    │
└──────────────┘    └──────────────┘    └──────────────┘
```

## Component Details

### 1. Funding Rate Calculator
- **Frequency:** Every 1 second
- **Process:** Parallel calculation for all symbols
- **Output:** Funding rate samples stored in Redis and database

### 2. Rate Aggregator
- **Frequency:** Every 1 hour (on the hour)
- **Process:** Aggregates 3600 samples into hourly average
- **Output:** Aggregated rate for payment calculation

### 3. Payment Distributor
- **Frequency:** Every 1 hour (on the hour)
- **Process:** Calculates and distributes payments to all positions
- **Output:** Payment transactions submitted to Solana

### 4. Oracle Manager
- **Primary:** Pyth Network
- **Fallback:** Switchboard
- **Caching:** 5-second TTL

### 5. Database
- **PostgreSQL:** Historical data, payments, statistics
- **Redis:** Current rates, samples cache

## Data Flow

### Calculation Flow
1. Timer triggers every 1 second
2. Fetch prices from oracle (mark + index)
3. Calculate premium index
4. Add interest rate component
5. Clamp to ±0.05%
6. Store in Redis cache
7. Store sample in database
8. Update on-chain state

### Payment Flow
1. Hourly timer triggers
2. Aggregate 3600 samples
3. Query all open positions
4. Calculate individual payments
5. Build batch transactions
6. Submit to Solana
7. Update position margins

## Timing Schedule

```
00:00:00 - Hourly aggregation starts
00:00:01 - Payment distribution starts
00:00:02 - First calculation of new hour
...
00:59:59 - Last calculation of hour
01:00:00 - Next hourly cycle begins
```

## Performance Targets

- Calculation latency: < 50ms per symbol
- 1-second interval: Precise timing (no drift)
- Symbol support: 50+ simultaneous
- Payment distribution: 10,000+ positions within 1 minute

