# Oracle Integration Architecture

## System Overview

```
┌─────────────┐         ┌─────────────┐
│   Pyth      │         │ Switchboard │
│   Network   │         │   Oracle    │
└──────┬──────┘         └──────┬──────┘
       │                       │
       └───────────┬───────────┘
                   │
         ┌─────────▼─────────┐
         │  Oracle Manager   │
         │  (Coordination)    │
         └─────────┬─────────┘
                   │
         ┌─────────▼─────────┐
         │ Price Aggregator  │
         │ (Consensus Calc)  │
         └─────────┬─────────┘
                   │
         ┌─────────▼─────────┐
         │   Price Cache     │
         │     (Redis)       │
         └─────────┬─────────┘
                   │
    ┌──────────────┼──────────────┐
    │              │              │
┌───▼────┐   ┌─────▼─────┐   ┌───▼────┐
│  API   │   │ WebSocket │   │Database│
│ Server │   │  Streams  │   │ (PG)   │
└────────┘   └───────────┘   └────────┘
```

## Data Flow

### Price Update Flow

1. **Oracle Manager** fetches prices from Pyth and Switchboard in parallel
2. **Price Aggregator** calculates consensus (median, outlier detection)
3. **Price Cache** stores latest price in Redis (60s TTL)
4. **Database** stores price history for analytics
5. **WebSocket** broadcasts update to subscribers
6. **API** serves cached price on request

### Failover Flow

1. Try Pyth → Success: Use price
2. Try Pyth → Fail/Stale: Try Switchboard
3. Switchboard → Success: Use price, mark Pyth as degraded
4. Both fail → Return error, use cached price if available

## Components

### Oracle Manager

- Coordinates multiple oracle sources
- Maintains WebSocket subscriptions
- Implements circuit breakers
- Tracks source health

### Price Aggregator

- Normalizes prices to standard scale
- Calculates median (manipulation-resistant)
- Detects outliers (> threshold deviation)
- Weighted averaging by confidence

### Health Monitor

- Tracks price freshness
- Detects large price jumps
- Measures source reliability
- Generates alerts

### Price Cache (Redis)

- Stores latest prices (60s TTL)
- Publishes updates to subscribers
- Fast access for API queries

### Database (PostgreSQL)

- Price history (time series)
- Oracle health metrics
- Price deviations
- Source reliability statistics
- Price alerts

## Integration Points

### Funding Rate System

- Provides mark price for funding rate calculation
- Real-time price updates trigger rate recalculation

### Liquidation Engine

- Provides current prices for liquidation checks
- Price change notifications trigger position scanning

### Position Management

- Price updates for PnL calculation
- Mark price for position valuation

### Settlement Relayer

- Price data for settlement verification
- Historical prices for dispute resolution

## Performance Targets

- **Price Update Latency:** < 500ms from oracle
- **Symbol Support:** 50+ simultaneous
- **Query Throughput:** 1000+ queries/second
- **Cache Hit Rate:** > 95%
- **Uptime:** 99.9%

