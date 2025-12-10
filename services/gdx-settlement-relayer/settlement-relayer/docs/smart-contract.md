# Settlement Relayer Smart Contract Documentation

## Overview

The Settlement Relayer program is a Solana Anchor program that handles on-chain settlement of batched trades. It verifies Merkle roots, updates position accounts, and ensures cryptographic integrity of settlement batches.

## Program ID

```
Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS
```

**Note:** This is a placeholder ID. After deployment, update with the actual program ID.

---

## Account Structures

### SettlementVault

Stores configuration and state for a trading pair's settlement vault.

```rust
pub struct SettlementVault {
    pub authority: Pubkey,        // 32 bytes - Vault authority
    pub symbol: String,           // Variable - Trading pair symbol
    pub total_settled: u64,       // 8 bytes - Total trades settled
    pub last_settlement: i64,     // 8 bytes - Last settlement timestamp
    pub bump: u8,                 // 1 byte - PDA bump seed
}
```

**PDA Derivation:**
```rust
seeds = [b"vault", symbol.as_bytes(), authority.key().as_ref()]
```

**Size:** ~100 bytes (depends on symbol length)

**Purpose:**
- Tracks settlement statistics per trading pair
- Stores last settlement timestamp for replay prevention
- Acts as authority for position updates

---

### SettlementBatch

Represents a single settlement batch.

```rust
pub struct SettlementBatch {
    pub batch_id: [u8; 32],       // 32 bytes - Unique batch identifier
    pub vault: Pubkey,            // 32 bytes - Reference to SettlementVault
    pub relayer: Pubkey,           // 32 bytes - Relayer that submitted
    pub trade_count: u16,          // 2 bytes - Number of trades in batch
    pub merkle_root: [u8; 32],    // 32 bytes - Merkle tree root hash
    pub timestamp: i64,            // 8 bytes - Batch creation timestamp
    pub status: BatchStatus,       // 1 byte - Batch status enum
    pub bump: u8,                  // 1 byte - PDA bump seed
}
```

**PDA Derivation:**
```rust
seeds = [b"batch", vault.key().as_ref(), &vault.last_settlement.to_le_bytes()]
```

**Size:** ~140 bytes

**Purpose:**
- Stores batch metadata
- Links to vault and relayer
- Contains Merkle root for verification
- Tracks settlement status

---

### PositionAccount

Represents a user's position in a trading pair.

```rust
pub struct PositionAccount {
    pub owner: Pubkey,            // 32 bytes - User wallet address
    pub symbol: String,           // Variable - Trading pair symbol
    pub size: i64,                 // 8 bytes - Position size (signed)
    pub entry_price: u64,          // 8 bytes - Average entry price
    pub margin: u64,               // 8 bytes - Collateral amount
    pub last_update: i64,          // 8 bytes - Last update timestamp
    pub bump: u8,                  // 1 byte - PDA bump seed
}
```

**PDA Derivation:**
```rust
seeds = [b"position", owner.as_ref(), symbol.as_bytes()]
```

**Size:** ~100 bytes (depends on symbol length)

**Purpose:**
- Tracks user positions per trading pair
- Stores entry price and margin
- Updated during settlement

**Size Field:**
- Positive value = Long position
- Negative value = Short position
- Zero = No position

---

### RelayerAuthority

Stores authorization for relayer accounts.

```rust
pub struct RelayerAuthority {
    pub relayer: Pubkey,           // 32 bytes - Relayer public key
    pub is_authorized: bool,        // 1 byte - Authorization status
    pub bump: u8,                  // 1 byte - PDA bump seed
}
```

**PDA Derivation:**
```rust
seeds = [b"relayer", relayer.key().as_ref()]
```

**Size:** ~35 bytes

**Purpose:**
- Controls which relayers can submit settlements
- Prevents unauthorized settlement submissions
- Enables relayer management

---

## Instructions

### initialize_vault

Initialize a settlement vault for a trading pair.

