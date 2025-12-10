# Position Management Smart Contract Documentation

## Overview

The Position Management program is a Solana Anchor program that handles on-chain position management for perpetual futures trading. It validates leverage tiers, calculates margins, and manages position lifecycle.

## Program ID

```
PosMgmt111111111111111111111111111111111
```

**Note:** This is a placeholder ID. After deployment, update with the actual program ID.

---

## Account Structures

### Position

Stores a user's position in a trading pair.

```rust
pub struct Position {
    pub owner: Pubkey,            // 32 bytes - User wallet
    pub symbol: String,           // Variable - Trading pair
    pub side: Side,               // 1 byte - Long or Short
    pub size: u64,                // 8 bytes - Position size
    pub entry_price: u64,         // 8 bytes - Entry price
    pub margin: u64,              // 8 bytes - Collateral
    pub leverage: u16,            // 2 bytes - Leverage multiplier
    pub unrealized_pnl: i64,      // 8 bytes - Current unrealized PnL
    pub realized_pnl: i64,        // 8 bytes - Cumulative realized PnL
    pub funding_accrued: i64,     // 8 bytes - Funding payments
    pub liquidation_price: u64,   // 8 bytes - Liquidation price
    pub last_update: i64,         // 8 bytes - Last update timestamp
    pub bump: u8,                 // 1 byte - PDA bump seed
}
```

**PDA Derivation:**
```rust
seeds = [b"position", owner.key(), symbol.as_bytes()]
```

**Size:** ~120 bytes (depends on symbol length)

---

### UserAccount

Tracks user's overall account state.

```rust
pub struct UserAccount {
    pub owner: Pubkey,            // 32 bytes
    pub total_collateral: u64,    // 8 bytes
    pub locked_collateral: u64,   // 8 bytes
    pub total_pnl: i64,           // 8 bytes
    pub position_count: u32,      // 4 bytes
    pub bump: u8,                 // 1 byte
}
```

**PDA Derivation:**
```rust
seeds = [b"user", owner.key()]```

**Size:** ~61 bytes

---

## Instructions

### open_position

Open a new leveraged position.

**Accounts:**
- `position` (mut, init) - Position PDA
- `user_account` (mut, init_if_needed) - UserAccount PDA
- `owner` (mut, signer) - User wallet
- `system_program` - Solana system program

**Parameters:**
- `symbol: String` - Trading pair symbol
- `side: Side` - Long or Short
- `size: u64` - Position size
- `leverage: u16` - Leverage multiplier (1-1000)
- `entry_price: u64` - Entry price

**Behavior:**
1. Validate leverage tier
2. Calculate required margin
3. Validate sufficient collateral
4. Calculate liquidation price
5. Create position account
6. Update user account
7. Emit PositionOpened event

**Errors:**
- `LeverageExceeded` - Leverage/size exceeds tier limits
- `InsufficientMargin` - Not enough collateral
- `Overflow` - Arithmetic overflow

---

### modify_position

Modify an existing position.

**Accounts:**
- `position` (mut) - Position account
- `user_account` (mut) - UserAccount
- `owner` (signer) - Position owner

**Parameters:**
- `modification_type: ModificationType` - Type of modification
- `size_delta: Option<i64>` - Change in size
- `margin_delta: Option<i64>` - Change in margin
- `new_price: Option<u64>` - New price (for size changes)

**Modification Types:**
- `IncreaseSize` - Add to position
- `DecreaseSize` - Reduce position (partial close)
- `AddMargin` - Add collateral
- `RemoveMargin` - Remove collateral (if safe)

**Behavior:**
1. Load position
2. Apply modification
3. Recalculate entry price (if size change)
4. Update margin
5. Recalculate liquidation price
6. Emit PositionModified event

---

### close_position

Close a position completely.

**Accounts:**
- `position` (mut, close) - Position account (will be closed)
- `user_account` (mut) - UserAccount
- `owner` (mut, signer) - Position owner

**Parameters:**
- `exit_price: u64` - Exit price

**Behavior:**
1. Calculate final realized PnL
2. Apply funding accrued
3. Return margin and PnL to user
4. Update user account statistics
5. Close position account
6. Emit PositionClosed event

---

## Leverage Tier System

### Tier Definitions

```rust
pub const LEVERAGE_TIERS: [LeverageTier; 5] = [
    // Tier 1: 20x leverage
    LeverageTier {
        max_leverage: 20,
        initial_margin_rate: 500,      // 5.0% (in basis points)
        maintenance_margin_rate: 250,  // 2.5%
        max_position_size: u64::MAX,
    },
    // Tier 2: 50x leverage
    LeverageTier {
        max_leverage: 50,
        initial_margin_rate: 200,      // 2.0%
        maintenance_margin_rate: 100,  // 1.0%
        max_position_size: 100_000,
    },
    // Tier 3: 100x leverage
    LeverageTier {
        max_leverage: 100,
        initial_margin_rate: 100,      // 1.0%
        maintenance_margin_rate: 50,    // 0.5%
        max_position_size: 50_000,
    },
    // Tier 4: 500x leverage
    LeverageTier {
        max_leverage: 500,
        initial_margin_rate: 50,       // 0.5%
        maintenance_margin_rate: 25,   // 0.25%
        max_position_size: 20_000,
    },
    // Tier 5: 1000x leverage
    LeverageTier {
        max_leverage: 1000,
        initial_margin_rate: 20,       // 0.2%
        maintenance_margin_rate: 10,   // 0.1%
        max_position_size: 5_000,
    },
];
```

---

## Events

### PositionOpened

```rust
pub struct PositionOpened {
    pub position: Pubkey,
    pub owner: Pubkey,
    pub symbol: String,
    pub side: Side,
    pub size: u64,
    pub leverage: u16,
    pub entry_price: u64,
    pub margin: u64,
    pub liquidation_price: u64,
    pub timestamp: i64,
}
```

### PositionModified

```rust
pub struct PositionModified {
    pub position: Pubkey,
    pub modification_type: ModificationType,
    pub size: u64,
    pub margin: u64,
    pub timestamp: i64,
}
```

### PositionClosed

```rust
pub struct PositionClosed {
    pub position: Pubkey,
    pub owner: Pubkey,
    pub realized_pnl: i64,
    pub timestamp: i64,
}
```

---

## Error Codes

```rust
pub enum PositionError {
    LeverageExceeded = 6000,
    InsufficientMargin = 6001,
    InvalidLeverage = 6002,
    InvalidModification = 6003,
    Overflow = 6004,
}
```

---

## Security Considerations

1. **Authority Validation:** Only position owner can modify/close
2. **Leverage Tier Validation:** Prevents exceeding tier limits
3. **Margin Sufficiency:** Ensures sufficient collateral
4. **Integer Overflow:** All arithmetic uses checked operations
5. **PDA Ownership:** Positions owned by program, not users directly

---

## Integration Guide

### Open Position

```typescript
const [positionPda] = PublicKey.findProgramAddressSync(
  [
    Buffer.from("position"),
    owner.publicKey.toBuffer(),
    Buffer.from("BTC-USDT-PERP"),
  ],
  program.programId
);

await program.methods
  .openPosition(
    "BTC-USDT-PERP",
    { long: {} },
    new BN(10),
    100,
    new BN(50000)
  )
  .accounts({
    position: positionPda,
    userAccount: userAccountPda,
    owner: owner.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .rpc();
```

---

**Last Updated:** January 2025

