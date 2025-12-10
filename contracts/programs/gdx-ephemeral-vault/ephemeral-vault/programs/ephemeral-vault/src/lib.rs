use anchor_lang::prelude::*;

declare_id!("4qjPK7jBAmboCnR71UzeK61RzKGnUnFDtrgjJedu2gKB");

#[program]
pub mod ephemeral_vault {
    use super::*;

    /// Create ephemeral vault
    pub fn create_vault(
        ctx: Context<CreateVault>,
        session_duration: i64,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let clock = Clock::get()?;

        vault.parent_wallet = ctx.accounts.parent_wallet.key();
        vault.ephemeral_wallet = ctx.accounts.ephemeral_wallet.key();
        vault.session_start = clock.unix_timestamp;
        vault.session_expiry = clock.unix_timestamp
            .checked_add(session_duration)
            .ok_or(VaultError::Overflow)?;
        vault.is_active = true;
        vault.total_deposited = 0;
        vault.total_spent = 0;
        vault.bump = ctx.bumps.vault;

        emit!(VaultCreated {
            parent_wallet: vault.parent_wallet,
            ephemeral_wallet: vault.ephemeral_wallet,
            vault: vault.key(),
            session_start: vault.session_start,
            session_expiry: vault.session_expiry,
            timestamp: clock.unix_timestamp,
        });

        msg!("Ephemeral vault created: {}", vault.key());
        Ok(())
    }

    /// Approve delegate (ephemeral wallet)
    pub fn approve_delegate(
        ctx: Context<ApproveDelegate>,
        max_amount: u64,
    ) -> Result<()> {
        let vault = &ctx.accounts.vault;
        let delegation = &mut ctx.accounts.delegation;
        let clock = Clock::get()?;

        // Verify caller is parent wallet
        require!(
            ctx.accounts.parent_wallet.key() == vault.parent_wallet,
            VaultError::Unauthorized
        );

        // Verify vault is active
        require!(vault.is_active, VaultError::VaultInactive);

        // Verify session not expired
        require!(
            clock.unix_timestamp < vault.session_expiry,
            VaultError::SessionExpired
        );

        delegation.vault = vault.key();
        delegation.delegate = ctx.accounts.delegate.key();
        delegation.approved_at = clock.unix_timestamp;
        delegation.revoked_at = None;
        delegation.max_amount = max_amount;
        delegation.used_amount = 0;
        delegation.bump = ctx.bumps.delegation;

        emit!(DelegationApproved {
            vault: vault.key(),
            delegate: delegation.delegate,
            max_amount,
            timestamp: clock.unix_timestamp,
        });

        msg!("Delegation approved: {} -> {}", vault.parent_wallet, delegation.delegate);
        Ok(())
    }

    /// Auto-deposit SOL for transaction fees
    pub fn auto_deposit_sol(
        ctx: Context<AutoDepositSol>,
        amount: u64,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let clock = Clock::get()?;

        // Verify caller is parent wallet
        require!(
            ctx.accounts.parent_wallet.key() == vault.parent_wallet,
            VaultError::Unauthorized
        );

        // Verify vault is active
        require!(vault.is_active, VaultError::VaultInactive);

        // Verify session not expired
        require!(
            clock.unix_timestamp < vault.session_expiry,
            VaultError::SessionExpired
        );

        // Maximum deposit limit: 0.1 SOL (100_000_000 lamports)
        require!(amount <= 100_000_000, VaultError::DepositLimitExceeded);

        // Transfer SOL from parent to ephemeral wallet
        let parent_lamports = ctx.accounts.parent_wallet.lamports();
        require!(parent_lamports >= amount, VaultError::InsufficientFunds);
        
        **ctx.accounts.parent_wallet.to_account_info().try_borrow_mut_lamports()? -= amount;
        **ctx.accounts.ephemeral_wallet.to_account_info().try_borrow_mut_lamports()? += amount;

        vault.total_deposited = vault.total_deposited
            .checked_add(amount)
            .ok_or(VaultError::Overflow)?;

        emit!(SolDeposited {
            vault: vault.key(),
            parent_wallet: vault.parent_wallet,
            ephemeral_wallet: vault.ephemeral_wallet,
            amount,
            total_deposited: vault.total_deposited,
            timestamp: clock.unix_timestamp,
        });

        msg!("Deposited {} lamports to ephemeral wallet", amount);
        Ok(())
    }

