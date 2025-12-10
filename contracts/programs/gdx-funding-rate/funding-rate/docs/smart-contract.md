# Smart Contract Documentation

## Program ID
```
FndRat111111111111111111111111111111111
```

## Account Structures

### FundingRateState
PDA account storing funding rate state for a symbol.

**Seeds:** `[b"funding_rate", symbol.as_bytes()]`

**Fields:**
- `symbol: String`
- `current_rate: i64` - Signed, basis points
- `mark_price: u64`
- `index_price: u64`
- `premium_index: i64`
- `interest_rate: i64`
- `last_update: i64`
- `hourly_samples: [i64; 3600]` - Circular buffer
- `sample_index: u16`

## Instructions

### initialize_funding_state
Initialize funding rate state for a symbol.

**Accounts:**
- `state` - FundingRateState PDA (init)
- `authority` - Signer
- `system_program` - System Program

### update_funding_rate
Update funding rate (called every second).

**Accounts:**
- `state` - FundingRateState PDA (mut)
- `oracle_authority` - Signer

**Parameters:**
- `mark_price: u64`
- `index_price: u64`

### apply_hourly_funding
Apply hourly funding payment to a position.

**Accounts:**
- `state` - FundingRateState PDA
- `position` - Position account
- `authority` - Signer

**Parameters:**
- `position_size: u64`

## Events

### FundingRateUpdated
Emitted when funding rate is updated.

### FundingPaymentApplied
Emitted when hourly payment is applied.

## Error Codes

- `InvalidPrice` - Price validation failed
- `Overflow` - Arithmetic overflow
- `DivisionByZero` - Division by zero
- `NoSamples` - No samples available
- `Unauthorized` - Unauthorized access

