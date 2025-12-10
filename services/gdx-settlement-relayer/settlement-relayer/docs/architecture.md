# Settlement Relayer Architecture

## Overview

The Settlement Relayer & Batch Processing System is a critical component of GoDark DEX that bridges off-chain trade execution with on-chain settlement on Solana. It enables high-frequency trading by batching multiple trades into efficient on-chain transactions while maintaining cryptographic proof of execution.

## System Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                    Matching Engine                               │
│              (Off-Chain Dark Pool)                              │
└────────────────────────────┬────────────────────────────────────┘
                             │ Trades (via API/WebSocket)
                             │
┌────────────────────────────▼────────────────────────────────────┐
│              Settlement Relayer Service                          │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │  Batch Accumulator                                        │  │
│  │  - Collects trades in 1-second windows                  │  │
│  │  - Thread-safe queue management                          │  │
│  │  - Max batch size: 50 trades                             │  │
│  └────────────────────┬─────────────────────────────────────┘  │
│                       │                                          │
│  ┌────────────────────▼─────────────────────────────────────┐  │
│  │  Net Position Calculator                                  │  │
│  │  - Groups trades by (user_id, symbol)                     │  │
│  │  - Calculates net position deltas                         │  │
│  │  - Minimizes on-chain transactions                        │  │
│  └────────────────────┬─────────────────────────────────────┘  │
│                       │                                          │
│  ┌────────────────────▼─────────────────────────────────────┐  │
│  │  Merkle Tree Builder                                      │  │
│  │  - Constructs binary Merkle tree                         │  │
│  │  - SHA-256 hashing                                       │  │
│  │  - Generates Merkle root for verification                 │  │
│  └────────────────────┬─────────────────────────────────────┘  │
│                       │                                          │
│  ┌────────────────────▼─────────────────────────────────────┐  │
│  │  Transaction Builder                                      │  │
│  │  - Builds Solana transactions                            │  │
│  │  - Sets compute budget                                   │  │
│  │  - Signs with relayer keypair                            │  │
│  └────────────────────┬─────────────────────────────────────┘  │
│                       │                                          │
│  ┌────────────────────▼─────────────────────────────────────┐  │
│  │  Settlement Monitor                                      │  │
│  │  - Tracks settlement status                              │  │
│  │  - Retry logic with exponential backoff                  │  │
│  │  - Metrics and alerting                                │  │
│  └────────────────────┬─────────────────────────────────────┘  │
└────────────────────────────┬────────────────────────────────────┘
                             │ Solana Transaction
                             │
┌────────────────────────────▼────────────────────────────────────┐
│              Solana Blockchain                                   │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │  Settlement Relayer Program (Anchor)                     │  │
│  │  - process_settlement_batch instruction                   │  │
│  │  - Merkle root verification                               │  │
│  │  - Position account updates                               │  │
│  └──────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

## Component Details

### 1. Batch Accumulator

**Purpose:** Collects trades from the matching engine and accumulates them into batches.

**Key Features:**
- **1-second batch windows** - Strictly enforced using tokio timers
- **Thread-safe collection** - Uses `Arc<Mutex<Vec<Trade>>>` for concurrent access
- **Max batch size trigger** - Settles immediately when 50 trades accumulated
- **Persistent storage** - All trades saved to database before batching

**Implementation:**
```rust
pub struct BatchAccumulator {
    pending_trades: Arc<Mutex<Vec<Trade>>>,
    db: Arc<Database>,
    batch_window_ms: u64,      // 1000ms
    max_batch_size: usize,     // 50 trades
}
```

**Data Flow:**
1. Trade received via API → Saved to database
2. Trade added to pending queue
3. Timer ticks every 1 second OR batch reaches max size
4. Batch extracted and passed to next component

### 2. Net Position Calculator

**Purpose:** Minimizes on-chain transactions by calculating net position changes.

**Algorithm:**
- Groups trades by `(user_id, symbol)` tuple
- Sums position deltas: `+10, -3, +5` → `+12`
- Returns `HashMap<(String, String), i64>` mapping user/symbol to net change

