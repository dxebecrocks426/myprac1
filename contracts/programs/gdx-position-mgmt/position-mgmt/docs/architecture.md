# Position Management System Architecture

## Overview

The Position Management System is the core component of GoDark DEX, managing leveraged positions with precise margin calculations, PnL tracking, and risk management. It handles the complete lifecycle of trading positions from opening to closing, supporting leverage up to 1000x while ensuring protocol solvency.

## System Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                    User Interface / API Clients                 │
│              (Web UI, Mobile, Trading Bots)                    │
└────────────────────────────┬────────────────────────────────────┘
                             │ REST API / WebSocket
                             │
┌────────────────────────────▼────────────────────────────────────┐
│              Position Management Service                         │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │  Position Manager                                        │  │
│  │  - Open/Modify/Close positions                          │  │
│  │  - Position lifecycle management                        │  │
│  └────────────────────┬─────────────────────────────────────┘  │
│                       │                                          │
│  ┌────────────────────▼─────────────────────────────────────┐  │
│  │  Margin Calculator                                        │  │
│  │  - Initial margin calculation                           │  │
│  │  - Maintenance margin                                    │  │
│  │  - Liquidation price (long/short)                       │  │
│  │  - Leverage tier validation                             │  │
│  └────────────────────┬─────────────────────────────────────┘  │
│                       │                                          │
│  ┌────────────────────▼─────────────────────────────────────┐  │
│  │  PnL Tracker                                              │  │
│  │  - Unrealized PnL calculation                            │  │
│  │  - Realized PnL tracking                                 │  │
│  │  - Funding rate integration                              │  │
│  │  - Entry price averaging                                 │  │
│  └────────────────────┬─────────────────────────────────────┘  │
│                       │                                          │
│  ┌────────────────────▼─────────────────────────────────────┐  │
│  │  Position Monitor                                         │  │
│  │  - Real-time position monitoring (< 100ms)               │  │
│  │  - Mark price updates from oracle                        │  │
│  │  - Liquidation risk assessment                           │  │
│  │  - WebSocket publishing                                  │  │
│  └────────────────────┬─────────────────────────────────────┘  │
│                       │                                          │
│  ┌────────────────────▼─────────────────────────────────────┐  │
│  │  Oracle Client                                            │  │
│  │  - Pyth Network integration                              │  │
│  │  - Switchboard fallback                                  │  │
│  │  - Price caching                                         │  │
│  └────────────────────┬─────────────────────────────────────┘  │
└────────────────────────────┬────────────────────────────────────┘
                             │
┌────────────────────────────▼────────────────────────────────────┐
│              Solana Blockchain                                   │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │  Position Management Program (Anchor)                    │  │
│  │  - open_position instruction                             │  │
│  │  - modify_position instruction                           │  │
│  │  - close_position instruction                            │  │
│  │  - Leverage tier validation                             │  │
│  │  - Margin calculations                                   │  │
│  └──────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

## Component Details

### 1. Position Manager

**Purpose:** Manages the complete lifecycle of trading positions.

**Key Features:**
- Open new positions with leverage validation
- Modify positions (increase/decrease size, add/remove margin)
- Close positions and calculate final PnL
- Query position data from on-chain accounts
- State machine management

**Position Lifecycle:**
```
OPENING → OPEN → MODIFYING → OPEN → CLOSING → CLOSED
                     ↓
                LIQUIDATING
```

### 2. Margin Calculator

**Purpose:** Precise margin calculations using fixed-point arithmetic.

**Key Calculations:**
- **Initial Margin:** `(Position Size × Entry Price) / Leverage`
- **Maintenance Margin:** `Initial Margin × Maintenance Margin Ratio`
- **Margin Ratio:** `(Margin + Unrealized PnL) / Position Value`
- **Liquidation Price (Long):** `Entry Price × (1 - 1/Leverage + Maintenance Margin Ratio)`
- **Liquidation Price (Short):** `Entry Price × (1 + 1/Leverage - Maintenance Margin Ratio)`

**Leverage Tiers:**
- 20x: 5% initial, 2.5% maintenance (unlimited size)
- 50x: 2% initial, 1% maintenance (max $100k)
- 100x: 1% initial, 0.5% maintenance (max $50k)
- 500x: 0.5% initial, 0.25% maintenance (max $20k)
- 1000x: 0.2% initial, 0.1% maintenance (max $5k)

### 3. PnL Tracker

**Purpose:** Accurate PnL tracking with funding rate integration.

**Calculations:**
- **Unrealized PnL (Long):** `Size × (Mark Price - Entry Price)`
- **Unrealized PnL (Short):** `Size × (Entry Price - Mark Price)`
- **Realized PnL:** Same as unrealized, calculated on exit
- **Funding Payment:** `Size × Funding Rate` (longs pay when positive)
- **Average Entry Price:** `Σ(Price × Size) / Σ(Size)`

### 4. Position Monitor

**Purpose:** Real-time monitoring of all open positions.

**Features:**
- Polls oracle every 100ms for mark prices
- Updates unrealized PnL for all positions
- Calculates margin ratios
- Flags positions approaching liquidation
- Publishes updates via WebSocket

**Risk Levels:**
- **Safe:** Margin ratio > 1.0%
- **Warning:** Margin ratio 0.5% - 1.0%
- **Critical:** Margin ratio < 0.5%

### 5. Oracle Client

**Purpose:** Reliable price feeds for mark price calculations.

