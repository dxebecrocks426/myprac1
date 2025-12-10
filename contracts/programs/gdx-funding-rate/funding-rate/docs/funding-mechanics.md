# Funding Rate Mechanics

## Overview

Funding rates are periodic payments between long and short position holders that ensure perpetual futures prices converge with spot prices. The system calculates funding rates every second and distributes payments hourly.

## Funding Rate Formula

### Premium Index Calculation

The premium index measures the difference between the mark price (perpetual futures price) and the index price (spot price):

```
Premium Index = (Mark Price - Index Price) / Index Price
```

**Example:**
- Mark Price: $50,000
- Index Price: $49,000
- Premium Index = ($50,000 - $49,000) / $49,000 = 0.0204 (2.04%)

### Interest Rate Component

A small interest rate component is added to the premium index:

```
Interest Rate = 0.01% / 86400 seconds
```

This represents a 0.01% daily interest rate, divided by the number of seconds in a day.

### Final Funding Rate

```
Funding Rate = Premium Index + Interest Rate
```

### Rate Clamping

To prevent manipulation, funding rates are clamped to a maximum range:

```
Clamped Rate = max(-0.05%, min(0.05%, Funding Rate))
```

This ensures funding rates stay within ±0.05% per second.

## Payment Calculation

### Hourly Aggregation

Funding rates are calculated every second (3,600 times per hour). The hourly payment uses the average of all 3,600 samples:

```
Average Funding Rate = Sum(All Rates) / 3600
```

### Payment Formula

The payment amount for a position is calculated as:

```
Payment = Position Size × Average Funding Rate × 1 hour
```

Since funding rates are calculated per second, and payments are made hourly:

```
Payment = Position Size × Average Rate × (3600 seconds / 86400 seconds)
Payment = Position Size × Average Rate / 24
```

### Payment Direction

- **Positive Funding Rate:** Longs pay shorts
  - Long positions: Payment deducted from margin
  - Short positions: Payment added to margin

- **Negative Funding Rate:** Shorts pay longs
  - Short positions: Payment deducted from margin
  - Long positions: Payment added to margin

## Examples

### Example 1: Long Pays Short

- Position Size: 10,000 USDT
- Average Funding Rate: 0.01% (0.0001)
- Payment = 10,000 × 0.0001 / 24 = 0.0417 USDT
- Long position pays 0.0417 USDT
- Short position receives 0.0417 USDT

### Example 2: Short Pays Long

- Position Size: 5,000 USDT
- Average Funding Rate: -0.02% (-0.0002)
- Payment = 5,000 × (-0.0002) / 24 = -0.0417 USDT
- Short position pays 0.0417 USDT
- Long position receives 0.0417 USDT

## Timing

- **Calculation Frequency:** Every 1 second
- **Payment Frequency:** Every 1 hour (on the hour)
- **Samples per Hour:** 3,600 (1 per second)

## Rate Limits

- **Maximum Rate:** +0.05% per second
- **Minimum Rate:** -0.05% per second
- **Daily Maximum:** ±43.2% (if rate stays at limit)

## Economic Purpose

Funding rates serve to:

1. **Price Convergence:** Incentivize arbitrageurs to bring perpetual prices in line with spot
2. **Market Efficiency:** Reduce price discrepancies between perpetual and spot markets
3. **Risk Management:** Provide compensation for position holders based on market conditions

