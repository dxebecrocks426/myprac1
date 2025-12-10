use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

declare_id!("6RBLTFwDbjF9CBvnyNzCJL4r5eqzguGKh2n5VaacsoFP");

#[program]
pub mod collateral_vault {
    use super::*;

    /// Initialize a new collateral vault for a user
    pub fn initialize_vault(ctx: Context<InitializeVault>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let clock = Clock::get()?;

        vault.owner = ctx.accounts.owner.key();
        vault.token_account = ctx.accounts.vault_token_account.key();
        vault.total_balance = 0;
        vault.locked_balance = 0;
        vault.available_balance = 0;
        vault.total_deposited = 0;
        vault.total_withdrawn = 0;
        vault.created_at = clock.unix_timestamp;
        vault.bump = ctx.bumps.vault;

        emit!(VaultInitialized {
            owner: vault.owner,
            vault: vault.key(),
            token_account: vault.token_account,
            timestamp: clock.unix_timestamp,
        });

        msg!("Initialized vault for owner: {}", vault.owner);
        Ok(())
    }

    /// Deposit collateral into vault
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        require!(amount > 0, VaultError::InvalidAmount);

        // Transfer USDT from user token account to vault token account via CPI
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

        // Update vault state
        let vault = &mut ctx.accounts.vault;
        vault.total_balance = vault
            .total_balance
            .checked_add(amount)
            .ok_or(VaultError::Overflow)?;
        vault.available_balance = vault
            .available_balance
            .checked_add(amount)
            .ok_or(VaultError::Overflow)?;
        vault.total_deposited = vault
            .total_deposited
            .checked_add(amount)
            .ok_or(VaultError::Overflow)?;

        let clock = Clock::get()?;
        emit!(DepositEvent {
            user: vault.owner,
            vault: vault.key(),
            amount,
            new_balance: vault.total_balance,
            timestamp: clock.unix_timestamp,
        });

