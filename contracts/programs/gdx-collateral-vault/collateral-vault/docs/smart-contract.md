# Collateral Vault Smart Contract Documentation

## Program ID

```
CollVault111111111111111111111111111111111
```

## Account Structures

### CollateralVault

PDA-based account storing vault state for each user.

**PDA Seeds**: `[b"vault", user.key().as_ref()]`

**Fields**:
- `owner: Pubkey` - User's wallet address
- `token_account: Pubkey` - Associated Token Account for USDT
- `total_balance: u64` - Total USDT balance
- `locked_balance: u64` - USDT locked for positions
- `available_balance: u64` - USDT available for withdrawal
- `total_deposited: u64` - Lifetime deposit amount
- `total_withdrawn: u64` - Lifetime withdrawal amount
- `created_at: i64` - Vault creation timestamp
- `bump: u8` - PDA bump seed

**Size**: 113 bytes

### VaultAuthority

PDA-based account storing authorized programs list.

**PDA Seeds**: `[b"vault_authority"]`

**Fields**:
- `authorized_programs: Vec<Pubkey>` - List of programs authorized to lock/unlock/transfer
- `bump: u8` - PDA bump seed

**Size**: 4 + (32 * max_programs) + 1 bytes

## Instructions

### initialize_vault

Creates a new vault account for a user.

**Accounts**:
- `vault` (mut, signer) - PDA vault account to initialize
- `owner` (mut, signer) - User creating the vault
- `vault_token_account` (mut) - Associated Token Account for vault
- `token_program` - SPL Token program
- `system_program` - System program

**Validation**:
- Vault PDA derivation is correct
- Token account is valid ATA

**Effects**:
- Creates vault account
- Initializes all balances to zero
- Sets owner and token account
- Emits `VaultInitialized` event

### deposit

Deposits USDT into the vault.

**Accounts**:
- `vault` (mut) - Vault account
- `owner` (mut, signer) - Vault owner
- `user_token_account` (mut) - User's USDT token account
- `vault_token_account` (mut) - Vault's USDT token account
- `token_program` - SPL Token program

**Parameters**:
- `amount: u64` - Amount to deposit

**Validation**:
- `amount > 0`
- Owner matches vault owner
- Sufficient balance in user token account

**Effects**:
- Transfers USDT from user to vault via CPI
- Updates `total_balance` and `available_balance`
- Increments `total_deposited`
- Emits `DepositEvent`

### withdraw

Withdraws USDT from the vault.

**Accounts**:
- `vault` (mut) - Vault account
- `owner` (mut, signer) - Vault owner
- `user_token_account` (mut) - User's USDT token account
- `vault_token_account` (mut) - Vault's USDT token account
- `token_program` - SPL Token program

**Parameters**:
- `amount: u64` - Amount to withdraw

**Validation**:
- `amount > 0`
- Owner matches vault owner
- `available_balance >= amount`
- User has no open positions (via CPI check)

**Effects**:
- Transfers USDT from vault to user via CPI
- Updates `total_balance` and `available_balance`
- Increments `total_withdrawn`
- Emits `WithdrawEvent`

### lock_collateral

Locks collateral (CPI-callable by authorized programs).

**Accounts**:
- `vault` (mut) - Vault account
- `vault_authority` - Vault authority PDA
- `caller` - Calling program (verified)

**Parameters**:
- `amount: u64` - Amount to lock

**Validation**:
- `amount > 0`
- Caller is in `authorized_programs` list
- `available_balance >= amount`

**Effects**:
- Increments `locked_balance`
- Decrements `available_balance`
- Emits `LockEvent`

### unlock_collateral

Unlocks collateral (CPI-callable by authorized programs).

**Accounts**:
- `vault` (mut) - Vault account
- `vault_authority` - Vault authority PDA
- `caller` - Calling program (verified)

**Parameters**:
- `amount: u64` - Amount to unlock

**Validation**:
- `amount > 0`
- Caller is in `authorized_programs` list
- `locked_balance >= amount`

**Effects**:
- Decrements `locked_balance`
- Increments `available_balance`
- Emits `UnlockEvent`

### transfer_collateral

Transfers collateral between vaults (for settlements/liquidations).

**Accounts**:
- `from_vault` (mut) - Source vault
- `to_vault` (mut) - Destination vault
- `from_vault_token_account` (mut) - Source vault token account
- `to_vault_token_account` (mut) - Destination vault token account
- `vault_authority` - Vault authority PDA
- `caller` - Calling program (verified)
- `token_program` - SPL Token program

**Parameters**:
- `amount: u64` - Amount to transfer

**Validation**:
- `amount > 0`
- Caller is in `authorized_programs` list
- `from_vault.available_balance >= amount`

**Effects**:
- Transfers USDT via CPI to SPL Token program
- Updates both vault balances atomically
- Emits `TransferEvent`

### update_authorized_programs

Updates the authorized programs list (governance).

**Accounts**:
- `vault_authority` (mut) - Vault authority PDA
- `admin` (signer) - Admin/governance signer

**Parameters**:
- `programs: Vec<Pubkey>` - New authorized programs list

**Validation**:
- Admin is authorized (governance check)

**Effects**:
- Updates `authorized_programs` list
- Emits `AuthorizedProgramsUpdated` event

## Error Codes

- `InvalidAmount` (0x0) - Amount must be greater than zero
- `InsufficientBalance` (0x1) - Insufficient balance for operation
- `InsufficientLockedBalance` (0x2) - Insufficient locked balance
- `UnauthorizedProgram` (0x3) - Calling program not authorized
- `Overflow` (0x4) - Arithmetic overflow
- `Underflow` (0x5) - Arithmetic underflow

## Events

### VaultInitialized
- `owner: Pubkey`
- `vault: Pubkey`
- `token_account: Pubkey`
- `timestamp: i64`

### DepositEvent
- `user: Pubkey`
- `vault: Pubkey`
- `amount: u64`
- `new_balance: u64`
- `timestamp: i64`

### WithdrawEvent
- `user: Pubkey`
- `vault: Pubkey`
- `amount: u64`
- `new_balance: u64`
- `timestamp: i64`

### LockEvent
- `vault: Pubkey`
- `amount: u64`
- `new_locked_balance: u64`
- `new_available_balance: u64`
- `timestamp: i64`

### UnlockEvent
- `vault: Pubkey`
- `amount: u64`
- `new_locked_balance: u64`
- `new_available_balance: u64`
- `timestamp: i64`

### TransferEvent
- `from_vault: Pubkey`
- `to_vault: Pubkey`
- `amount: u64`
- `timestamp: i64`

### AuthorizedProgramsUpdated
- `authorized_programs: Vec<Pubkey>`
- `timestamp: i64`