    /// Execute trade using delegated authority
    pub fn execute_trade_delegated(
        ctx: Context<ExecuteTradeDelegated>,
        trade_amount: u64,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let delegation = &mut ctx.accounts.delegation;
        let clock = Clock::get()?;

        // Verify ephemeral wallet is signer
        require!(
            ctx.accounts.ephemeral_wallet.key() == vault.ephemeral_wallet,
            VaultError::Unauthorized
        );

        // Verify delegation exists and is active
        require!(
            delegation.delegate == vault.ephemeral_wallet,
            VaultError::DelegationNotFound
        );
        require!(delegation.revoked_at.is_none(), VaultError::DelegationRevoked);

        // Verify session not expired
        require!(
            clock.unix_timestamp < vault.session_expiry,
            VaultError::SessionExpired
        );

        // Verify vault is active
        require!(vault.is_active, VaultError::VaultInactive);

        // Verify amount within delegation limit
        let new_used = delegation.used_amount
            .checked_add(trade_amount)
            .ok_or(VaultError::Overflow)?;
        require!(new_used <= delegation.max_amount, VaultError::DelegationLimitExceeded);

        // Update delegation used amount
        delegation.used_amount = new_used;

        // Update vault last activity
        vault.last_activity = clock.unix_timestamp;

        // Note: Actual trade execution would be done via CPI to position-management program
        // Transaction fee deduction happens automatically via Solana runtime

        emit!(TradeExecuted {
            vault: vault.key(),
            ephemeral_wallet: vault.ephemeral_wallet,
            trade_amount,
            delegation_used: delegation.used_amount,
            timestamp: clock.unix_timestamp,
        });

        msg!("Trade executed via delegation: {} lamports", trade_amount);
        Ok(())
    }

    /// Revoke access (parent wallet)
    pub fn revoke_access(
        ctx: Context<RevokeAccess>,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let delegation = &mut ctx.accounts.delegation;
        let clock = Clock::get()?;

        // Verify caller is parent wallet
        require!(
            ctx.accounts.parent_wallet.key() == vault.parent_wallet,
            VaultError::Unauthorized
        );

        // Mark delegation as revoked
        delegation.revoked_at = Some(clock.unix_timestamp);

        // Return remaining SOL to parent wallet
        let ephemeral_balance = ctx.accounts.ephemeral_wallet.lamports();
        if ephemeral_balance > 0 {
            **ctx.accounts.ephemeral_wallet.to_account_info().try_borrow_mut_lamports()? -= ephemeral_balance;
            **ctx.accounts.parent_wallet.to_account_info().try_borrow_mut_lamports()? += ephemeral_balance;
            vault.total_spent = vault.total_spent
                .checked_add(ephemeral_balance)
                .ok_or(VaultError::Overflow)?;
        }

        // Mark vault as inactive
        vault.is_active = false;

        emit!(AccessRevoked {
            vault: vault.key(),
            parent_wallet: vault.parent_wallet,
            ephemeral_wallet: vault.ephemeral_wallet,
            returned_amount: ephemeral_balance,
            timestamp: clock.unix_timestamp,
        });

        msg!("Access revoked, returned {} lamports to parent", ephemeral_balance);
        Ok(())
    }

    /// Cleanup expired vault
    pub fn cleanup_expired_vault(
        ctx: Context<CleanupExpiredVault>,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let clock = Clock::get()?;

        // Verify vault is expired
        require!(
            clock.unix_timestamp >= vault.session_expiry,
            VaultError::SessionNotExpired
        );

        // Return all remaining SOL to parent wallet
        let ephemeral_balance = ctx.accounts.ephemeral_wallet.lamports();
        let cleanup_reward = 10_000; // 0.00001 SOL reward for cleanup

        if ephemeral_balance > cleanup_reward {
            let return_amount = ephemeral_balance
                .checked_sub(cleanup_reward)
                .ok_or(VaultError::Overflow)?;
            
            **ctx.accounts.ephemeral_wallet.to_account_info().try_borrow_mut_lamports()? -= return_amount;
            **ctx.accounts.parent_wallet.to_account_info().try_borrow_mut_lamports()? += return_amount;
            
            // Reward cleanup caller
            **ctx.accounts.cleanup_caller.to_account_info().try_borrow_mut_lamports()? += cleanup_reward;
            
            vault.total_spent = vault.total_spent
                .checked_add(return_amount)
                .ok_or(VaultError::Overflow)?;
        }

        // Close vault account (reclaim rent)
        // Note: In production, would close the account properly

        emit!(VaultCleanedUp {
            vault: vault.key(),
            parent_wallet: vault.parent_wallet,
            returned_amount: ephemeral_balance.saturating_sub(cleanup_reward),
            cleanup_reward,
            timestamp: clock.unix_timestamp,
        });

        msg!("Vault cleaned up, returned {} lamports", ephemeral_balance.saturating_sub(cleanup_reward));
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateVault<'info> {
    #[account(
        init,
        payer = parent_wallet,
        space = 8 + EphemeralVault::LEN,
        seeds = [b"ephemeral_vault", parent_wallet.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, EphemeralVault>,
    
    #[account(mut)]
    pub parent_wallet: Signer<'info>,
    
    /// CHECK: Ephemeral wallet (created off-chain)
    pub ephemeral_wallet: UncheckedAccount<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ApproveDelegate<'info> {
    #[account(
        mut,
        seeds = [b"ephemeral_vault", vault.parent_wallet.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, EphemeralVault>,
    
    #[account(
        init,
        payer = parent_wallet,
        space = 8 + VaultDelegation::LEN,
        seeds = [b"delegation", vault.key().as_ref(), delegate.key().as_ref()],
        bump
    )]
    pub delegation: Account<'info, VaultDelegation>,
    
    #[account(mut)]
    pub parent_wallet: Signer<'info>,
    
    /// CHECK: Delegate (ephemeral wallet)
    pub delegate: UncheckedAccount<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AutoDepositSol<'info> {
    #[account(
        mut,
        seeds = [b"ephemeral_vault", vault.parent_wallet.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, EphemeralVault>,
    
    #[account(mut)]
    pub parent_wallet: Signer<'info>,
    
    #[account(mut)]
    pub ephemeral_wallet: SystemAccount<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ExecuteTradeDelegated<'info> {
    #[account(
        mut,
        seeds = [b"ephemeral_vault", vault.parent_wallet.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, EphemeralVault>,
    
    #[account(
        mut,
        seeds = [b"delegation", vault.key().as_ref(), vault.ephemeral_wallet.as_ref()],
        bump = delegation.bump
    )]
    pub delegation: Account<'info, VaultDelegation>,
    
    #[account(mut)]
    pub ephemeral_wallet: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RevokeAccess<'info> {
    #[account(
        mut,
        seeds = [b"ephemeral_vault", vault.parent_wallet.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, EphemeralVault>,
    
    #[account(
        mut,
        seeds = [b"delegation", vault.key().as_ref(), vault.ephemeral_wallet.as_ref()],
        bump = delegation.bump
    )]
    pub delegation: Account<'info, VaultDelegation>,
    