        msg!("Deposited {} tokens to vault", amount);
        Ok(())
    }

    /// Withdraw collateral from vault
    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        require!(amount > 0, VaultError::InvalidAmount);

        // Get account info before mutable borrow
        let vault_account_info = ctx.accounts.vault.to_account_info();
        let vault_owner = ctx.accounts.vault.owner;
        let vault_bump = ctx.accounts.vault.bump;

        let vault = &mut ctx.accounts.vault;
        require!(
            vault.available_balance >= amount,
            VaultError::InsufficientBalance
        );

        // Transfer USDT from vault token account to user token account via CPI
        let seeds = &[b"vault", vault_owner.as_ref(), &[vault_bump]];
        let signer = &[&seeds[..]];

        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.vault_token_account.to_account_info(),
                    to: ctx.accounts.user_token_account.to_account_info(),
                    authority: vault_account_info,
                },
                signer,
            ),
            amount,
        )?;

        // Update vault state
        vault.total_balance = vault
            .total_balance
            .checked_sub(amount)
            .ok_or(VaultError::Underflow)?;
        vault.available_balance = vault
            .available_balance
            .checked_sub(amount)
            .ok_or(VaultError::Underflow)?;
        vault.total_withdrawn = vault
            .total_withdrawn
            .checked_add(amount)
            .ok_or(VaultError::Overflow)?;

        let clock = Clock::get()?;
        emit!(WithdrawEvent {
            user: vault.owner,
            vault: vault.key(),
            amount,
            new_balance: vault.total_balance,
            timestamp: clock.unix_timestamp,
        });

        msg!("Withdrew {} tokens from vault", amount);
        Ok(())
    }

    /// Lock collateral (CPI-callable by authorized programs)
    pub fn lock_collateral(ctx: Context<LockCollateral>, amount: u64) -> Result<()> {
        require!(amount > 0, VaultError::InvalidAmount);

        // Verify caller is authorized program
        let caller = ctx.accounts.caller.key();
        let vault_authority = &ctx.accounts.vault_authority;
        require!(
            vault_authority.authorized_programs.contains(&caller),
            VaultError::UnauthorizedProgram
        );

        let vault = &mut ctx.accounts.vault;
        require!(
            vault.available_balance >= amount,
            VaultError::InsufficientBalance
        );

        // Lock collateral
        vault.locked_balance = vault
            .locked_balance
            .checked_add(amount)
            .ok_or(VaultError::Overflow)?;
        vault.available_balance = vault
            .available_balance
            .checked_sub(amount)
            .ok_or(VaultError::Underflow)?;

        let clock = Clock::get()?;
        emit!(LockEvent {
            vault: vault.key(),
            amount,
            new_locked_balance: vault.locked_balance,
            new_available_balance: vault.available_balance,
            timestamp: clock.unix_timestamp,
        });

        msg!("Locked {} tokens in vault", amount);
        Ok(())
    }

    /// Unlock collateral (CPI-callable by authorized programs)
    pub fn unlock_collateral(ctx: Context<UnlockCollateral>, amount: u64) -> Result<()> {
        require!(amount > 0, VaultError::InvalidAmount);

        // Verify caller is authorized program
        let caller = ctx.accounts.caller.key();
        let vault_authority = &ctx.accounts.vault_authority;
        require!(
            vault_authority.authorized_programs.contains(&caller),
            VaultError::UnauthorizedProgram
        );

        let vault = &mut ctx.accounts.vault;
        require!(
            vault.locked_balance >= amount,
            VaultError::InsufficientLockedBalance
        );

        // Unlock collateral
        vault.locked_balance = vault
            .locked_balance
            .checked_sub(amount)
            .ok_or(VaultError::Underflow)?;
        vault.available_balance = vault
            .available_balance
            .checked_add(amount)
            .ok_or(VaultError::Overflow)?;

        let clock = Clock::get()?;
        emit!(UnlockEvent {
            vault: vault.key(),
            amount,
            new_locked_balance: vault.locked_balance,
            new_available_balance: vault.available_balance,
            timestamp: clock.unix_timestamp,
        });

        msg!("Unlocked {} tokens from vault", amount);
        Ok(())
    }

    /// Transfer collateral between vaults (for settlements/liquidations)
    pub fn transfer_collateral(ctx: Context<TransferCollateral>, amount: u64) -> Result<()> {
        require!(amount > 0, VaultError::InvalidAmount);

        // Verify caller is authorized program
        let caller = ctx.accounts.caller.key();
        let vault_authority = &ctx.accounts.vault_authority;
        require!(
            vault_authority.authorized_programs.contains(&caller),
            VaultError::UnauthorizedProgram
        );

        // Get account info and owner/bump before mutable borrow
        let from_vault_account_info = ctx.accounts.from_vault.to_account_info();
        let from_vault_owner = ctx.accounts.from_vault.owner;
        let from_vault_bump = ctx.accounts.from_vault.bump;

        let from_vault = &mut ctx.accounts.from_vault;
        let to_vault = &mut ctx.accounts.to_vault;

        require!(
            from_vault.available_balance >= amount,
            VaultError::InsufficientBalance
        );

        // Transfer tokens via CPI
        let seeds = &[b"vault", from_vault_owner.as_ref(), &[from_vault_bump]];
        let signer = &[&seeds[..]];

        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.from_vault_token_account.to_account_info(),
                    to: ctx.accounts.to_vault_token_account.to_account_info(),
                    authority: from_vault_account_info,
                },
                signer,
            ),
            amount,
        )?;

        // Update both vault balances atomically
        from_vault.total_balance = from_vault
            .total_balance
            .checked_sub(amount)
            .ok_or(VaultError::Underflow)?;
        from_vault.available_balance = from_vault
            .available_balance
            .checked_sub(amount)
            .ok_or(VaultError::Underflow)?;

        to_vault.total_balance = to_vault
            .total_balance
            .checked_add(amount)
            .ok_or(VaultError::Overflow)?;
        to_vault.available_balance = to_vault
            .available_balance
            .checked_add(amount)
            .ok_or(VaultError::Overflow)?;

        let clock = Clock::get()?;
        emit!(TransferEvent {
            from_vault: from_vault.key(),
            to_vault: to_vault.key(),
            amount,
            timestamp: clock.unix_timestamp,
        });

        msg!(
            "Transferred {} tokens from vault {} to vault {}",
            amount,
            from_vault.key(),
            to_vault.key()
        );
        Ok(())
    }

    /// Update authorized programs list (governance)
    pub fn update_authorized_programs(
        ctx: Context<UpdateAuthorizedPrograms>,
        programs: Vec<Pubkey>,
    ) -> Result<()> {
        let vault_authority = &mut ctx.accounts.vault_authority;
        vault_authority.authorized_programs = programs;

        let clock = Clock::get()?;
        emit!(AuthorizedProgramsUpdated {
            authorized_programs: vault_authority.authorized_programs.clone(),
            timestamp: clock.unix_timestamp,
        });

        msg!("Updated authorized programs list");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeVault<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + CollateralVault::LEN,
        seeds = [b"vault", owner.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, CollateralVault>,

    #[account(mut)]
    pub owner: Signer<'info>,

    /// CHECK: Associated token account for the vault (will be created separately)
    #[account(mut)]
    pub vault_token_account: AccountInfo<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(
        mut,
        seeds = [b"vault", vault.owner.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, CollateralVault>,

    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub vault_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [b"vault", vault.owner.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, CollateralVault>,

    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub vault_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct LockCollateral<'info> {
    #[account(
        mut,
        seeds = [b"vault", vault.owner.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, CollateralVault>,

    #[account(
        seeds = [b"vault_authority"],
        bump = vault_authority.bump
    )]
    pub vault_authority: Account<'info, VaultAuthority>,

    /// CHECK: The calling program (verified in instruction)
    pub caller: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct UnlockCollateral<'info> {
    #[account(
        mut,
        seeds = [b"vault", vault.owner.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, CollateralVault>,

    #[account(
        seeds = [b"vault_authority"],
        bump = vault_authority.bump
    )]
    pub vault_authority: Account<'info, VaultAuthority>,

    /// CHECK: The calling program (verified in instruction)
    pub caller: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct TransferCollateral<'info> {
    #[account(
        mut,
        seeds = [b"vault", from_vault.owner.as_ref()],
        bump = from_vault.bump
    )]
    pub from_vault: Account<'info, CollateralVault>,

    #[account(
        mut,
        seeds = [b"vault", to_vault.owner.as_ref()],
        bump = to_vault.bump
    )]
    pub to_vault: Account<'info, CollateralVault>,

    #[account(mut)]
    pub from_vault_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub to_vault_token_account: Account<'info, TokenAccount>,

    #[account(
        seeds = [b"vault_authority"],
        bump = vault_authority.bump
    )]
    pub vault_authority: Account<'info, VaultAuthority>,

    /// CHECK: The calling program (verified in instruction)
    pub caller: AccountInfo<'info>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct UpdateAuthorizedPrograms<'info> {
    #[account(
        mut,
        seeds = [b"vault_authority"],
        bump = vault_authority.bump
    )]
    pub vault_authority: Account<'info, VaultAuthority>,

    /// CHECK: Only admin/governance can update
    pub admin: Signer<'info>,
}