**Example:**
```
User: Alice, Symbol: BTC-USDT-PERP
Trades: +10 LONG, -3 SHORT, +5 LONG
Net Position: +12 (long)
```

**Benefits:**
- Reduces on-chain account updates
- Lower transaction fees
- Faster settlement

### 3. Merkle Tree Builder

**Purpose:** Provides cryptographic proof of batch integrity.

**Implementation:**
- **Hash Function:** SHA-256
- **Tree Structure:** Binary Merkle tree
- **Leaf Nodes:** Hashed trade data
- **Root:** Single 32-byte hash representing entire batch

**Trade Hashing:**
```rust
hash(user_id || symbol || side || quantity || price || timestamp)
```

**Merkle Root:**
- Included in on-chain transaction
- Verified by smart contract
- Prevents batch tampering

### 4. Transaction Builder

**Purpose:** Constructs and submits Solana transactions.

**Process:**
1. Build instruction: `process_settlement_batch`
2. Add accounts: vault, batch, relayer authority
3. Set compute budget: 200,000 compute units
4. Sign with relayer keypair
5. Submit to Solana RPC
6. Wait for confirmation (30s timeout)

**Retry Logic:**
- Exponential backoff: 1s, 2s, 4s, ...
- Max retries: 3 attempts
- Failed transactions logged for manual review

### 5. Settlement Monitor

**Purpose:** Tracks settlement status and handles failures.

**Features:**
- Settlement status tracking (PENDING → CONFIRMED/FAILED)
- Automatic retry for failed settlements
- Metrics collection (success rate, latency)
- Alerting on failures

**Database Tracking:**
- `settlement_batches` - Batch metadata
- `settlement_history` - Transaction records
- `failed_settlements` - Retry queue

## Data Flow

### Trade Submission Flow

```
1. Matching Engine → POST /trades
2. API Handler → Validate trade
3. Database → Save pending_trade
4. Batch Accumulator → Add to queue
5. Response → { trade_id, status: "queued" }
```

### Settlement Flow

```
1. Timer ticks (1 second) OR batch full (50 trades)
2. Batch Accumulator → Extract trades
3. Net Position Calculator → Calculate deltas
4. Merkle Tree Builder → Generate root
5. Transaction Builder → Build transaction
6. Solana RPC → Submit transaction
7. Settlement Monitor → Track confirmation
8. Database → Update status
```

## Database Schema

### pending_trades
Stores trades awaiting settlement:
- `id` - Unique trade identifier
- `user_id` - User wallet address
- `symbol` - Trading pair (e.g., "BTC-USDT-PERP")
- `side` - "LONG" or "SHORT"
- `quantity` - Position size
- `price` - Execution price
- `status` - "PENDING" | "SETTLED" | "FAILED"

### settlement_batches
Tracks settlement batches:
- `batch_id` - Unique batch identifier
- `merkle_root` - Merkle tree root hash
- `trade_count` - Number of trades in batch
- `status` - "PENDING" | "CONFIRMED" | "FAILED"
- `tx_signature` - Solana transaction signature

### settlement_history
Historical settlement records:
- Links batches to on-chain transactions
- Tracks confirmation times
- Used for analytics

### failed_settlements
Retry queue for failed settlements:
- Stores error messages
- Tracks retry attempts
- Enables manual intervention

## Performance Characteristics

### Throughput
- **Target:** 100+ trades/second
- **Achieved by:** Efficient batching and parallel processing
- **Bottleneck:** Solana transaction confirmation (~400ms)

### Latency
- **Target:** < 2 seconds (batch close to on-chain confirmation)
- **Components:**
  - Batch accumulation: 0-1000ms (waiting for window)
  - Net position calc: < 10ms
  - Merkle tree build: < 50ms
  - Transaction build: < 100ms
  - Solana confirmation: ~400ms
  - **Total:** ~1.5-2 seconds

### Reliability
- **No trade loss:** All trades persisted before batching
- **Retry mechanism:** Automatic retry with exponential backoff
- **Failure handling:** Failed batches logged and retried

## Security Considerations

