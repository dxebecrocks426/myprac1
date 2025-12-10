# Collateral Vault API Specification

## Base URL

```
http://localhost:3000
```

## Endpoints

### POST /vault/initialize

Initialize a new vault for a user.

**Request**:
```json
{
  "user_pubkey": "string"
}
```

**Response**:
```json
{
  "vault_pubkey": "string",
  "token_account": "string",
  "transaction_signature": "string"
}
```

**Status Codes**:
- `200 OK` - Vault initialized successfully
- `400 Bad Request` - Invalid pubkey format
- `500 Internal Server Error` - Server error

### POST /vault/deposit

Deposit collateral into vault.

**Request**:
```json
{
  "user_pubkey": "string",
  "amount": 1000000
}
```

**Response**:
```json
{
  "transaction_signature": "string",
  "new_balance": 1000000
}
```

**Status Codes**:
- `200 OK` - Deposit successful
- `400 Bad Request` - Invalid request
- `404 Not Found` - Vault not found
- `500 Internal Server Error` - Server error

### POST /vault/withdraw

Withdraw collateral from vault.

**Request**:
```json
{
  "user_pubkey": "string",
  "amount": 500000
}
```

**Response**:
```json
{
  "transaction_signature": "string",
  "new_balance": 500000
}
```

**Status Codes**:
- `200 OK` - Withdrawal successful
- `400 Bad Request` - Invalid request or insufficient balance
- `404 Not Found` - Vault not found
- `500 Internal Server Error` - Server error

### GET /vault/balance/:user_pubkey

Get vault balance for a user.

**Response**:
```json
{
  "total_balance": 1000000,
  "locked_balance": 200000,
  "available_balance": 800000
}
```

**Status Codes**:
- `200 OK` - Success
- `404 Not Found` - Vault not found
- `500 Internal Server Error` - Server error

### GET /vault/transactions/:user_pubkey

Get transaction history for a vault.

**Query Parameters**:
- `limit` (optional) - Maximum number of transactions (default: 100)
- `offset` (optional) - Offset for pagination (default: 0)
- `type` (optional) - Filter by transaction type (deposit, withdrawal, lock, unlock, transfer)

**Response**:
```json
[
  {
    "id": "uuid",
    "transaction_type": "deposit",
    "amount": 1000000,
    "status": "confirmed",
    "timestamp": "2024-01-01T00:00:00Z",
    "signature": "string"
  }
]
```

**Status Codes**:
- `200 OK` - Success
- `404 Not Found` - Vault not found
- `500 Internal Server Error` - Server error

### GET /vault/tvl

Get total value locked across all vaults.

**Response**:
```json
{
  "tvl": 1000000000,
  "vault_count": 1000,
  "timestamp": 1704067200
}
```

**Status Codes**:
- `200 OK` - Success
- `500 Internal Server Error` - Server error

### POST /vault/reconcile/:user_pubkey

Trigger manual reconciliation for a vault.

**Response**:
```json
{
  "on_chain_balance": 1000000,
  "off_chain_balance": 1000000,
  "discrepancy": 0
}
```

**Status Codes**:
- `200 OK` - Reconciliation complete
- `404 Not Found` - Vault not found
- `500 Internal Server Error` - Server error

## WebSocket Streams

### ws://host/vault/:user_pubkey/stream

Real-time updates for vault events.

**Message Types**:

1. **Balance Update**
```json
{
  "type": "balance_update",
  "data": {
    "vault_pubkey": "string",
    "total_balance": 1000000,
    "locked_balance": 200000,
    "available_balance": 800000,
    "timestamp": 1704067200
  }
}
```

2. **Transaction Notification**
```json
{
  "type": "transaction",
  "data": {
    "vault_pubkey": "string",
    "transaction_type": "deposit",
    "amount": 1000000,
    "signature": "string",
    "timestamp": 1704067200
  }
}
```

3. **Lock Event**
```json
{
  "type": "lock",
  "data": {
    "vault_pubkey": "string",
    "amount": 200000
  }
}
```

4. **Unlock Event**
```json
{
  "type": "unlock",
  "data": {
    "vault_pubkey": "string",
    "amount": 100000
  }
}
```

## Error Responses

All errors follow this format:

```json
{
  "error": "Error message",
  "code": "ERROR_CODE"
}
```

## Rate Limiting

- REST API: 100 requests per minute per IP
- WebSocket: No limit (connection-based)