    #[account(mut)]
    pub parent_wallet: Signer<'info>,
    
    #[account(mut)]
    pub ephemeral_wallet: SystemAccount<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CleanupExpiredVault<'info> {
    #[account(
        mut,
        seeds = [b"ephemeral_vault", vault.parent_wallet.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, EphemeralVault>,
    
    #[account(mut)]
    pub parent_wallet: SystemAccount<'info>,
    
    #[account(mut)]
    pub ephemeral_wallet: SystemAccount<'info>,
    
    #[account(mut)]
    pub cleanup_caller: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[account]
pub struct EphemeralVault {
    pub parent_wallet: Pubkey,
    pub ephemeral_wallet: Pubkey,
    pub session_start: i64,
    pub session_expiry: i64,
    pub last_activity: i64,
    pub is_active: bool,
    pub total_deposited: u64,
    pub total_spent: u64,
    pub bump: u8,
}

impl EphemeralVault {
    pub const LEN: usize = 32 + 32 + 8 + 8 + 8 + 1 + 8 + 8 + 1;
}

#[account]
pub struct VaultDelegation {
    pub vault: Pubkey,
    pub delegate: Pubkey,
    pub approved_at: i64,
    pub revoked_at: Option<i64>,
    pub max_amount: u64,
    pub used_amount: u64,
    pub bump: u8,
}

impl VaultDelegation {
    pub const LEN: usize = 32 + 32 + 8 + 9 + 8 + 8 + 1; // Option<i64> = 1 byte discriminator + 8 bytes
}

#[event]
pub struct VaultCreated {
    pub parent_wallet: Pubkey,
    pub ephemeral_wallet: Pubkey,
    pub vault: Pubkey,
    pub session_start: i64,
    pub session_expiry: i64,
    pub timestamp: i64,
}

#[event]
pub struct DelegationApproved {
    pub vault: Pubkey,
    pub delegate: Pubkey,
    pub max_amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct SolDeposited {
    pub vault: Pubkey,
    pub parent_wallet: Pubkey,
    pub ephemeral_wallet: Pubkey,
    pub amount: u64,
    pub total_deposited: u64,
    pub timestamp: i64,
}

#[event]
pub struct TradeExecuted {
    pub vault: Pubkey,
    pub ephemeral_wallet: Pubkey,
    pub trade_amount: u64,
    pub delegation_used: u64,
    pub timestamp: i64,
}

#[event]
pub struct AccessRevoked {
    pub vault: Pubkey,
    pub parent_wallet: Pubkey,
    pub ephemeral_wallet: Pubkey,
    pub returned_amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct VaultCleanedUp {
    pub vault: Pubkey,
    pub parent_wallet: Pubkey,
    pub returned_amount: u64,
    pub cleanup_reward: u64,
    pub timestamp: i64,
}

#[error_code]
pub enum VaultError {
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Vault is not active")]
    VaultInactive,
    #[msg("Session has expired")]
    SessionExpired,
    #[msg("Session has not expired")]
    SessionNotExpired,
    #[msg("Delegation not found")]
    DelegationNotFound,
    #[msg("Delegation has been revoked")]
    DelegationRevoked,
    #[msg("Delegation limit exceeded")]
    DelegationLimitExceeded,
    #[msg("Deposit limit exceeded")]
    DepositLimitExceeded,
    #[msg("Insufficient funds")]
    InsufficientFunds,
    #[msg("Arithmetic overflow")]
    Overflow,
}