### On-Chain Security
1. **Authority Validation:** Only authorized relayer can submit
2. **Merkle Root Verification:** Prevents batch tampering
3. **Replay Prevention:** Nonce/timestamp validation
4. **Account Ownership:** PDA-based accounts ensure ownership

### Off-Chain Security
1. **Key Management:** Relayer keypair stored securely
2. **Database Security:** Encrypted connections, access control
3. **API Security:** Rate limiting, authentication
4. **Input Validation:** All trade data validated before processing

## Design Decisions & Trade-offs

### 1. Batch Window: 1 Second
**Decision:** Fixed 1-second windows  
**Rationale:** Balance between latency and efficiency  
**Trade-off:** Slight latency increase vs. better transaction efficiency

### 2. Max Batch Size: 50 Trades
**Decision:** Settle immediately when 50 trades accumulated  
**Rationale:** Prevent memory buildup during high activity  
**Trade-off:** More frequent settlements vs. larger batches

### 3. Net Position Calculation
**Decision:** Calculate net positions off-chain  
**Rationale:** Minimize on-chain account updates  
**Trade-off:** Slight complexity increase vs. cost savings

### 4. Merkle Tree Verification
**Decision:** Use Merkle trees for batch integrity  
**Rationale:** Cryptographic proof without storing all trades on-chain  
**Trade-off:** Computation overhead vs. security guarantee

### 5. Retry Strategy
**Decision:** Exponential backoff with max 3 retries  
**Rationale:** Handle transient network issues  
**Trade-off:** Delayed settlement vs. automatic recovery

## Scalability Considerations

### Horizontal Scaling
- Multiple relayer instances can run in parallel
- Each instance handles different symbols or time windows
- Requires coordination mechanism (not implemented)

### Vertical Scaling
- Current design supports single-instance operation
- Can handle 100+ trades/second on single machine
- Database connection pooling handles concurrent access

### Future Improvements
1. **Parallel Symbol Processing:** Process multiple symbols simultaneously
2. **Sharded Batching:** Different batch windows per symbol
3. **Distributed Relayers:** Leader election for high availability
4. **Optimistic Settlement:** Submit before confirmation, rollback on failure

## Monitoring & Observability

### Metrics
- Trades per second
- Batch size distribution
- Settlement latency (p50, p95, p99)
- Success/failure rates
- Retry counts

### Logging
- Trade receipt
- Batch creation
- Transaction submission
- Confirmation events
- Error conditions

### Alerts
- Settlement failures
- High latency (> 3 seconds)
- Batch size anomalies
- Database connection issues

## Error Handling

### Trade-Level Errors
- Invalid trade data → Reject immediately
- Database write failure → Retry with backoff
- Queue full → Return error to client

### Batch-Level Errors
- Merkle tree construction failure → Log and skip batch
- Transaction build failure → Retry batch
- RPC submission failure → Retry with backoff

### System-Level Errors
- Database connection loss → Retry connection
- RPC endpoint down → Switch to backup endpoint
- Out of memory → Alert and restart

## Testing Strategy

### Unit Tests
- Net position calculation
- Merkle tree construction
- Transaction building
- Database operations

### Integration Tests
- Full settlement flow (trade → on-chain)
- Retry logic
- Failure scenarios
- Concurrent trade handling

### Load Tests
- 100+ trades/second throughput
- Latency measurements
- Memory usage
- Database performance

## Deployment Considerations

### Environment Variables
- `SOLANA_RPC_URL` - Solana RPC endpoint
- `RELAYER_KEYPAIR` - Base58-encoded keypair
- `DATABASE_URL` - PostgreSQL connection string
- `BATCH_WINDOW_MS` - Batch window duration
- `MAX_BATCH_SIZE` - Max trades per batch

### Infrastructure Requirements
- **CPU:** 2+ cores for concurrent processing
- **Memory:** 2GB+ for trade queue and Merkle trees
- **Network:** Low latency to Solana RPC
- **Database:** PostgreSQL with connection pooling

### High Availability
- Run multiple instances behind load balancer
- Database replication for redundancy
- RPC endpoint failover
- Health check endpoints

---

**Last Updated:** January 2025

