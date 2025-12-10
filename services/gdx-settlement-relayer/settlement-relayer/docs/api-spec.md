# Settlement Relayer API Specification

## Base URL

```
http://localhost:8080
```

## Authentication

Currently, the API does not require authentication. In production, implement API key authentication or OAuth2.

## Endpoints

### Health Check

**GET** `/health`

Check if the service is running.

**Response:**
- **200 OK** - Service is healthy

**Example:**
```bash
curl http://localhost:8080/health
```

---

### Submit Trade

**POST** `/trades`

Submit a trade from the matching engine for settlement.

**Request Body:**
```json
{
  "user_id": "string",
  "symbol": "string",
  "side": "LONG" | "SHORT",
  "quantity": 0.0,
  "price": 0.0,
  "timestamp": 0
}
```

**Field Descriptions:**
- `user_id` (string, required) - User's wallet address or identifier
- `symbol` (string, required) - Trading pair symbol (e.g., "BTC-USDT-PERP")
- `side` (string, required) - Trade side: "LONG" or "SHORT"
- `quantity` (number, required) - Position size (positive number)
- `price` (number, required) - Execution price
- `timestamp` (integer, required) - Unix timestamp in milliseconds

**Response:**

**200 OK**
```json
{
  "trade_id": "uuid",
  "status": "queued"
}
```

**400 Bad Request**
```json
{
  "error": "Invalid trade data",
  "details": "field validation errors"
}
```

**500 Internal Server Error**
```json
{
  "error": "Internal server error",
  "message": "error details"
}
```

**Example:**
```bash
curl -X POST http://localhost:8080/trades \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": "7xKXtg2CZ3qZ4WNVwpbKxJbJ6vT1nYZE8",
    "symbol": "BTC-USDT-PERP",
    "side": "LONG",
    "quantity": 10.5,
    "price": 50000.0,
    "timestamp": 1704067200000
  }'
```

---

### Get Settlement Status

**GET** `/settlement/status/:batch_id`

Get the status of a settlement batch.

**Path Parameters:**
- `batch_id` (string, required) - Batch identifier (UUID or Merkle root hex)

**Response:**

**200 OK**
```json
{
  "batch_id": "uuid",
  "status": "PENDING" | "CONFIRMED" | "FAILED",
  "tx_signature": "signature" | null,
  "trade_count": 42,
  "created_at": "2025-01-01T00:00:00Z",
  "confirmed_at": "2025-01-01T00:00:05Z" | null
}
```

**404 Not Found**
```json
{
  "error": "Batch not found"
}
```

**Example:**
```bash
curl http://localhost:8080/settlement/status/550e8400-e29b-41d4-a716-446655440000
```

---

### Get Settlement History

**GET** `/settlement/history`

Get recent settlement batches.

**Query Parameters:**
- `limit` (integer, optional) - Number of results (default: 50, max: 100)
- `offset` (integer, optional) - Pagination offset (default: 0)
- `status` (string, optional) - Filter by status: "PENDING" | "CONFIRMED" | "FAILED"

**Response:**

**200 OK**
```json
{
  "batches": [
    {
      "batch_id": "uuid",
      "status": "CONFIRMED",
      "tx_signature": "signature",
      "trade_count": 42,
      "created_at": "2025-01-01T00:00:00Z",
      "confirmed_at": "2025-01-01T00:00:05Z"
    }
  ],
  "total": 100,
  "limit": 50,
  "offset": 0
}
```

**Example:**
```bash
curl "http://localhost:8080/settlement/history?limit=10&status=CONFIRMED"
```

---

### Get Settlement Statistics

**GET** `/settlement/stats`

Get settlement statistics and metrics.

**Response:**

**200 OK**
```json
{
  "total_settled": 10000,
  "success_rate": 0.995,
  "avg_latency_ms": 1500,
  "p50_latency_ms": 1400,
  "p95_latency_ms": 2000,
  "p99_latency_ms": 2500,
  "trades_per_second": 85.5,
  "pending_batches": 2,
  "failed_batches": 5
}
```

**Example:**
```bash
curl http://localhost:8080/settlement/stats
```

---

### Settlement Callback (Webhook)

**POST** `/settlement/callback`

Receive settlement confirmation callbacks (for matching engine integration).

**Request Body:**
```json
{
  "batch_id": "uuid",
  "status": "CONFIRMED" | "FAILED",
  "tx_signature": "signature" | null,
  "confirmed_at": "2025-01-01T00:00:05Z" | null,
  "error": "error message" | null
}
```

**Response:**

**200 OK**
```json
{
  "status": "received"
}
```

**Note:** This endpoint is for future integration with the matching engine. Currently, the matching engine should poll `/settlement/status/:batch_id` for updates.

---

## WebSocket API (Future)

### Connect to Trade Stream

**WS** `/ws/trades`

Real-time stream of trades being processed.

**Message Format:**
```json
{
  "type": "trade_received" | "batch_settled",
  "data": {
    "trade_id": "uuid",
    "batch_id": "uuid",
    "status": "queued" | "settled"
  }
}
```

