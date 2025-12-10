# SPL Token Integration Guide

## Overview

The Collateral Vault Management System uses SPL Token for all USDT operations. This document explains how token transfers, Associated Token Accounts (ATAs), and CPI invocations work.

## Associated Token Accounts (ATAs)

Each vault has an Associated Token Account (ATA) for USDT. The ATA is derived deterministically:

```rust
use spl_associated_token_account::get_associated_token_address;

let vault_ata = get_associated_token_address(
    &vault_pubkey,      // Owner (vault PDA)
    &usdt_mint,         // USDT mint address
    &token_program_id,  // SPL Token program ID
);
```

## Token Transfer Flow

### Deposit Flow

```
User Wallet
    │
    │ User initiates deposit
    │
    ▼
User Token Account (USDT)
    │
    │ SPL Token CPI: transfer(user_ata → vault_ata, amount)
    │
    ▼
Vault Token Account (USDT)
    │
    │ Vault program updates balances
    │
    ▼
Vault State Updated
```

### Withdraw Flow

```
Vault Program
    │
    │ User initiates withdraw
    │ Verify available_balance >= amount
    │
    ▼
Vault Token Account (USDT)
    │
    │ SPL Token CPI: transfer(vault_ata → user_ata, amount)
    │ Signer: vault PDA
    │
    ▼
User Token Account (USDT)
    │
    │ Vault program updates balances
    │
    ▼
Vault State Updated
```

## CPI to SPL Token Program

### Deposit CPI

```rust
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

token::transfer(
    CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.user_token_account.to_account_info(),
            to: ctx.accounts.vault_token_account.to_account_info(),
            authority: ctx.accounts.owner.to_account_info(),
        },
    ),
    amount,
)?;
```

### Withdraw CPI

```rust
let seeds = &[
    b"vault",
    vault.owner.as_ref(),
    &[vault.bump],
];
let signer = &[&seeds[..]];

token::transfer(
    CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.vault_token_account.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.vault.to_account_info(),
        },
        signer,
    ),
    amount,
)?;
```

## Token Account Creation

Before depositing, the vault's ATA must exist. The backend service handles ATA creation:

```rust
use spl_associated_token_account::instruction::create_associated_token_account;

let create_ata_ix = create_associated_token_account(
    &payer.pubkey(),
    &vault_pubkey,
    &usdt_mint,
    &token_program_id,
);
```

## Error Handling

Common SPL Token errors:

- **TokenAccountNotFound**: ATA doesn't exist (create it first)
- **InsufficientFunds**: Not enough tokens in source account
- **InvalidOwner**: Token account owner mismatch
- **InvalidMint**: Mint mismatch

## Best Practices

1. **Always verify token account ownership** before transfers
2. **Check token account balance** before operations
3. **Handle ATA creation** before first deposit
4. **Use PDA signers** for vault-initiated transfers
5. **Validate mint addresses** match expected USDT mint

## Integration with Other Systems

### Position Management
- Lock collateral: No token transfer, only balance update
- Unlock collateral: No token transfer, only balance update

### Settlement Relayer
- Transfer collateral: Token transfer between vault ATAs
- Batch transfers: Multiple transfers in single transaction

### Liquidation Engine
- Transfer to insurance fund: Token transfer to insurance fund vault
- Bad debt handling: Transfer from insurance fund vault

