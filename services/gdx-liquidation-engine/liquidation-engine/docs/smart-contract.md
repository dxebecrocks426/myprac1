# Liquidation Engine Smart Contract Documentation

## Overview

The Liquidation Engine program is a Solana Anchor program that handles on-chain liquidation execution, insurance fund management, and liquidation record tracking.

## Program ID

```
LiqEng111111111111111111111111111111111
```

**Note:** This is a placeholder ID. After deployment, update with the actual program ID.

---

## Account Structures

### LiquidationRecord

Stores details of a liquidation event.

```rust
pub struct LiquidationRecord {
    pub position_owner: Pubkey,      // 32 bytes
    pub liquidator: Pubkey,          // 32 bytes
    pub symbol: String,              // Variable
    pub liquidated_size: u64,        // 8 bytes
    pub liquidation_price: u64,     // 8 bytes
    pub margin_before: u64,          // 8 bytes
    pub margin_after: u64,          // 8 bytes
    pub liquidator_reward: u64,      // 8 bytes
    pub bad_debt: u64,               // 8 bytes
    pub timestamp: i64,              // 8 bytes
    pub bump: u8,                   // 1 byte
}
```

**PDA Derivation:**
```rust
seeds = [b"liquidation", position.key(), timestamp.to_le_bytes()]
```

---

### InsuranceFund

Tracks insurance fund state.

```rust
pub struct InsuranceFund {
    pub authority: Pubkey,           // 32 bytes
    pub balance: u64,                // 8 bytes
    pub total_contributions: u64,    // 8 bytes
    pub total_bad_debt_covered: u64, // 8 bytes
    pub utilization_ratio: u64,      // 8 bytes (basis points)
    pub bump: u8,                    // 1 byte
    pub created_at: i64,             // 8 bytes
}
```

**PDA Derivation:**
```rust
seeds = [b"insurance_fund"]
```

---

### LiquidationState

Tracks cooldown periods and prevents double liquidations.

```rust
pub struct LiquidationState {
    pub position: Pubkey,                    // 32 bytes
    pub last_liquidation_timestamp: i64,     // 8 bytes
    pub bump: u8,                           // 1 byte
}
```

**PDA Derivation:**
```rust
seeds = [b"liquidation_state", position.key()]
```

---

## Instructions

### initialize_insurance_fund

Initialize the insurance fund account.

**Accounts:**
- `insurance_fund` (init) - InsuranceFund PDA
- `authority` (mut, signer) - Fund authority
- `system_program` - Solana system program

---

### deposit_to_insurance_fund

Deposit funds to insurance fund.

**Accounts:**
- `insurance_fund` (mut) - InsuranceFund account
- `authority` (mut, signer) - Fund authority

**Parameters:**
- `amount: u64` - Amount to deposit

---

### liquidate_partial

Execute partial liquidation of a position.

**Accounts:**
- `position` - Position account (from position-management program)
- `liquidation_record` (init) - LiquidationRecord PDA
- `liquidation_state` (init_if_needed) - LiquidationState PDA
- `mark_price_account` - Oracle price account
- `liquidator` (mut, signer) - Liquidator wallet
- `system_program` - Solana system program

**Parameters:**
- `liquidation_amount: u64` - Amount to liquidate

**Security Checks:**
- Verify cooldown period expired (30 seconds)
- Verify position is liquidatable
- Verify oracle price is fresh (< 30 seconds)

---

### liquidate_full

Execute full liquidation of a position.

**Accounts:**
- `position` - Position account
- `liquidation_record` (init) - LiquidationRecord PDA
- `insurance_fund` (mut) - InsuranceFund account
- `mark_price_account` - Oracle price account
- `liquidator` (mut, signer) - Liquidator wallet
- `system_program` - Solana system program

**Process:**
1. Calculate final PnL
2. If margin positive: pay liquidator, return rest to user
3. If margin negative: cover bad debt from insurance fund
4. Create liquidation record

---

## Events

### LiquidationEvent

```rust
pub struct LiquidationEvent {
    pub liquidation_record: Pubkey,
    pub position: Pubkey,
    pub liquidator: Pubkey,
    pub liquidation_type: LiquidationType,
    pub liquidated_size: u64,
    pub liquidation_price: u64,
    pub liquidator_reward: u64,
    pub bad_debt: u64,
    pub timestamp: i64,
}
```

### InsuranceFundDeposit

```rust
pub struct InsuranceFundDeposit {
    pub insurance_fund: Pubkey,
    pub amount: u64,
    pub new_balance: u64,
    pub timestamp: i64,
}
```

---

## Error Codes

```rust
pub enum LiquidationError {
    Unauthorized = 7000,
    NotLiquidatable = 7001,
    StalePrice = 7002,
    CooldownPeriod = 7003,
    InsufficientInsuranceFund = 7004,
    Overflow = 7005,
}
```

---

## Security Considerations

1. **Oracle Price Freshness:** Verify price < 30 seconds old
2. **Cooldown Period:** 30 seconds between liquidation attempts
3. **Concurrent Prevention:** Check LiquidationState before executing
4. **Authority Validation:** Only authorized accounts can manage insurance fund
5. **Bad Debt Protection:** Verify insurance fund has sufficient balance

---

**Last Updated:** January 2025

