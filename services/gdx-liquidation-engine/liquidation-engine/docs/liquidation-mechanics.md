# Liquidation Mechanics

## Overview

The Liquidation Engine protects protocol solvency by automatically liquidating undercollateralized positions before losses exceed collateral. This document explains when positions become liquidatable, how liquidations are executed, and how bad debt is handled.

## When Positions Become Liquidatable

### Margin Ratio Calculation

A position becomes liquidatable when its margin ratio falls below the maintenance margin ratio:

```
Margin Ratio = (Margin + Unrealized PnL) / Position Value
```

**Liquidation Trigger:**
```
Margin Ratio < Maintenance Margin Ratio
```

### Maintenance Margin Ratios by Leverage Tier

- **20x leverage:** 2.5% maintenance margin
- **50x leverage:** 1.0% maintenance margin
- **100x leverage:** 0.5% maintenance margin
- **500x leverage:** 0.25% maintenance margin
- **1000x leverage:** 0.1% maintenance margin

### Example

**Position:**
- Size: 10 BTC
- Entry Price: $50,000
- Leverage: 100x
- Margin: $5,000
- Maintenance Margin Ratio: 0.5%

**Price drops to $49,500:**
- Position Value: 10 × $49,500 = $495,000
- Unrealized PnL: 10 × ($49,500 - $50,000) = -$5,000
- Margin Ratio: ($5,000 - $5,000) / $495,000 = 0% < 0.5% ✓ **LIQUIDATABLE**

---

## Partial vs Full Liquidation

### Partial Liquidation

**Criteria:**
- Margin ratio < maintenance margin but > (maintenance margin / 2)
- Reduces position size by 50% (or amount needed to restore margin)

**Process:**
1. Calculate liquidation amount (50% of position size)
2. Execute liquidation at current mark price
3. Calculate liquidator reward (2.5% of liquidated value)
4. Update position account
5. Return remaining margin to user

**Example:**
- Position Size: 10 BTC
- Partial Liquidation: 5 BTC
- Liquidation Price: $49,500
- Liquidated Value: 5 × $49,500 = $247,500
- Liquidator Reward: $247,500 × 2.5% = $6,187.50
- Remaining Position: 5 BTC

### Full Liquidation

**Criteria:**
- Margin ratio < (maintenance margin / 2)
- Partial liquidation insufficient to restore margin
- Position must be closed completely

**Process:**
1. Close entire position
2. Calculate final PnL
3. If margin positive: pay liquidator fee, return rest to user
4. If margin negative (bad debt): transfer to insurance fund
5. Close position account

**Example:**
- Position Size: 10 BTC
- Entry Price: $50,000
- Liquidation Price: $48,000
- Final PnL: 10 × ($48,000 - $50,000) = -$20,000
- Margin: $5,000
- Final Margin: $5,000 - $20,000 = -$15,000 (BAD DEBT)
- Insurance Fund covers: $15,000

---

## Liquidator Reward Calculation

### Reward Formula

```
Liquidator Reward = Liquidated Value × 2.5%
```

Where:
- Liquidated Value = Liquidated Size × Liquidation Price

### Example

**Partial Liquidation:**
- Liquidated Size: 5 BTC
- Liquidation Price: $49,500
- Liquidated Value: $247,500
- Reward: $247,500 × 0.025 = $6,187.50

**Full Liquidation:**
- Position Size: 10 BTC
- Liquidation Price: $48,000
- Liquidated Value: $480,000
- Reward: $480,000 × 0.025 = $12,000

---

## Bad Debt Handling

### When Bad Debt Occurs

Bad debt occurs when a position's final margin is negative after liquidation:

```
Bad Debt = Max(0, -Final Margin)
```

Where:
```
Final Margin = Initial Margin + Unrealized PnL
```

### Insurance Fund Coverage

1. **Check Insurance Fund Balance:**
   - If balance >= bad debt: Cover from insurance fund
   - If balance < bad debt: Critical alert, protocol at risk

2. **Update Insurance Fund:**
   - Deduct bad debt from balance
   - Update total_bad_debt_covered
   - Recalculate utilization_ratio

3. **Utilization Ratio:**
   ```
   Utilization Ratio = Total Bad Debt Covered / Total Contributions
   ```

### Example

**Position:**
- Margin: $5,000
- Final PnL: -$20,000
- Final Margin: -$15,000
- Bad Debt: $15,000

**Insurance Fund:**
- Balance: $100,000
- After Coverage: $100,000 - $15,000 = $85,000
- Utilization Ratio: $15,000 / $100,000 = 15%

---

## Liquidation Process Flow

### 1. Detection Phase

```
Position Scanner (every 1 second)
  ↓
Calculate Margin Ratio
  ↓
Check if < Maintenance Margin
  ↓
Add to Liquidation Queue
```

### 2. Queue Processing

```
Liquidation Queue (priority ordered)
  ↓
Check Cooldown Period (30 seconds)
  ↓
Determine Liquidation Type (Partial/Full)
  ↓
Execute Liquidation
```

### 3. Execution Phase

```
Build Transaction
  ↓
Sign with Liquidator Keypair
  ↓
Submit with High Priority Fee
  ↓
Wait for Confirmation
  ↓
Handle Bad Debt (if any)
```

### 4. Post-Liquidation

```
Update Liquidation Record
  ↓
Update Position Status
  ↓
Distribute Liquidator Reward
  ↓
Update Insurance Fund (if bad debt)
  ↓
Emit Events
```

---

## Security Measures

### 1. Oracle Price Freshness

- Verify oracle price is < 30 seconds old
- Prevent liquidation with stale prices
- Reject liquidations if price too old

### 2. Cooldown Period

- 30 seconds between liquidation attempts per position
- Prevents rapid-fire liquidations
- Allows position to recover if possible

### 3. Concurrent Liquidation Prevention

- Check LiquidationState account
- Prevent multiple liquidators from liquidating same position
- First transaction wins

### 4. Position Liquidatability Verification

- Verify margin ratio < maintenance margin
- Double-check on-chain before executing
- Prevent liquidation of healthy positions

---

## Edge Cases

### 1. Oracle Failure

- Skip liquidation if oracle unavailable
- Retry when oracle recovers
- Log failed attempts

### 2. Transaction Failure

- Retry failed liquidations
- Exponential backoff
- Max retry attempts: 3

### 3. Insurance Fund Depletion

- Critical alert when fund low
- May need to pause liquidations
- Emergency fund replenishment required

### 4. Price Manipulation

- Use multiple oracle sources
- Validate confidence intervals
- Reject suspicious prices

---

**Last Updated:** January 2025

