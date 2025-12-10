# Oracle Integration API Specification

## REST API Endpoints

### GET /oracle/price/:symbol

Get current consensus price for a symbol.

**Response:**
```json
{
  "symbol": "SOLUSD",
  "price": "100.50",
  "confidence": "0.10",
  "timestamp": 1234567890,
  "sources": ["Pyth", "Switchboard"]
}
```

### GET /oracle/prices

Get all symbol prices.

**Response:**
```json
{
  "prices": [
    {
      "symbol": "SOLUSD",
      "price": "100.50",
      "confidence": "0.10",
      "timestamp": 1234567890,
      "sources": ["Pyth", "Switchboard"]
    }
  ]
}
```

### GET /oracle/history/:symbol

Get price history for a symbol.

**Query Parameters:**
- `start_time` (optional): ISO 8601 timestamp
- `end_time` (optional): ISO 8601 timestamp
- `limit` (optional): Maximum number of records

**Response:**
```json
[
  {
    "symbol": "SOLUSD",
    "timestamp": "2024-01-01T00:00:00Z",
    "price": "100.50",
    "confidence": "0.10",
    "source": "Pyth"
  }
]
```

### GET /oracle/sources/:symbol

Get prices from all sources for a symbol.

**Response:**
```json
{
  "symbol": "SOLUSD",
  "sources": [
    {
      "source": "Pyth",
      "price": "100.50",
      "confidence": "0.10",
      "timestamp": 1234567890
    },
    {
      "source": "Switchboard",
      "price": "100.48",
      "confidence": "0.12",
      "timestamp": 1234567890
    }
  ]
}
```

### GET /oracle/health

Get oracle health status.

**Response:**
```json
{
  "sources": [
    {
      "source": "PYTH",
      "status": "Healthy"
    },
    {
      "source": "SWITCHBOARD",
      "status": "Healthy"
    }
  ],
  "overall_health": "HEALTHY"
}
```

## WebSocket Streams

### ws://host/oracle/:symbol/stream

Real-time price updates for a symbol.

**Message Format:**
```json
{
  "type": "price_update",
  "data": {
    "symbol": "SOLUSD",
    "price": "100.50",
    "confidence": "0.10",
    "timestamp": 1234567890
  }
}
```

**Message Types:**
- `price_update`: New price update
- `health_alert`: Oracle health issue
- `anomaly_detected`: Large price movement detected

## Error Responses

All errors follow this format:
```json
{
  "error": "Error message",
  "code": "ERROR_CODE"
}
```

**Status Codes:**
- `200`: Success
- `404`: Symbol not found
- `500`: Internal server error