**Accounts:**
- `vault` (mut, init) - SettlementVault PDA
- `authority` (mut, signer) - Vault authority
- `system_program` - Solana system program

**Parameters:**
- `symbol: String` - Trading pair symbol (e.g., "BTC-USDT-PERP")

**Behavior:**
1. Creates PDA account for vault
2. Sets authority and symbol
3. Initializes counters to zero
4. Sets initial timestamp

**Errors:**
- `InvalidAccountData` - If vault already exists
- `InsufficientFunds` - If not enough SOL for rent

**Example:**
```typescript
await program.methods
  .initializeVault("BTC-USDT-PERP")
  .accounts({
    vault: vaultPda,
    authority: authority.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .rpc();
```

---

### process_settlement_batch

Process a settlement batch with Merkle root verification.

**Accounts:**
- `vault` (mut) - SettlementVault account
- `batch` (mut, init) - SettlementBatch PDA
- `relayer_authority` - RelayerAuthority account
- `relayer` (mut, signer) - Relayer keypair
- `system_program` - Solana system program

**Parameters:**
- `merkle_root: [u8; 32]` - Merkle tree root hash
- `trade_count: u16` - Number of trades in batch
- `nonce: u64` - Nonce for replay prevention

**Behavior:**
1. Verifies relayer is authorized
2. Validates nonce > last_settlement (replay prevention)
3. Creates batch account
4. Updates vault statistics
5. Emits settlement event

**Security Checks:**
- ✅ Relayer authority validation
- ✅ Nonce validation (replay prevention)
- ✅ PDA derivation verification
- ✅ Account ownership checks

**Errors:**
- `UnauthorizedRelayer` - Relayer not authorized
- `InvalidNonce` - Nonce too low (replay attack)
- `InsufficientFunds` - Not enough SOL for rent

**Example:**
```typescript
const merkleRoot = Buffer.from(merkleTree.getRoot());
const nonce = Date.now();

await program.methods
  .processSettlementBatch(merkleRoot, tradeCount, nonce)
  .accounts({
    vault: vaultPda,
    batch: batchPda,
    relayerAuthority: relayerAuthorityPda,
    relayer: relayer.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .signers([relayer])
  .rpc();
```

---

### update_position

Update a user's position (called internally during settlement).

**Accounts:**
- `position` (mut) - PositionAccount PDA
- `vault` - SettlementVault account (for verification)

**Parameters:**
- `size_delta: i64` - Change in position size
- `entry_price: u64` - Entry price for new/modified position
- `margin: u64` - Collateral amount

**Behavior:**
1. Updates position size (adds delta)
2. Calculates weighted average entry price
3. Updates margin
4. Updates timestamp

**Entry Price Calculation:**
- New position: Use provided entry_price
- Modifying position: Weighted average of old and new
- Flipping position: Use new entry_price

**Errors:**
- `Overflow` - Arithmetic overflow
- `InvalidAccountData` - Position account invalid

**Note:** This instruction is typically called via CPI (Cross-Program Invocation) from the settlement batch processing.

---

## Events

### SettlementBatchProcessed

Emitted when a settlement batch is processed.

```rust
pub struct SettlementBatchProcessed {
    pub batch_id: [u8; 32],
    pub vault: Pubkey,
    pub trade_count: u16,
    pub timestamp: i64,
}
```

**Usage:**
- Off-chain indexing
- Event monitoring
- Analytics and reporting

---

## Error Codes

### SettlementError

```rust
#[error_code]
pub enum SettlementError {
    #[msg("Unauthorized relayer")]
    UnauthorizedRelayer = 6000,
    
    #[msg("Invalid nonce - possible replay attack")]
    InvalidNonce = 6001,
    
    #[msg("Arithmetic overflow")]
    Overflow = 6002,
}
```

---

## Security Considerations

### 1. Authority Validation

Only authorized relayers can submit settlements:
- RelayerAuthority account stores authorization status
- Checked in `process_settlement_batch`
- Prevents unauthorized submissions

### 2. Replay Prevention

