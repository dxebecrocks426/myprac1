# Liquidation Engine API Specification

## Base URL

```
http://localhost:8081
```

## REST Endpoints

### Get Pending Liquidations

**GET** `/liquidations/pending`

Get positions at risk of liquidation.

**Query Parameters:**
- `limit` (integer, optional) - Maximum number of results
- `min_margin_ratio` (decimal, optional) - Filter by minimum margin ratio

**Response:**

**200 OK**
```json
{
  "positions": [
    {
      "position_id": "uuid",
      "margin_ratio": "0.0045",
      "priority_score": "222.22",
      "symbol": "BTC-USDT-PERP",
      "owner": "user_id"
    }
  ]
}
```

---

### Get Liquidation History

**GET** `/liquidations/history`

Get recent liquidation events.

**Query Parameters:**
- `limit` (integer, optional) - Maximum number of results
- `liquidator` (string, optional) - Filter by liquidator address
- `symbol` (string, optional) - Filter by symbol

**Response:**

**200 OK**
```json
{
  "liquidations": [
    {
      "id": "uuid",
      "position_id": "uuid",
      "liquidator": "address",
      "liquidation_type": "FULL",
      "liquidated_size": "10.0",
      "liquidation_price": "48000.0",
      "liquidator_reward": "12000.0",
      "bad_debt": "15000.0",
      "status": "CONFIRMED",
      "created_at": "2025-01-01T00:00:00Z"
    }
  ]
}
```

---

### Get Liquidation Details

**GET** `/liquidations/:id`

Get specific liquidation details.

**Response:**

**200 OK**
```json
{
  "liquidation": {
    "id": "uuid",
    "position_id": "uuid",
    "liquidator": "address",
    "liquidation_type": "PARTIAL",
    "liquidated_size": "5.0",
    "liquidation_price": "49500.0",
    "margin_before": "5000.0",
    "margin_after": "2500.0",
    "liquidator_reward": "6187.5",
    "bad_debt": "0.0",
    "solana_tx_signature": "signature",
    "status": "CONFIRMED"
  }
}
```

---

### Get Insurance Fund Status

**GET** `/insurance-fund/status`

Get insurance fund balance and health.

**Response:**

**200 OK**
```json
{
  "balance": "100000.0",
  "utilization_ratio": "0.15",
  "health_status": "HEALTHY",
  "total_contributions": "1000000.0",
  "total_bad_debt_covered": "150000.0"
}
```

---

### Get Liquidator Statistics

**GET** `/liquidators/stats`

Get liquidator performance statistics.

**Query Parameters:**
- `liquidator` (string, optional) - Filter by specific liquidator

**Response:**

**200 OK**
```json
{
  "liquidators": [
    {
      "liquidator_address": "address",
      "total_liquidations": 50,
      "total_rewards": "50000.0",
      "successful_liquidations": 48,
      "failed_liquidations": 2,
      "last_liquidation_at": "2025-01-01T00:00:00Z"
    }
  ]
}
```

---

## WebSocket API

### Liquidation Stream

**WS** `/ws/liquidations/stream`

Real-time stream of liquidation events and alerts.

**Message Types:**

1. **liquidation_event**
```json
{
  "type": "liquidation_event",
  "liquidation_id": "uuid",
  "position_id": "uuid",
  "liquidation_type": "PARTIAL",
  "data": {
    "liquidator": "address",
    "liquidated_size": "5.0",
    "liquidator_reward": "6187.5"
  }
}
```

2. **at_risk_alert**
```json
{
  "type": "at_risk_alert",
  "position_id": "uuid",
  "margin_ratio": "0.0045",
  "priority_score": "222.22"
}
```

3. **insurance_fund_update**
```json
{
  "type": "insurance_fund_update",
  "balance": "100000.0",
  "utilization_ratio": "0.15",
  "health_status": "HEALTHY"
}
```

---

**Last Updated:** January 2025