---

## Error Responses

All error responses follow this format:

```json
{
  "error": "Error type",
  "message": "Human-readable error message",
  "details": {} // Optional additional details
}
```

### Error Codes

- **400 Bad Request** - Invalid request data
- **404 Not Found** - Resource not found
- **429 Too Many Requests** - Rate limit exceeded
- **500 Internal Server Error** - Server error
- **503 Service Unavailable** - Service temporarily unavailable

---

## Rate Limiting

Currently, rate limiting is not implemented. In production:
- **Trade submission:** 1000 requests/minute per IP
- **Status queries:** 100 requests/minute per IP
- **Statistics:** 10 requests/minute per IP

---

## Data Models

### Trade

```typescript
interface Trade {
  id: string;              // UUID
  user_id: string;         // Wallet address
  symbol: string;          // Trading pair
  side: "LONG" | "SHORT"; // Trade side
  quantity: number;        // Position size
  price: number;           // Execution price
  timestamp: number;       // Unix timestamp (ms)
  status: "PENDING" | "SETTLED" | "FAILED";
  created_at: string;      // ISO 8601 timestamp
}
```

### Settlement Batch

```typescript
interface SettlementBatch {
  id: string;             // UUID
  batch_id: string;       // Unique batch identifier
  merkle_root: string;    // Hex-encoded Merkle root
  trade_count: number;    // Number of trades
  status: "PENDING" | "CONFIRMED" | "FAILED";
  tx_signature: string | null; // Solana transaction signature
  created_at: string;     // ISO 8601 timestamp
  confirmed_at: string | null; // ISO 8601 timestamp
}
```

### Settlement Statistics

```typescript
interface SettlementStats {
  total_settled: number;      // Total batches settled
  success_rate: number;       // Success rate (0.0-1.0)
  avg_latency_ms: number;     // Average latency in ms
  p50_latency_ms: number;     // 50th percentile latency
  p95_latency_ms: number;     // 95th percentile latency
  p99_latency_ms: number;     // 99th percentile latency
  trades_per_second: number; // Current throughput
  pending_batches: number;    // Batches awaiting confirmation
  failed_batches: number;     // Failed batches
}
```

---

## Integration Examples

### Python Client

```python
import requests
import time

class SettlementRelayerClient:
    def __init__(self, base_url="http://localhost:8080"):
        self.base_url = base_url
    
    def submit_trade(self, user_id, symbol, side, quantity, price):
        response = requests.post(
            f"{self.base_url}/trades",
            json={
                "user_id": user_id,
                "symbol": symbol,
                "side": side,
                "quantity": quantity,
                "price": price,
                "timestamp": int(time.time() * 1000)
            }
        )
        response.raise_for_status()
        return response.json()
    
    def get_settlement_status(self, batch_id):
        response = requests.get(
            f"{self.base_url}/settlement/status/{batch_id}"
        )
        response.raise_for_status()
        return response.json()
    
    def wait_for_settlement(self, batch_id, timeout=30):
        start_time = time.time()
        while time.time() - start_time < timeout:
            status = self.get_settlement_status(batch_id)
            if status["status"] in ["CONFIRMED", "FAILED"]:
                return status
            time.sleep(1)
        raise TimeoutError("Settlement timeout")
```

### JavaScript/TypeScript Client

```typescript
class SettlementRelayerClient {
  constructor(private baseUrl: string = "http://localhost:8080") {}

  async submitTrade(
    userId: string,
    symbol: string,
    side: "LONG" | "SHORT",
    quantity: number,
    price: number
  ): Promise<{ trade_id: string; status: string }> {
    const response = await fetch(`${this.baseUrl}/trades`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        user_id: userId,
        symbol,
        side,
        quantity,
        price,
        timestamp: Date.now(),
      }),
    });
    return response.json();
  }

  async getSettlementStatus(
    batchId: string
  ): Promise<SettlementBatch> {
    const response = await fetch(
      `${this.baseUrl}/settlement/status/${batchId}`
    );
    return response.json();
  }
}
```

---

## Testing

### Using curl

```bash
# Submit a trade
curl -X POST http://localhost:8080/trades \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": "7xKXtg2CZ3qZ4WNVwpbKxJbJ6vT1nYZE8",
    "symbol": "BTC-USDT-PERP",
    "side": "LONG",
    "quantity": 10.5,
    "price": 50000.0,
    "timestamp": 1704067200000
  }'

# Check health
curl http://localhost:8080/health

# Get statistics
curl http://localhost:8080/settlement/stats
```

### Using httpie

```bash
# Submit a trade
http POST localhost:8080/trades \
  user_id="7xKXtg2CZ3qZ4WNVwpbKxJbJ6vT1nYZE8" \
  symbol="BTC-USDT-PERP" \
  side="LONG" \
  quantity:=10.5 \
  price:=50000.0 \
  timestamp:=1704067200000

# Get status
http GET localhost:8080/settlement/status/550e8400-e29b-41d4-a716-446655440000
```

---

**Last Updated:** January 2025

