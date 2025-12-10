# Smart Contract Documentation

## Account Structures

### OracleConfig

PDA account storing oracle configuration for a symbol.

```rust
pub struct OracleConfig {
    pub symbol: String,
    pub pyth_feed: Pubkey,
    pub switchboard_aggregator: Pubkey,
    pub max_staleness: i64,  // seconds
    pub max_confidence: u64,  // basis points
    pub max_deviation: u64,   // basis points
    pub bump: u8,
}
```

**PDA Seeds:** `[b"oracle_config", symbol.as_bytes()]`

### PriceData

Serializable price data structure.

```rust
pub struct PriceData {
    pub price: i64,
    pub confidence: u64,
    pub expo: i32,
    pub timestamp: i64,
    pub source: PriceSource,
}
```

## Instructions

### initialize_oracle_config

Initialize oracle configuration for a symbol.

**Accounts:**
- `config`: OracleConfig PDA (init)
- `authority`: Signer
- `system_program`: System Program

**Parameters:**
- `symbol`: String
- `pyth_feed`: Pubkey
- `switchboard_aggregator`: Pubkey
- `max_staleness`: i64
- `max_confidence`: u64
- `max_deviation`: u64

### get_pyth_price

Read price from Pyth Network (placeholder - requires actual Pyth SDK integration).

**Accounts:**
- `config`: OracleConfig
- `pyth_feed`: Pyth price feed account

**Returns:** `PriceData`

**Validation:**
- Price staleness < max_staleness
- Confidence interval acceptable

### get_switchboard_price

Read price from Switchboard aggregator (placeholder - requires actual Switchboard SDK integration).

**Accounts:**
- `config`: OracleConfig
- `switchboard_aggregator`: Switchboard aggregator account

**Returns:** `PriceData`

**Validation:**
- Update timestamp freshness
- Confidence level acceptable

### validate_price_consensus

Validate consensus price from multiple sources.

**Accounts:**
- `config`: OracleConfig

**Parameters:**
- `prices`: Vec<PriceData>

**Returns:** `u64` (consensus price)

**Validation:**
- At least 2 price sources
- Prices within max_deviation threshold
- Outliers rejected

## Security Considerations

### Price Staleness

All prices are validated for freshness. Stale prices (> max_staleness seconds) are rejected.

### Confidence Intervals

Prices with confidence intervals exceeding max_confidence are rejected.

### Outlier Detection

Prices deviating more than max_deviation from the median are rejected to prevent manipulation.

### Source Validation

Only configured oracle sources (Pyth, Switchboard) are accepted.

## Events

### OracleConfigInitialized

Emitted when oracle config is initialized.

### PythPriceRead

Emitted when Pyth price is successfully read.

### SwitchboardPriceRead

Emitted when Switchboard price is successfully read.

### OutlierDetected

Emitted when an outlier price is detected and rejected.

### ConsensusPriceValidated

Emitted when consensus price is successfully validated.

## Error Codes

- `PriceStale`: Price is older than max_staleness
- `ConfidenceTooHigh`: Confidence interval exceeds threshold
- `InvalidTimestamp`: Invalid timestamp value
- `NoPricesProvided`: Empty prices vector
- `InsufficientSources`: Less than 2 price sources
- `OutlierDetected`: Price deviates beyond threshold

