# Mathematical Formulas Reference

## Margin Calculations

### Initial Margin

**Formula:**
```
Initial Margin = (Position Size × Entry Price) / Leverage
```

**Example:**
- Position Size: 10 BTC
- Entry Price: $50,000
- Leverage: 100x
- Initial Margin = (10 × 50,000) / 100 = $5,000

---

### Maintenance Margin

**Formula:**
```
Maintenance Margin = Initial Margin × Maintenance Margin Ratio
```

**Example:**
- Initial Margin: $5,000
- Maintenance Margin Ratio: 0.5% (for 100x leverage)
- Maintenance Margin = 5,000 × 0.005 = $25

---

### Margin Ratio

**Formula:**
```
Margin Ratio = (Margin + Unrealized PnL) / Position Value
```

**Example:**
- Margin: $5,000
- Unrealized PnL: +$1,000
- Position Value: $500,000 (10 BTC × $50,000)
- Margin Ratio = (5,000 + 1,000) / 500,000 = 0.012 = 1.2%

---

## PnL Calculations

### Unrealized PnL (Long Position)

**Formula:**
```
Unrealized PnL = Position Size × (Mark Price - Entry Price)
```

### Unrealized PnL (Short Position)

**Formula:**
```
Unrealized PnL = Position Size × (Entry Price - Mark Price)
```

---

## Liquidation Price Calculations

### Liquidation Price (Long Position)

**Formula:**
```
Liquidation Price = Entry Price × (1 - 1/Leverage + Maintenance Margin Ratio)
```

### Liquidation Price (Short Position)

**Formula:**
```
Liquidation Price = Entry Price × (1 + 1/Leverage - Maintenance Margin Ratio)
```

---

**Last Updated:** January 2025

