# Oracle Integration Guide

## Overview

The Oracle Integration & Price Feed System integrates multiple oracle sources (Pyth Network and Switchboard) to provide reliable, manipulation-resistant price data for GoDark DEX.

## Pyth Network Integration

### Account Structure

Pyth Network stores price feeds in Solana accounts. Each price feed account contains:
- Current price (with exponent)
- Confidence interval
- Timestamp
- Previous price (for TWAP calculations)

### Reading Pyth Prices

```rust
use pyth_sdk_solana::load_price_feed_from_account_info;

let account_info = rpc_client.get_account(price_feed_id)?;
let price_feed = load_price_feed_from_account_info(&price_feed_id, &account_info)?;
let price_data = price_feed.get_current_price()?;
```

### Price Normalization

Pyth prices use fixed-point arithmetic with an exponent. To normalize:
```rust
let normalized_price = price_data.price as f64 / 10_f64.powi(price_data.expo);
```

## Switchboard Integration

### Aggregator Account Structure

Switchboard uses aggregator accounts that collect data from multiple oracle nodes:
- Current result value
- Update timestamp
- Oracle consensus count
- Confidence level

### Reading Switchboard Prices

```rust
// Read aggregator account
let account_data = rpc_client.get_account(aggregator_id)?;
// Deserialize AggregatorAccountData
// Extract current result
```

## Price Normalization Methodology

Both Pyth and Switchboard use different exponent formats. The system normalizes all prices to a standard scale (exponent -8) for comparison:

1. **If source exponent < base exponent (-8):**
   - Multiply by 10^(exponent - base_exponent)

2. **If source exponent > base exponent (-8):**
   - Divide by 10^(base_exponent - exponent)

3. **If source exponent == base exponent:**
   - Use price as-is

## Consensus Calculation

### Median Calculation

The system uses median price (manipulation-resistant) when multiple sources are available:

1. Normalize all prices to same scale
2. Sort prices
3. Select middle value (or average of two middle values)

### Outlier Detection

Prices deviating more than the configured threshold (default 1%) from the median are rejected:

```
deviation = |price - median| / median
if deviation > max_deviation_threshold:
    reject price
```

### Weighted Average

When confidence intervals are available, prices are weighted by confidence:

```
weighted_price = Σ(price_i × confidence_i) / Σ(confidence_i)
```

## Failover Mechanism

1. **Primary:** Try Pyth first
2. **Fallback:** If Pyth fails or stale, use Switchboard
3. **Circuit Breaker:** If source fails repeatedly, mark as degraded
4. **Recovery:** Periodically retry degraded sources

## Configuration

### Oracle Config (On-Chain)

- `max_staleness`: Maximum age in seconds (default: 30)
- `max_confidence`: Maximum confidence interval in basis points
- `max_deviation`: Maximum deviation threshold in basis points (default: 100 = 1%)

### Service Config (Backend)

- `SOLANA_RPC_URL`: Solana RPC endpoint
- `REDIS_URL`: Redis connection string
- `DATABASE_URL`: PostgreSQL connection string