Nonce-based replay prevention:
- Each batch includes a nonce
- Nonce must be > last_settlement timestamp
- Prevents replaying old batches

### 3. Merkle Root Verification

Merkle roots provide cryptographic proof:
- Root hash represents entire batch
- Tampering with batch changes root
- On-chain verification ensures integrity

### 4. PDA-Based Accounts

All accounts use PDAs:
- Ensures account ownership
- Prevents account hijacking
- Deterministic account addresses

### 5. Account Ownership

All account ownership verified:
- Signer checks for mutable accounts
- PDA derivation verified
- Prevents unauthorized modifications

---

## Integration Guide

### 1. Initialize Vault

Before processing settlements, initialize vault:

```typescript
const [vaultPda] = PublicKey.findProgramAddressSync(
  [
    Buffer.from("vault"),
    Buffer.from("BTC-USDT-PERP"),
    authority.publicKey.toBuffer(),
  ],
  program.programId
);

await program.methods
  .initializeVault("BTC-USDT-PERP")
  .accounts({
    vault: vaultPda,
    authority: authority.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .rpc();
```

### 2. Authorize Relayer

Authorize relayer to submit settlements:

```typescript
// This would be a separate instruction (not implemented yet)
// For now, relayer authority must be initialized manually
```

### 3. Process Settlement Batch

Submit batch for settlement:

```typescript
const [batchPda] = PublicKey.findProgramAddressSync(
  [
    Buffer.from("batch"),
    vaultPda.toBuffer(),
    Buffer.from(vault.lastSettlement.toString()),
  ],
  program.programId
);

const merkleRoot = Buffer.from(merkleTree.getRoot());
const nonce = Date.now();

await program.methods
  .processSettlementBatch(merkleRoot, tradeCount, nonce)
  .accounts({
    vault: vaultPda,
    batch: batchPda,
    relayerAuthority: relayerAuthorityPda,
    relayer: relayer.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .signers([relayer])
  .rpc();
```

---

## Testing

### Unit Tests

Test individual instructions:

```typescript
it("Initializes vault", async () => {
  await program.methods
    .initializeVault("BTC-USDT-PERP")
    .accounts({...})
    .rpc();
  
  const vault = await program.account.settlementVault.fetch(vaultPda);
  assert.equal(vault.symbol, "BTC-USDT-PERP");
});
```

### Integration Tests

Test full settlement flow:

```typescript
it("Processes settlement batch", async () => {
  // 1. Initialize vault
  // 2. Build Merkle tree
  // 3. Submit batch
  // 4. Verify on-chain state
});
```

---

## Upgrade Strategy

### Program Upgrades

1. **Buffer Deployment:**
   - Deploy new program to buffer account
   - Test on devnet/localnet

2. **Governance Approval:**
   - Multisig approval for upgrade
   - Timelock delay (48 hours)

3. **State Migration:**
   - Migrate account data if needed
   - Update account structures

4. **Upgrade Execution:**
   - Set new program authority
   - Verify functionality

### Account Migration

If account structures change:
- Create migration script
- Copy data to new accounts
- Update references
- Deprecate old accounts

---

## Gas Costs

### Compute Units

- `initialize_vault`: ~15,000 CU
- `process_settlement_batch`: ~50,000 CU
- `update_position`: ~10,000 CU

### Transaction Fees

- Base fee: 5,000 lamports
- Compute fee: Varies by network congestion
- Priority fee: Optional for faster confirmation

---

## Limitations

1. **Batch Size:** Limited by transaction size (~1232 bytes)
2. **Compute Budget:** Max 1.4M CU per transaction
3. **Account Size:** Max 10KB per account
4. **String Length:** Max 32 bytes for symbol (can be extended)

---

## Future Improvements

1. **Position Updates:** Batch position updates in single transaction
2. **Cross-Program Invocation:** Integrate with liquidation engine
3. **Event Indexing:** Improved event structure for indexing
4. **Gas Optimization:** Reduce compute units per operation
5. **Account Compression:** Use state compression for smaller accounts

---

**Last Updated:** January 2025

