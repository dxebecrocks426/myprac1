# Liquidation Engine Architecture

## System Overview

The Liquidation Engine is a real-time monitoring and execution system that protects protocol solvency by liquidating undercollateralized positions. It operates as a separate service that integrates with the Position Management System.

## Architecture Diagram

```
┌─────────────────────────────────────────────────────────────────┐
│              Position Management System                          │
│              (Provides position data)                            │
└────────────────────────────┬────────────────────────────────────┘
                             │ API / Database
                             │
┌────────────────────────────▼────────────────────────────────────┐
│              Liquidation Engine Service                          │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │  Position Scanner                                         │  │
│  │  - Scans positions every 1 second                         │  │
│  │  - Calculates margin ratios                              │  │
│  │  - Identifies liquidatable positions                     │  │
│  └────────────────────┬─────────────────────────────────────┘  │
│                       │                                          │
│  ┌────────────────────▼─────────────────────────────────────┐  │
│  │  Liquidation Queue                                       │  │
│  │  - Priority queue (lowest margin ratio first)            │  │
│  │  - Deduplication                                         │  │
│  │  - Cooldown management                                   │  │
│  └────────────────────┬─────────────────────────────────────┘  │
│                       │                                          │
│  ┌────────────────────▼─────────────────────────────────────┐  │
│  │  Liquidation Executor                                   │  │
│  │  - Builds transactions                                  │  │
│  │  - Signs with liquidator keypair                       │  │
│  │  - Submits with priority fee                           │  │
│  │  - Monitors confirmation                               │  │
│  └────────────────────┬─────────────────────────────────────┘  │
│                       │                                          │
│  ┌────────────────────▼─────────────────────────────────────┐  │
│  │  Insurance Fund Manager                                 │  │
│  │  - Tracks fund balance                                  │  │
│  │  - Covers bad debt                                      │  │
│  │  - Monitors fund health                                 │  │
│  └────────────────────┬─────────────────────────────────────┘  │
└────────────────────────────┬────────────────────────────────────┘
                             │
┌────────────────────────────▼────────────────────────────────────┐
│              Solana Blockchain                                   │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │  Liquidation Engine Program (Anchor)                    │  │
│  │  - liquidate_partial instruction                         │  │
│  │  - liquidate_full instruction                            │  │
│  │  - Insurance fund management                             │  │
│  └──────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

## Component Details

### 1. Position Scanner

**Purpose:** Continuously monitors all open positions to identify liquidatable ones.

**Key Features:**
- Scans positions every 1 second
- Calculates margin ratio for each position
- Compares against maintenance margin ratio
- Adds liquidatable positions to queue with priority score

**Priority Score Calculation:**
```
Priority Score = 1 / Margin Ratio
```
Lower margin ratio = Higher priority (more urgent)

### 2. Liquidation Queue

**Purpose:** Manages liquidation execution order and prevents duplicate liquidations.

**Key Features:**
- Priority queue ordered by urgency
- Deduplication (one entry per position)
- Cooldown period (30 seconds between attempts)
- Failed liquidation retry logic
- Redis caching for performance

**Queue States:**
- QUEUED - Waiting to be processed
- PROCESSING - Currently being liquidated
- COMPLETED - Successfully liquidated
- FAILED - Liquidation failed (will retry)

### 3. Liquidation Executor

**Purpose:** Executes liquidations on-chain via Solana transactions.

**Key Features:**
- Builds liquidation transactions
- Calculates optimal liquidation size (partial vs full)
- Signs transactions with liquidator keypair
- Submits with high priority fee
- Monitors transaction confirmation
- Handles transaction failures

**Liquidation Decision Logic:**
- If margin_ratio < (maintenance_margin / 2): Full liquidation
- Otherwise: Partial liquidation (50% of size)

### 4. Insurance Fund Manager

**Purpose:** Manages insurance fund to cover bad debt from liquidations.

**Key Features:**
- Tracks insurance fund balance (on-chain and off-chain)
- Covers bad debt when margin goes negative
- Calculates utilization ratio
- Emits alerts when fund health deteriorates
- Handles fund replenishment

**Health Status:**
- HEALTHY: Utilization ratio < 50%
- WARNING: Utilization ratio 50-80%
- CRITICAL: Utilization ratio > 80%
- DEPLETED: Balance < minimum threshold

### 5. Liquidator Rewards

**Purpose:** Calculates and distributes rewards to liquidators.

**Key Features:**
- Calculates reward (2.5% of liquidated value)
- Tracks liquidator statistics
- Distributes rewards on-chain
- Updates liquidator performance metrics

## Data Flow

### Liquidation Detection Flow

```
1. Position Scanner → Scan all positions (every 1s)
2. Calculate Margin Ratio → Compare with maintenance margin
3. If Liquidatable → Add to Queue with Priority Score
4. Queue Processor → Get next liquidation (every 100ms)
5. Liquidation Executor → Build and submit transaction
6. Monitor Confirmation → Wait for on-chain confirmation
7. Handle Bad Debt → Update insurance fund if needed
8. Update Records → Save liquidation to database
```

### Bad Debt Handling Flow

```
1. Full Liquidation → Calculate final margin
2. If Margin < 0 → Bad debt detected
3. Check Insurance Fund → Verify sufficient balance
4. Cover Bad Debt → Deduct from insurance fund
5. Update Statistics → Track bad debt coverage
6. Alert if Critical → Emit alert if fund low
```

## Integration Points

### Position Management System

- **Query Positions:** Via API or database
- **Position Updates:** Subscribe to position changes
- **Status Updates:** Update position status during liquidation

### Oracle System

- **Price Feeds:** Get mark prices for margin calculations
- **Price Freshness:** Verify prices < 30 seconds old
- **Fallback:** Handle oracle failures gracefully

### Settlement Relayer

- **Coordination:** Ensure liquidations don't conflict with settlements
- **Position Updates:** Handle position changes from settlement

## Performance Characteristics

### Throughput
- **Position Scanning:** 10,000+ positions in < 1 second
- **Queue Processing:** Process queue every 100ms
- **Concurrent Liquidations:** 100+ simultaneous

### Latency
- **Detection:** < 100ms from price change
- **Execution:** < 500ms from detection to on-chain
- **Confirmation:** < 2 seconds total

### Reliability
- **Coverage:** 100% of liquidatable positions detected
- **Retry Logic:** Automatic retry for failed liquidations
- **Error Handling:** Graceful degradation during failures

## Design Decisions & Trade-offs

### 1. Separate Service Architecture
**Decision:** Liquidation Engine as separate service  
**Rationale:** Independent scaling, fault isolation  
**Trade-off:** Requires integration vs. monolithic design

### 2. Priority Queue
**Decision:** Process most urgent liquidations first  
**Rationale:** Minimize protocol losses  
**Trade-off:** May delay less urgent liquidations

### 3. Cooldown Period
**Decision:** 30 seconds between liquidation attempts  
**Rationale:** Prevent rapid-fire liquidations, allow recovery  
**Trade-off:** Slight delay vs. protection against abuse

### 4. Partial Liquidation First
**Decision:** Try partial before full liquidation  
**Rationale:** Minimize market impact  
**Trade-off:** Complexity vs. better user experience

---

**Last Updated:** January 2025

