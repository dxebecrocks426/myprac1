# Position Management API Specification

## Base URL

```
http://localhost:8080
```

## Authentication

Currently, the API does not require authentication. In production, implement API key authentication or OAuth2.

## REST Endpoints

### Health Check

**GET** `/health`

Check if the service is running.

**Response:**
- **200 OK** - Service is healthy

---

### Open Position

**POST** `/positions/open`

Open a new leveraged position.

**Request Body:**
```json
{
  "symbol": "BTC-USDT-PERP",
  "side": "LONG",
  "size": "10.0",
  "leverage": 100,
  "entry_price": "50000.0"
}
```

**Field Descriptions:**
- `symbol` (string, required) - Trading pair symbol
- `side` (string, required) - "LONG" or "SHORT"
- `size` (string, required) - Position size (decimal as string)
- `leverage` (integer, required) - Leverage multiplier (1-1000)
- `entry_price` (string, required) - Entry price (decimal as string)

**Response:**

**200 OK**
```json
{
  "position_id": "uuid",
  "status": "opened"
}
```

**400 Bad Request**
```json
{
  "error": "Invalid leverage or position size"
}
```

---

### Get Position

**GET** `/positions/:id`

Get position details including real-time PnL.

**Path Parameters:**
- `id` (string, required) - Position UUID

**Response:**

**200 OK**
```json
{
  "position": {
    "id": "uuid",
    "owner": "user_id",
    "symbol": "BTC-USDT-PERP",
    "side": "LONG",
    "size": "10.0",
    "entry_price": "50000.0",
    "margin": "5000.0",
    "leverage": 100,
    "unrealized_pnl": "0.0",
    "realized_pnl": "0.0",
    "funding_accrued": "0.0",
    "liquidation_price": "49750.0",
    "status": "OPEN",
    "created_at": "2025-01-01T00:00:00Z",
    "updated_at": "2025-01-01T00:00:00Z"
  },
  "unrealized_pnl": "20000.0",
  "margin_ratio": "0.0481",
  "liquidation_price": "49750.0"
}
```

**404 Not Found**
```json
{
  "error": "Position not found"
}
```

---

### Modify Position

**PUT** `/positions/:id/modify`

Modify an existing position.

**Path Parameters:**
- `id` (string, required) - Position UUID

**Request Body:**
```json
{
  "modification_type": "INCREASE",
  "size_delta": "5.0",
  "new_price": "52000.0"
}
```

**Modification Types:**
- `INCREASE` - Increase position size (requires `size_delta` and `new_price`)
- `DECREASE` - Decrease position size (requires `size_delta` and `new_price`)
- `ADD_MARGIN` - Add margin (requires `margin_delta`)
- `REMOVE_MARGIN` - Remove margin (requires `margin_delta`)

**Response:**

**200 OK**
```json
{
  "position": { ... },
  "unrealized_pnl": "25000.0",
  "margin_ratio": "0.05",
  "liquidation_price": "49800.0"
}
```

---

### Close Position

**DELETE** `/positions/:id/close`

Close a position completely.

**Path Parameters:**
- `id` (string, required) - Position UUID

**Query Parameters:**
- `exit_price` (string, required) - Exit price

**Response:**

**200 OK**
```json
{
  "position_id": "uuid",
  "realized_pnl": "50000.0",
  "status": "closed"
}
```

---

### Get User Positions

**GET** `/users/:id/positions`

Get all positions for a user.

**Path Parameters:**
- `id` (string, required) - User ID

**Query Parameters:**
- `status` (string, optional) - Filter by status: "OPEN" | "CLOSED" | "LIQUIDATING"

**Response:**

**200 OK**
```json
{
  "positions": [
    {
      "id": "uuid",
      "symbol": "BTC-USDT-PERP",
      "side": "LONG",
      "size": "10.0",
      ...
    }
  ]
}
```

---

### Get PnL History

**GET** `/positions/:id/pnl-history`

Get historical PnL snapshots for a position.

**Path Parameters:**
- `id` (string, required) - Position UUID

**Query Parameters:**
- `interval` (string, optional) - "HOURLY" | "DAILY"

**Response:**

**200 OK**
```json
{
  "snapshots": [
    {
      "id": "uuid",
      "position_id": "uuid",
      "unrealized_pnl": "20000.0",
      "realized_pnl": "0.0",
      "mark_price": "52000.0",
      "margin_ratio": "0.0481",
      "snapshot_time": "2025-01-01T12:00:00Z",
      "interval_type": "HOURLY"
    }
  ]
}
```

---

## WebSocket API

### Connect to Position Stream

**WS** `/ws/positions/:id/stream`

Real-time stream of position updates.