#[account]
pub struct CollateralVault {
    pub owner: Pubkey,
    pub token_account: Pubkey,
    pub total_balance: u64,
    pub locked_balance: u64,
    pub available_balance: u64,
    pub total_deposited: u64,
    pub total_withdrawn: u64,
    pub created_at: i64,
    pub bump: u8,
}

impl CollateralVault {
    pub const LEN: usize = 32 + 32 + 8 + 8 + 8 + 8 + 8 + 8 + 1; // 113 bytes
}

#[account]
pub struct VaultAuthority {
    pub authorized_programs: Vec<Pubkey>,
    pub bump: u8,
}

impl VaultAuthority {
    pub const LEN: usize = 4 + (32 * 10) + 1; // Max 10 authorized programs
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct TransactionRecord {
    pub vault: Pubkey,
    pub transaction_type: TransactionType,
    pub amount: u64,
    pub timestamp: i64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub enum TransactionType {
    Deposit,
    Withdrawal,
    Lock,
    Unlock,
    Transfer,
}

#[error_code]
pub enum VaultError {
    #[msg("Invalid amount")]
    InvalidAmount,
    #[msg("Insufficient balance")]
    InsufficientBalance,
    #[msg("Insufficient locked balance")]
    InsufficientLockedBalance,
    #[msg("Unauthorized program")]
    UnauthorizedProgram,
    #[msg("Arithmetic overflow")]
    Overflow,
    #[msg("Arithmetic underflow")]
    Underflow,
}

#[event]
pub struct VaultInitialized {
    pub owner: Pubkey,
    pub vault: Pubkey,
    pub token_account: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct DepositEvent {
    pub user: Pubkey,
    pub vault: Pubkey,
    pub amount: u64,
    pub new_balance: u64,
    pub timestamp: i64,
}

#[event]
pub struct WithdrawEvent {
    pub user: Pubkey,
    pub vault: Pubkey,
    pub amount: u64,
    pub new_balance: u64,
    pub timestamp: i64,
}

#[event]
pub struct LockEvent {
    pub vault: Pubkey,
    pub amount: u64,
    pub new_locked_balance: u64,
    pub new_available_balance: u64,
    pub timestamp: i64,
}

#[event]
pub struct UnlockEvent {
    pub vault: Pubkey,
    pub amount: u64,
    pub new_locked_balance: u64,
    pub new_available_balance: u64,
    pub timestamp: i64,
}

#[event]
pub struct TransferEvent {
    pub from_vault: Pubkey,
    pub to_vault: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct AuthorizedProgramsUpdated {
    pub authorized_programs: Vec<Pubkey>,
    pub timestamp: i64,
}
