mod test_utils;

use anyhow::{Context, Result};
use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_program,
    transaction::Transaction,
};
use test_utils::*;

/// Setup function to ensure program is deployed before tests run
/// This is called at the start of each test to ensure the program is available
async fn setup_test_environment() -> Result<(RpcClient, Pubkey)> {
    // Read config to get RPC URL and program ID
    let config = read_test_config()?;
    let program_id = config
        .program_id
        .parse()
        .context("Failed to parse program_id from config.json")?;

    // Create RPC client
    let rpc_client =
        RpcClient::new_with_commitment(config.rpc_url.clone(), CommitmentConfig::confirmed());

    // Ensure program is deployed
    ensure_program_deployed(&rpc_client, &program_id).await?;

    Ok((rpc_client, program_id))
}

#[tokio::test(flavor = "multi_thread")]
async fn test_initialize_vault() -> Result<()> {
    println!("\n🧪 Testing vault initialization...");

    // Setup test environment (ensures program is deployed)
    let (rpc_client, program_id) = setup_test_environment().await?;

    // Create and fund payer
    let payer = Keypair::new();
    fund_account_simple(&rpc_client, &payer.pubkey(), 10_000_000_000).await?;

    // Create mint and mint authority
    let mint_authority = Keypair::new();
    fund_account_simple(&rpc_client, &mint_authority.pubkey(), 2_000_000_000).await?;

    let mint = create_test_mint_simple(&rpc_client, &payer, &mint_authority.pubkey(), 6).await?;
    println!("✓ Created test mint: {}", mint);

    // Derive vault PDA with bump seed
    let (vault_pda, vault_bump) =
        Pubkey::find_program_address(&[b"vault", payer.pubkey().as_ref()], &program_id);

    // Create vault token account
    let vault_token_account =
        get_or_create_token_account_simple(&rpc_client, &payer, &mint, &vault_pda).await?;
    println!("✓ Created vault token account: {}", vault_token_account);

    // Build initialize vault instruction with correct discriminator from IDL
    let initialize_vault_ix = build_initialize_vault_instruction(
        &program_id,
        &vault_pda,
        &payer.pubkey(),
        &vault_token_account,
        vault_bump,
    )?;

    // Send transaction
    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut transaction =
        Transaction::new_with_payer(&[initialize_vault_ix], Some(&payer.pubkey()));
    transaction.sign(&[&payer], recent_blockhash);

    let signature = rpc_client.send_and_confirm_transaction(&transaction)?;
    println!("✓ Vault initialized, tx: {}", signature);

    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Verify vault account exists and has correct data
    let vault_account = rpc_client.get_account(&vault_pda)?;
    assert!(
        !vault_account.data.is_empty(),
        "Vault account should have data"
    );
    println!(
        "✓ Vault account created with {} bytes of data",
        vault_account.data.len()
    );

    println!("✅ Vault initialization test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_deposit_collateral() -> Result<()> {
    println!("\n🧪 Testing collateral deposit...");

    // Setup test environment (ensures program is deployed)
    let (rpc_client, program_id) = setup_test_environment().await?;

    let payer = Keypair::new();
    fund_account_simple(&rpc_client, &payer.pubkey(), 10_000_000_000).await?;

    let mint_authority = Keypair::new();
    fund_account_simple(&rpc_client, &mint_authority.pubkey(), 2_000_000_000).await?;

    let mint = create_test_mint_simple(&rpc_client, &payer, &mint_authority.pubkey(), 6).await?;
    let (vault_pda, vault_bump) =
        Pubkey::find_program_address(&[b"vault", payer.pubkey().as_ref()], &program_id);

    let vault_token_account =
        get_or_create_token_account_simple(&rpc_client, &payer, &mint, &vault_pda).await?;

    let user_token_account =
        get_or_create_token_account_simple(&rpc_client, &payer, &mint, &payer.pubkey()).await?;

    // Initialize vault first
    let initialize_vault_ix = build_initialize_vault_instruction(
        &program_id,
        &vault_pda,
        &payer.pubkey(),
        &vault_token_account,
        vault_bump,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut init_tx = Transaction::new_with_payer(&[initialize_vault_ix], Some(&payer.pubkey()));
    init_tx.sign(&[&payer], recent_blockhash);
    rpc_client.send_and_confirm_transaction(&init_tx)?;

    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Mint tokens to user
    let deposit_amount = 1000; // 1000 USDT
    mint_tokens_simple(
        &rpc_client,
        &payer,
        &mint,
        &user_token_account,
        &mint_authority,
        deposit_amount,
        6,
    )
    .await?;

    let user_balance_before = get_token_balance_simple(&rpc_client, &user_token_account).await?;
    let vault_balance_before = get_token_balance_simple(&rpc_client, &vault_token_account).await?;
    println!("✓ User balance before: {}", user_balance_before);
    println!("✓ Vault balance before: {}", vault_balance_before);

    // Deposit
    let deposit_amount_lamports = deposit_amount * 10u64.pow(6);
    let deposit_ix = build_deposit_instruction(
        &program_id,
        &vault_pda,
        &payer.pubkey(),
        &user_token_account,
        &vault_token_account,
        deposit_amount_lamports,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut deposit_tx = Transaction::new_with_payer(&[deposit_ix], Some(&payer.pubkey()));
    deposit_tx.sign(&[&payer], recent_blockhash);

    let signature = rpc_client.send_and_confirm_transaction(&deposit_tx)?;
    println!("✓ Deposited, tx: {}", signature);

    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Verify token balances changed
    let user_balance_after = get_token_balance_simple(&rpc_client, &user_token_account).await?;
    let vault_balance_after = get_token_balance_simple(&rpc_client, &vault_token_account).await?;

    println!("✓ User balance after: {}", user_balance_after);
    println!("✓ Vault balance after: {}", vault_balance_after);

    assert_eq!(
        user_balance_before - user_balance_after,
        deposit_amount_lamports,
        "User balance should decrease by deposit amount"
    );
    assert_eq!(
        vault_balance_after - vault_balance_before,
        deposit_amount_lamports,
        "Vault balance should increase by deposit amount"
    );

    println!("✅ Deposit test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_withdraw_collateral() -> Result<()> {
    println!("\n🧪 Testing collateral withdrawal...");

    // Setup test environment (ensures program is deployed)
    let (rpc_client, program_id) = setup_test_environment().await?;

    let payer = Keypair::new();
    fund_account_simple(&rpc_client, &payer.pubkey(), 10_000_000_000).await?;

    let mint_authority = Keypair::new();
    fund_account_simple(&rpc_client, &mint_authority.pubkey(), 2_000_000_000).await?;

    let mint = create_test_mint_simple(&rpc_client, &payer, &mint_authority.pubkey(), 6).await?;
    let (vault_pda, vault_bump) =
        Pubkey::find_program_address(&[b"vault", payer.pubkey().as_ref()], &program_id);

    let vault_token_account =
        get_or_create_token_account_simple(&rpc_client, &payer, &mint, &vault_pda).await?;

    let user_token_account =
        get_or_create_token_account_simple(&rpc_client, &payer, &mint, &payer.pubkey()).await?;

    // Initialize vault
    let initialize_vault_ix = build_initialize_vault_instruction(
        &program_id,
        &vault_pda,
        &payer.pubkey(),
        &vault_token_account,
        vault_bump,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut init_tx = Transaction::new_with_payer(&[initialize_vault_ix], Some(&payer.pubkey()));
    init_tx.sign(&[&payer], recent_blockhash);
    rpc_client.send_and_confirm_transaction(&init_tx)?;
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Mint and deposit
    mint_tokens_simple(
        &rpc_client,
        &payer,
        &mint,
        &user_token_account,
        &mint_authority,
        1000,
        6,
    )
    .await?;

    let deposit_amount = 1000 * 10u64.pow(6);
    let deposit_ix = build_deposit_instruction(
        &program_id,
        &vault_pda,
        &payer.pubkey(),
        &user_token_account,
        &vault_token_account,
        deposit_amount,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut deposit_tx = Transaction::new_with_payer(&[deposit_ix], Some(&payer.pubkey()));
    deposit_tx.sign(&[&payer], recent_blockhash);
    rpc_client.send_and_confirm_transaction(&deposit_tx)?;
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Get balances before withdrawal
    let vault_balance_before = get_token_balance_simple(&rpc_client, &vault_token_account).await?;
    let user_balance_before = get_token_balance_simple(&rpc_client, &user_token_account).await?;

    // Withdraw
    let withdraw_amount = 500 * 10u64.pow(6); // 500 USDT
    let withdraw_ix = build_withdraw_instruction(
        &program_id,
        &vault_pda,
        &payer.pubkey(),
        &user_token_account,
        &vault_token_account,
        withdraw_amount,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut withdraw_tx = Transaction::new_with_payer(&[withdraw_ix], Some(&payer.pubkey()));
    withdraw_tx.sign(&[&payer], recent_blockhash);

    let signature = rpc_client.send_and_confirm_transaction(&withdraw_tx)?;
    println!("✓ Withdrew, tx: {}", signature);

    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Verify balances
    let vault_balance_after = get_token_balance_simple(&rpc_client, &vault_token_account).await?;
    let user_balance_after = get_token_balance_simple(&rpc_client, &user_token_account).await?;

    assert_eq!(
        vault_balance_before - vault_balance_after,
        withdraw_amount,
        "Vault balance should decrease by withdrawal amount"
    );
    assert_eq!(
        user_balance_after - user_balance_before,
        withdraw_amount,
        "User balance should increase by withdrawal amount"
    );

    println!("✅ Withdrawal test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_insufficient_balance_withdrawal() -> Result<()> {
    println!("\n🧪 Testing insufficient balance withdrawal rejection...");

    // Setup test environment (ensures program is deployed)
    let (rpc_client, program_id) = setup_test_environment().await?;

    let payer = Keypair::new();
    fund_account_simple(&rpc_client, &payer.pubkey(), 10_000_000_000).await?;

    let mint_authority = Keypair::new();
    fund_account_simple(&rpc_client, &mint_authority.pubkey(), 2_000_000_000).await?;

    let mint = create_test_mint_simple(&rpc_client, &payer, &mint_authority.pubkey(), 6).await?;
    let (vault_pda, vault_bump) =
        Pubkey::find_program_address(&[b"vault", payer.pubkey().as_ref()], &program_id);

    let vault_token_account =
        get_or_create_token_account_simple(&rpc_client, &payer, &mint, &vault_pda).await?;

    let user_token_account =
        get_or_create_token_account_simple(&rpc_client, &payer, &mint, &payer.pubkey()).await?;

    // Initialize vault
    let initialize_vault_ix = build_initialize_vault_instruction(
        &program_id,
        &vault_pda,
        &payer.pubkey(),
        &vault_token_account,
        vault_bump,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut init_tx = Transaction::new_with_payer(&[initialize_vault_ix], Some(&payer.pubkey()));
    init_tx.sign(&[&payer], recent_blockhash);
    rpc_client.send_and_confirm_transaction(&init_tx)?;
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Try to withdraw from empty vault
    let excessive_amount = 1000 * 10u64.pow(6);
    let withdraw_ix = build_withdraw_instruction(
        &program_id,
        &vault_pda,
        &payer.pubkey(),
        &user_token_account,
        &vault_token_account,
        excessive_amount,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut withdraw_tx = Transaction::new_with_payer(&[withdraw_ix], Some(&payer.pubkey()));
    withdraw_tx.sign(&[&payer], recent_blockhash);

    let result = rpc_client.send_and_confirm_transaction(&withdraw_tx);

    assert!(
        result.is_err(),
        "Should have failed with InsufficientBalance error"
    );
    println!("✓ Correctly rejected withdrawal exceeding balance");

    println!("✅ Insufficient balance test passed!");
    Ok(())
}

// Helper functions to build program instructions with correct discriminators from IDL

fn build_initialize_vault_instruction(
    program_id: &Pubkey,
    vault: &Pubkey,
    owner: &Pubkey,
    vault_token_account: &Pubkey,
    _vault_bump: u8,
) -> Result<solana_sdk::instruction::Instruction> {
    // Correct discriminator from IDL: [48, 191, 163, 44, 71, 129, 63, 164]
    let discriminator: [u8; 8] = [48, 191, 163, 44, 71, 129, 63, 164];

    // Account order matches IDL: vault, owner, vault_token_account, token_program, system_program
    let accounts = vec![
        solana_sdk::instruction::AccountMeta::new(*vault, false), // PDA, writable
        solana_sdk::instruction::AccountMeta::new(*owner, true),  // Signer, writable
        solana_sdk::instruction::AccountMeta::new(*vault_token_account, false), // Writable
        solana_sdk::instruction::AccountMeta::new_readonly(spl_token::id(), false), // Token program
        solana_sdk::instruction::AccountMeta::new_readonly(system_program::ID, false), // System program
    ];

    Ok(solana_sdk::instruction::Instruction {
        program_id: *program_id,
        accounts,
        data: discriminator.to_vec(),
    })
}

fn build_deposit_instruction(
    program_id: &Pubkey,
    vault: &Pubkey,
    owner: &Pubkey,
    user_token_account: &Pubkey,
    vault_token_account: &Pubkey,
    amount: u64,
) -> Result<solana_sdk::instruction::Instruction> {
    // Correct discriminator from IDL: [242, 35, 198, 137, 82, 225, 242, 182]
    let discriminator: [u8; 8] = [242, 35, 198, 137, 82, 225, 242, 182];

    // Account order matches IDL: vault, owner, user_token_account, vault_token_account, token_program
    let accounts = vec![
        solana_sdk::instruction::AccountMeta::new(*vault, false), // PDA, writable
        solana_sdk::instruction::AccountMeta::new(*owner, true),  // Signer, writable
        solana_sdk::instruction::AccountMeta::new(*user_token_account, false), // Writable
        solana_sdk::instruction::AccountMeta::new(*vault_token_account, false), // Writable
        solana_sdk::instruction::AccountMeta::new_readonly(spl_token::id(), false), // Token program
    ];

    let mut data = discriminator.to_vec();
    data.extend_from_slice(&amount.to_le_bytes());

    Ok(solana_sdk::instruction::Instruction {
        program_id: *program_id,
        accounts,
        data,
    })
}

fn build_withdraw_instruction(
    program_id: &Pubkey,
    vault: &Pubkey,
    owner: &Pubkey,
    user_token_account: &Pubkey,
    vault_token_account: &Pubkey,
    amount: u64,
) -> Result<solana_sdk::instruction::Instruction> {
    // Correct discriminator from IDL: [183, 18, 70, 156, 148, 109, 161, 34]
    let discriminator: [u8; 8] = [183, 18, 70, 156, 148, 109, 161, 34];

    // Account order matches IDL: vault, owner, user_token_account, vault_token_account, token_program
    let accounts = vec![
        solana_sdk::instruction::AccountMeta::new(*vault, false), // PDA, writable
        solana_sdk::instruction::AccountMeta::new(*owner, true),  // Signer, writable
        solana_sdk::instruction::AccountMeta::new(*user_token_account, false), // Writable
        solana_sdk::instruction::AccountMeta::new(*vault_token_account, false), // Writable
        solana_sdk::instruction::AccountMeta::new_readonly(spl_token::id(), false), // Token program
    ];

    let mut data = discriminator.to_vec();
    data.extend_from_slice(&amount.to_le_bytes());

    Ok(solana_sdk::instruction::Instruction {
        program_id: *program_id,
        accounts,
        data,
    })
}

// Note: Lock/unlock/transfer tests require CPI setup with authorized programs
// These are placeholders showing the structure

#[tokio::test(flavor = "multi_thread")]
#[ignore = "Requires CPI setup with authorized program"]
async fn test_lock_collateral() -> Result<()> {
    println!("\n🧪 Testing lock collateral (requires CPI setup)...");

    // TODO: Implement with mock authorized program
    // 1. Setup vault with balance
    // 2. Call lock_collateral from authorized program via CPI
    // 3. Verify locked_balance increased and available_balance decreased

    println!("⚠️  Lock collateral test - requires CPI setup with authorized program");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "Requires CPI setup with authorized program"]
async fn test_unlock_collateral() -> Result<()> {
    println!("\n🧪 Testing unlock collateral (requires CPI setup)...");

    // TODO: Implement with mock authorized program
    // 1. Setup vault with locked balance
    // 2. Call unlock_collateral from authorized program via CPI
    // 3. Verify locked_balance decreased and available_balance increased

    println!("⚠️  Unlock collateral test - requires CPI setup with authorized program");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "Requires CPI setup with authorized program"]
async fn test_transfer_between_vaults() -> Result<()> {
    println!("\n🧪 Testing transfer between vaults (requires CPI setup)...");

    // TODO: Implement with mock authorized program
    // 1. Create two vaults
    // 2. Deposit to first vault
    // 3. Call transfer_collateral from authorized program via CPI
    // 4. Verify balances updated correctly

    println!("⚠️  Transfer test - requires CPI setup with authorized program");
    Ok(())
}