**Message Format:**
```json
{
  "type": "position_update" | "pnl_update" | "margin_alert" | "position_event",
  "position_id": "uuid",
  "data": { ... }
}
```

**Message Types:**

1. **position_update**
```json
{
  "type": "position_update",
  "position_id": "uuid",
  "data": {
    "size": "10.0",
    "margin": "5000.0",
    "unrealized_pnl": "20000.0",
    "margin_ratio": "0.0481"
  }
}
```

2. **pnl_update**
```json
{
  "type": "pnl_update",
  "position_id": "uuid",
  "unrealized_pnl": "20000.0",
  "margin_ratio": "0.0481"
}
```

3. **margin_alert**
```json
{
  "type": "margin_alert",
  "position_id": "uuid",
  "margin_ratio": "0.0045",
  "risk_level": "CRITICAL"
}
```

4. **position_event**
```json
{
  "type": "position_event",
  "event": "opened" | "modified" | "closed",
  "position_id": "uuid",
  "data": { ... }
}
```

---

### Connect to User Positions Stream

**WS** `/ws/users/:id/positions/stream`

Real-time stream of all user positions.

**Message Format:**
```json
{
  "type": "positions_update",
  "user_id": "user_id",
  "positions": [ ... ],
  "total_unrealized_pnl": "50000.0",
  "total_margin": "15000.0"
}
```

---

## Error Responses

All error responses follow this format:

```json
{
  "error": "Error type",
  "message": "Human-readable error message"
}
```

### Error Codes

- **400 Bad Request** - Invalid request data
- **404 Not Found** - Resource not found
- **429 Too Many Requests** - Rate limit exceeded
- **500 Internal Server Error** - Server error

---

## Data Models

### Position

```typescript
interface Position {
  id: string;                    // UUID
  owner: string;                 // User ID
  symbol: string;                // Trading pair
  side: "LONG" | "SHORT";        // Position side
  size: string;                  // Position size (decimal)
  entry_price: string;           // Entry price (decimal)
  margin: string;                // Collateral (decimal)
  leverage: number;              // Leverage multiplier
  unrealized_pnl: string;        // Current unrealized PnL
  realized_pnl: string;          // Cumulative realized PnL
  funding_accrued: string;       // Total funding paid/received
  liquidation_price: string;      // Liquidation price
  status: "OPEN" | "CLOSING" | "CLOSED" | "LIQUIDATING";
  created_at: string;            // ISO 8601 timestamp
  updated_at: string;            // ISO 8601 timestamp
}
```

---

## Rate Limiting

Currently, rate limiting is not implemented. In production:
- **Position operations:** 100 requests/minute per IP
- **Position queries:** 500 requests/minute per IP
- **WebSocket connections:** 10 per user

---

## Testing

### Using curl

```bash
# Open a position
curl -X POST http://localhost:8080/positions/open \
  -H "Content-Type: application/json" \
  -d '{
    "symbol": "BTC-USDT-PERP",
    "side": "LONG",
    "size": "10.0",
    "leverage": 100,
    "entry_price": "50000.0"
  }'

# Get position
curl http://localhost:8080/positions/POSITION_ID

# Modify position
curl -X PUT http://localhost:8080/positions/POSITION_ID/modify \
  -H "Content-Type: application/json" \
  -d '{
    "modification_type": "INCREASE",
    "size_delta": "5.0",
    "new_price": "52000.0"
  }'

# Close position
curl -X DELETE "http://localhost:8080/positions/POSITION_ID/close?exit_price=55000.0"
```

---

**Last Updated:** January 2025
```

---

## Integration Examples

### Python Client

```python
import requests
import websocket
import json

class PositionClient:
    def __init__(self, base_url="http://localhost:8080"):
        self.base_url = base_url
    
    def open_position(self, symbol, side, size, leverage, entry_price):
        response = requests.post(
            f"{self.base_url}/positions/open",
            json={
                "symbol": symbol,
                "side": side,
                "size": str(size),
                "leverage": leverage,
                "entry_price": str(entry_price)
            }
        )
        return response.json()
    
    def get_position(self, position_id):
        response = requests.get(f"{self.base_url}/positions/{position_id}")
        return response.json()
    
    def modify_position(self, position_id, modification_type, **kwargs):
        response = requests.put(
            f"{self.base_url}/positions/{position_id}/modify",
            json={
                "modification_type": modification_type,
                **kwargs
            }
        )
        return response.json()
    
    def close_position(self, position_id, exit_price):
        response = requests.delete(
            f"{self.base_url}/positions/{position_id}/close",
            params={"exit_price": str(exit_price)}
        )
        return response.json()
```

---

**Last Updated:** January 2025

