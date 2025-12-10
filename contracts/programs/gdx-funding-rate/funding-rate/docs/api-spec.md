# Funding Rate API Specification

## Base URL
```
http://localhost:8083
```

## Endpoints

### GET /funding/current/:symbol
Get current funding rate for a symbol.

**Response:**
```json
{
  "symbol": "BTC/USDT",
  "funding_rate": "0.0001",
  "mark_price": "50000.00",
  "index_price": "49000.00",
  "premium_index": "0.0204",
  "timestamp": 1234567890
}
```

### GET /funding/history/:symbol
Get historical funding rates.

**Query Parameters:**
- `start_time` (optional): ISO 8601 timestamp
- `end_time` (optional): ISO 8601 timestamp
- `limit` (optional): Number of records

**Response:**
```json
{
  "rates": [
    {
      "timestamp": "2024-01-01T00:00:00Z",
      "funding_rate": "0.0001",
      "mark_price": "50000.00",
      "index_price": "49000.00",
      "premium_index": "0.0204"
    }
  ]
}
```

### GET /funding/payments/:position_id
Get payment history for a position.

**Response:**
```json
{
  "payments": [
    {
      "id": "uuid",
      "symbol": "BTC/USDT",
      "payment_timestamp": "2024-01-01T00:00:00Z",
      "funding_rate": "0.0001",
      "position_size": "10000.00",
      "payment_amount": "0.0417",
      "payment_direction": "LONG_PAYS_SHORT",
      "status": "CONFIRMED"
    }
  ]
}
```

### GET /funding/stats/:symbol
Get funding rate statistics.

**Query Parameters:**
- `period` (optional): 1h, 24h, 7d, 30d

**Response:**
```json
{
  "avg_rate": "0.0001",
  "max_rate": "0.0005",
  "min_rate": "-0.0005",
  "total_samples": 3600
}
```

### GET /funding/next-payment
Get next payment time.

**Response:**
```json
{
  "next_payment_time": "2024-01-01T01:00:00Z",
  "seconds_remaining": 3600
}
```

### GET /funding/all-current
Get current rates for all symbols.

**Response:**
```json
{
  "rates": [
    {
      "symbol": "BTC/USDT",
      "funding_rate": "0.0001",
      ...
    }
  ]
}
```

## WebSocket Streams

### ws://host/funding/:symbol/stream
Real-time funding rate updates.

**Message Types:**
- `rate_update`: New funding rate calculated
- `payment_notification`: Hourly payment distributed
- `alert`: Premium/discount alerts