**Implementation:**
- Primary: Pyth Network
- Fallback: Switchboard
- Price caching for performance
- Batch price fetching

## Data Flow

### Opening a Position

```
1. User → POST /positions/open
2. API → PositionManager.open_position()
3. MarginCalculator → Validate leverage tier
4. MarginCalculator → Calculate initial margin
5. MarginCalculator → Calculate liquidation price
6. Database → Save position
7. Solana → Submit on-chain transaction (optional)
8. Response → { position_id, status }
```

### Real-Time Monitoring

```
1. PositionMonitor → Poll oracle (every 100ms)
2. OracleClient → Get mark prices for all symbols
3. For each position:
   - PnLTracker → Calculate unrealized PnL
   - MarginCalculator → Calculate margin ratio
   - Check liquidation risk
   - Update cache
   - Publish via WebSocket (if subscribed)
```

### Modifying a Position

```
1. User → PUT /positions/:id/modify
2. API → PositionManager.modify_position()
3. Load position from database
4. Apply modification (increase/decrease/add margin/remove margin)
5. PnLTracker → Recalculate entry price (if size change)
6. MarginCalculator → Recalculate liquidation price
7. Database → Update position
8. Response → Updated position
```

## Database Schema

### positions
Stores all positions (current and historical):
- Position details (size, entry_price, margin, leverage)
- PnL tracking (unrealized, realized, funding_accrued)
- Risk metrics (liquidation_price)
- Status (OPEN, CLOSING, CLOSED, LIQUIDATING)

### position_modifications
Audit trail of all position changes:
- Modification type (INCREASE, DECREASE, ADD_MARGIN, REMOVE_MARGIN)
- Size and margin deltas
- Transaction signatures

### pnl_snapshots
Historical PnL data:
- Hourly and daily snapshots
- Unrealized and realized PnL
- Mark price and margin ratio at snapshot time

### user_statistics
Aggregated user trading statistics:
- Total positions opened/closed
- Total realized PnL
- Win rate and profit factor
- Total trading volume

### risk_metrics
User-level risk assessment:
- Total exposure
- Total collateral
- Margin ratio
- Liquidation risk score

## Performance Characteristics

### Throughput
- **Target:** 10,000+ concurrent positions
- **Achieved by:** Efficient database queries, caching, parallel processing
- **Bottleneck:** Database query performance

### Latency
- **PnL Updates:** < 100ms (target achieved with 100ms polling)
- **Position Queries:** < 50ms (database queries with indexes)
- **Operations/Second:** 100+ (handles high-frequency modifications)

### Accuracy
- **Fixed-Point Arithmetic:** No floating point errors
- **Precision:** Decimal calculations with 8 decimal places
- **Consistency:** On-chain and off-chain calculations match

## Security Considerations

### On-Chain Security
1. **Leverage Tier Validation:** Prevents exceeding tier limits
2. **Margin Sufficiency:** Ensures sufficient collateral
3. **Position Size Limits:** Enforced per leverage tier
4. **Integer Overflow Protection:** Checked arithmetic operations

### Off-Chain Security
1. **Input Validation:** All position data validated
2. **Oracle Price Validation:** Confidence intervals checked
3. **Database Transactions:** Atomic updates
4. **State Reconciliation:** Periodic sync with on-chain state

## Integration Points

### Liquidation Engine
- Position status updates during liquidation
- Query interface for liquidation engine
- Event emission for liquidation events

### Settlement Relayer
- Position updates from settlement batches
- Net position changes applied
- Synchronization between settlement and positions

### Funding Rate System
- Receive funding rate updates
- Apply funding payments to positions
- Track funding accrued

## Design Decisions & Trade-offs

### 1. Fixed-Point Arithmetic
**Decision:** Use `rust_decimal` instead of floating point  
**Rationale:** Eliminates rounding errors in financial calculations  
**Trade-off:** Slight performance overhead vs. accuracy guarantee

### 2. Real-Time Monitoring: 100ms Polling
**Decision:** Poll oracle every 100ms  
**Rationale:** Balance between latency and oracle API rate limits  
**Trade-off:** Slight delay vs. API cost and reliability

### 3. Database-First Architecture
**Decision:** Store positions in database, sync to blockchain  
**Rationale:** Fast queries, historical data, analytics  
**Trade-off:** Requires reconciliation vs. on-chain only

### 4. Leverage Tier System
**Decision:** Dynamic leverage limits based on position size  
**Rationale:** Risk management, prevent excessive leverage  
**Trade-off:** Complexity vs. protocol safety

## Scalability Considerations

### Horizontal Scaling
- Multiple position service instances
- Load balancer for API endpoints
- Database read replicas
- Shared position cache (Redis)

### Vertical Scaling
- Current design supports single-instance operation
- Can handle 10,000+ positions on single machine
- Database connection pooling

### Future Improvements
1. **Distributed Caching:** Redis for position cache
2. **Event Sourcing:** Position history as event stream
3. **CQRS:** Separate read/write models
4. **Sharding:** Partition positions by user or symbol

## Monitoring & Observability

### Metrics
- Positions opened/closed per second
- Average PnL per position
- Margin ratio distribution
- Liquidation risk alerts
- Oracle latency

### Logging
- Position lifecycle events
- Margin calculations
- PnL updates
- Liquidation warnings
- Error conditions

### Alerts
- High liquidation risk positions
- Oracle price feed failures
- Database connection issues
- Margin ratio anomalies

---

**Last Updated:** January 2025

