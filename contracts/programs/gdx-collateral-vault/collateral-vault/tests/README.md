# Running the Rust Test Suite

The collateral vault uses Rust integration tests with a standalone program design. The program has no test-specific code, and tests work with any validator state.

## Prerequisites

1. **Start solana-test-validator** (in a separate terminal):
   ```bash
   solana-test-validator
   ```
   The tests will automatically deploy the program if needed, so you can start with a fresh validator or one that already has the program deployed.

2. **Configuration File**:
   Ensure `tests/config.json` exists with the following structure:
   ```json
   {
     "program_id": "Ey323T3hUQwXXf4NCpRJjswQhYsh8qQ7WBdEEjuEoArM",
     "rpc_url": "http://127.0.0.1:8899"
   }
   ```
   The `program_id` should match the program ID in `Anchor.toml` and `programs/collateral-vault/src/lib.rs`.

## Running Tests

### Using Anchor Test Command (Recommended)

From the collateral-vault directory:
```bash
cd /Users/mradul.sahani/gq-godark/gdx/gdx-collateral-vault/collateral-vault
anchor test --skip-local-validator
```

This will:
1. Deploy the program automatically
2. Run all integration tests

### Running Tests Directly

If you want to run tests without Anchor's deployment:

1. **Ensure program is deployed**:
   ```bash
   cd /Users/mradul.sahani/gq-godark/gdx/gdx-collateral-vault/collateral-vault
   anchor deploy
   ```

2. **Run tests**:
   ```bash
   cd tests
   cargo test
   ```

### Run a specific test:
```bash
cargo test test_initialize_vault
cargo test test_deposit_collateral
cargo test test_withdraw_collateral
cargo test test_insufficient_balance_withdrawal
```

### Run tests with output:
```bash
cargo test -- --nocapture
```

## Test Structure

The test suite includes:

✅ **test_initialize_vault** - Creates and verifies vault account
✅ **test_deposit_collateral** - Full deposit flow with token minting and balance verification
✅ **test_withdraw_collateral** - Full withdrawal flow with balance verification  
✅ **test_insufficient_balance_withdrawal** - Error case testing

⚠️ **Ignored tests** (require CPI setup):
- test_lock_collateral
- test_unlock_collateral  
- test_transfer_between_vaults

To run ignored tests:
```bash
cargo test -- --ignored
```

## Test Features

- ✅ **Standalone Program**: No test-specific code in the program itself
- ✅ **Config-Based**: Program ID read from `tests/config.json`
- ✅ **Automatic Deployment**: Tests automatically deploy the program if not already deployed
- ✅ **Validator State Independent**: Works with fresh validator or existing deployments
- ✅ **Self-Contained Tests**: Each test creates its own accounts/resources from scratch
- ✅ **Retry Logic**: Uses retry logic for airdrops and balance checks
- ✅ **Clear Error Messages**: Helpful error messages if config is missing or invalid

## Files

- `tests/integration_test.rs` - Main test file with all test cases
- `tests/test_utils.rs` - Helper functions (config reading, deployment, fund_account, create_mint, etc.)
- `tests/config.json` - Test configuration (program ID and RPC URL)
- `tests/Cargo.toml` - Test dependencies

## Configuration

The `tests/config.json` file contains:
- `program_id`: The deployed program ID (must match Anchor.toml and lib.rs)
- `rpc_url`: The RPC URL for the validator (default: `http://127.0.0.1:8899`)

If the config file is missing or invalid, tests will fail with a clear error message.

## Notes

- Tests use instruction discriminators to call program instructions directly
- Lock/unlock/transfer tests are marked as `#[ignore]` since they require CPI setup with authorized programs
- Each test is independent and sets up its own accounts from scratch
- The program is deployed automatically at the start of each test if not already deployed
- Tests work regardless of validator state since they create all necessary accounts fresh


