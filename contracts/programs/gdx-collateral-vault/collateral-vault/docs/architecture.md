# Collateral Vault Management System - Architecture

## System Overview

The Collateral Vault Management System is the custody layer of GoDark DEX, providing secure, non-custodial management of user funds. It enables users to deposit USDT collateral, which can then be locked/unlocked for position management and transferred between vaults for settlements and liquidations.

## Architecture Diagram

```
┌─────────────────────────────────────────────────────────────┐
│                    Frontend / Client                        │
└──────────────────────┬──────────────────────────────────────┘
                       │
                       │ REST API / WebSocket
                       │
┌──────────────────────▼──────────────────────────────────────┐
│              Vault Service (Backend)                       │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │Vault Manager │  │Balance      │  │Transaction  │      │
│  │              │  │Tracker      │  │Builder      │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │CPI Manager   │  │Vault Monitor│  │Database      │      │
│  │              │  │             │  │              │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
└──────────────────────┬──────────────────────────────────────┘
                       │
                       │ RPC / CPI
                       │
┌──────────────────────▼──────────────────────────────────────┐
│           Solana Blockchain (Anchor Program)              │
│  ┌────────────────────────────────────────────────────┐   │
│  │         Collateral Vault Program                   │   │
│  │  - initialize_vault                                │   │
│  │  - deposit                                         │   │
│  │  - withdraw                                        │   │
│  │  - lock_collateral (CPI)                          │   │
│  │  - unlock_collateral (CPI)                        │   │
│  │  - transfer_collateral (CPI)                       │   │
│  └────────────────────────────────────────────────────┘   │
│                       │                                    │
│                       │ CPI                                │
│                       ▼                                    │
│  ┌────────────────────────────────────────────────────┐   │
│  │         SPL Token Program                          │   │
│  │  - Token transfers                                 │   │
│  │  - Associated Token Accounts                       │   │
│  └────────────────────────────────────────────────────┘   │
└────────────────────────────────────────────────────────────┘
```

## Vault Structure

Each user has a PDA-based vault account:

```
CollateralVault {
    owner: Pubkey,              // User's wallet address
    token_account: Pubkey,      // Associated Token Account (ATA) for USDT
    total_balance: u64,         // Total USDT in vault
    locked_balance: u64,         // USDT locked for positions
    available_balance: u64,     // USDT available for withdrawal
    total_deposited: u64,       // Lifetime deposits
    total_withdrawn: u64,       // Lifetime withdrawals
    created_at: i64,            // Vault creation timestamp
    bump: u8,                   // PDA bump seed
}
```

## PDA Derivation

Vault accounts are derived using PDAs:

```rust
// Vault PDA
seeds = [b"vault", user.key().as_ref()]
bump = find_program_address(seeds)

// Vault Authority PDA
seeds = [b"vault_authority"]
bump = find_program_address(seeds)
```

## CPI Flow

### Lock Collateral Flow

```
Position Management Program
    │
    │ CPI: lock_collateral(vault, amount)
    │
    ▼
Collateral Vault Program
    │
    │ Verify caller is authorized
    │ Check available_balance >= amount
    │ Update: locked_balance += amount
    │         available_balance -= amount
    │
    ▼
Return success
```

### Transfer Collateral Flow (Settlement/Liquidation)

```
Settlement Relayer / Liquidation Engine
    │
    │ CPI: transfer_collateral(from_vault, to_vault, amount)
    │
    ▼
Collateral Vault Program
    │
    │ Verify caller is authorized
    │ Check from_vault.available_balance >= amount
    │ CPI to SPL Token: transfer(from_vault.token_account, to_vault.token_account)
    │ Update both vault balances atomically
    │
    ▼
Return success
```

## Security Model

1. **Ownership**: Only vault owner can deposit/withdraw
2. **Authorization**: Only authorized programs can lock/unlock/transfer
3. **Balance Validation**: All operations validate sufficient balance
4. **Atomic Updates**: State changes are atomic
5. **PDA Verification**: All PDA derivations are verified
6. **SPL Token Validation**: Token account ownership is validated

## Integration Points

### Position Management Integration
- Lock collateral when opening positions
- Unlock collateral when closing positions
- Balance verification before position operations

### Liquidation Engine Integration
- Transfer liquidated collateral to insurance fund
- Update balances after liquidation

### Settlement Relayer Integration
- Transfer collateral between vaults for trade settlements
- Batch transfers for efficiency

## Performance Considerations

- **Vault Support**: 10,000+ concurrent vaults
- **Deposit/Withdrawal Latency**: < 2 seconds
- **Balance Queries**: < 50ms
- **Operations Throughput**: 100+ ops/second
- **TVL Tracking**: Real-time updates

