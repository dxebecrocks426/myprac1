# Risk Management Guide

## Overview

The Position Management System implements comprehensive risk management to ensure protocol solvency and protect users from excessive losses.

## Position Monitoring

### Real-Time Monitoring

The Position Monitor continuously monitors all open positions:
- **Update Frequency:** Every 100ms
- **Oracle Integration:** Fetches mark prices from Pyth/Switchboard
- **PnL Calculation:** Updates unrealized PnL for all positions
- **Margin Ratio:** Calculates margin ratio for risk assessment

### Monitoring Process

1. **Fetch Mark Prices:** Get current prices for all symbols
2. **Update Positions:** For each open position:
   - Calculate unrealized PnL
3. **Calculate Margin Ratio:** (Margin + Unrealized PnL) / Position Value
4. **Assess Risk:** Compare margin ratio to maintenance margin
5. **Alert:** Emit warnings/alerts for risky positions

---

## Margin Call Process

### Warning Threshold

**Trigger:** Margin Ratio < 1.0% but > 0.5%

**Actions:**
- Log warning message
- Publish WebSocket alert to user
- Flag position for closer monitoring

**User Options:**
- Add margin to reduce leverage
- Close position partially
- Close position completely

---

## Liquidation Triggers

### Critical Threshold

**Trigger:** Margin Ratio < 0.5%

**Actions:**
- Emit critical alert
- Notify liquidation engine
- Position eligible for liquidation

**Liquidation Process:**
1. Liquidation engine receives alert
2. Verifies position is below maintenance margin
3. Executes liquidation at liquidation price
4. Liquidator receives reward
5. Remaining margin returned to user (if any)

---

## Protocol Safety Mechanisms

### 1. Leverage Tier Limits

Prevents excessive leverage:
- Maximum leverage: 1000x
- Position size limits per tier
- Dynamic tier selection based on size

### 2. Maintenance Margin

Ensures positions have sufficient collateral:
- Minimum margin ratio enforced
- Prevents positions from going negative
- Protects protocol from bad debt

### 3. Liquidation Price

Automatic liquidation trigger:
- Calculated on position open/modify
- Updated when position changes
- Prevents positions from becoming underwater

### 4. Insurance Fund

Covers bad debt from liquidations:
- Funded by protocol fees
- Used when liquidation doesn't cover losses
- Ensures protocol solvency

---

## Risk Metrics

### User-Level Risk

**Total Exposure:**
```
Total Exposure = Σ(Position Size × Mark Price)
```

**Total Collateral:**
```
Total Collateral = Σ(Margin)
```

**Portfolio Margin Ratio:**
```
Portfolio Margin Ratio = (Total Collateral + Total Unrealized PnL) / Total Exposure
```

### Liquidation Risk Score

**Formula:**
```
Risk Score = (Liquidation Price - Mark Price) / Entry Price
```

**Interpretation:**
- **< 0.01 (1%):** Critical - Immediate liquidation risk
- **0.01 - 0.02 (1-2%):** Warning - Approaching liquidation
- **> 0.02 (2%):** Safe - Adequate margin buffer

---

## Best Practices

### For Users

1. **Monitor Margin Ratio:** Keep above 2% for safety
2. **Use Stop Losses:** Set stop-loss orders to limit losses
3. **Manage Leverage:** Don't use maximum leverage unnecessarily
4. **Diversify:** Don't concentrate all capital in one position
5. **Monitor Positions:** Check positions regularly

### For Protocol

1. **Regular Audits:** Audit margin calculations
2. **Oracle Monitoring:** Monitor oracle price feeds
3. **Liquidation Testing:** Test liquidation scenarios
4. **Risk Limits:** Enforce position size limits
5. **Insurance Fund:** Maintain adequate insurance fund

---

**Last Updated:** January 2025

