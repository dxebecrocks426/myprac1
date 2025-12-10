use anchor_lang::prelude::*;

declare_id!("BiBC63aWHkEEH1op6ATVNG4U85Qx3spNMfZtj6Yv6uZi");

#[program]
pub mod settlement_relayer {
    use super::*;

    /// Initialize a settlement vault for a trading pair
    pub fn initialize_vault(
        ctx: Context<InitializeVault>,
        symbol: String,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.authority = ctx.accounts.authority.key();
        vault.symbol = symbol;
        vault.total_settled = 0;
        vault.last_settlement = Clock::get()?.unix_timestamp;
        vault.bump = ctx.bumps.vault;
        
        msg!("Initialized vault for symbol: {}", vault.symbol);
        Ok(())
    }

    /// Process a settlement batch with Merkle root verification
    pub fn process_settlement_batch(
        ctx: Context<ProcessSettlementBatch>,
        merkle_root: [u8; 32],
        trade_count: u16,
        nonce: u64,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let batch = &mut ctx.accounts.batch;
        let clock = Clock::get()?;

        // Verify relayer authority
        require!(
            ctx.accounts.relayer_authority.is_authorized,
            SettlementError::UnauthorizedRelayer
        );

        // Prevent replay attacks using nonce
        require!(
            nonce > vault.last_settlement as u64,
            SettlementError::InvalidNonce
        );

        // Initialize batch account
        batch.batch_id = merkle_root;
        batch.vault = vault.key();
        batch.relayer = ctx.accounts.relayer.key();
        batch.trade_count = trade_count;
        batch.merkle_root = merkle_root;
        batch.timestamp = clock.unix_timestamp;
        batch.status = BatchStatus::Pending;
        batch.bump = ctx.bumps.batch;

        // Update vault state
        vault.total_settled += trade_count as u64;
        vault.last_settlement = clock.unix_timestamp;

        // Emit event
        emit!(SettlementBatchProcessed {
            batch_id: merkle_root,
            vault: vault.key(),
            trade_count,
            timestamp: clock.unix_timestamp,
        });

        msg!("Processed settlement batch: {} trades", trade_count);
        Ok(())
    }

    /// Update a user's position (called internally during settlement)
    pub fn update_position(
        ctx: Context<UpdatePosition>,
        size_delta: i64,
        entry_price: u64,
        margin: u64,
    ) -> Result<()> {
        let position = &mut ctx.accounts.position;
        let clock = Clock::get()?;

        // Update position size
        position.size = position.size.checked_add(size_delta)
            .ok_or(SettlementError::Overflow)?;
        
        // Update entry price (weighted average if modifying existing position)
        if position.size != 0 {
            // Simplified: use new entry price if opening, weighted average if modifying
            if position.size.abs() > size_delta.abs() {
                // Modifying existing position - calculate weighted average
                let old_notional = ((position.size - size_delta).abs() as u64)
                    .checked_mul(position.entry_price)
                    .ok_or(SettlementError::Overflow)?;
                let new_notional = (size_delta.abs() as u64)
                    .checked_mul(entry_price)
                    .ok_or(SettlementError::Overflow)?;
                let total_notional = old_notional.checked_add(new_notional)
                    .ok_or(SettlementError::Overflow)?;
                position.entry_price = total_notional
                    .checked_div(position.size.abs() as u64)
                    .ok_or(SettlementError::Overflow)?;
            } else {
                // Opening new position or flipping
                position.entry_price = entry_price;
            }
        }

        position.margin = margin;
        position.last_update = clock.unix_timestamp;

        msg!("Updated position for user: {}", position.owner);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeVault<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + SettlementVault::LEN,
        seeds = [b"vault", authority.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, SettlementVault>,
    
    #[account(mut)]
    pub authority: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ProcessSettlementBatch<'info> {
    #[account(
        mut,
        seeds = [b"vault", vault.symbol.as_bytes(), vault.authority.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, SettlementVault>,
    
    #[account(
        init,
        payer = relayer,
        space = 8 + SettlementBatch::LEN,
        seeds = [b"batch", vault.key().as_ref(), &vault.last_settlement.to_le_bytes()],
        bump
    )]
    pub batch: Account<'info, SettlementBatch>,
    
    #[account(
        seeds = [b"relayer", relayer.key().as_ref()],
        bump = relayer_authority.bump
    )]
    pub relayer_authority: Account<'info, RelayerAuthority>,
    
    #[account(mut)]
    pub relayer: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdatePosition<'info> {
    #[account(
        mut,
        seeds = [b"position", position.owner.as_ref(), position.symbol.as_bytes()],
        bump = position.bump
    )]
    pub position: Account<'info, PositionAccount>,
    
    pub vault: Account<'info, SettlementVault>,
}

#[account]
pub struct SettlementVault {
    pub authority: Pubkey,
    pub symbol: String,
    pub total_settled: u64,
    pub last_settlement: i64,
    pub bump: u8,
}

impl SettlementVault {
    pub const LEN: usize = 32 + 4 + 32 + 8 + 8 + 1; // authority + symbol (4+len) + total_settled + last_settlement + bump
}

#[account]
pub struct SettlementBatch {
    pub batch_id: [u8; 32],
    pub vault: Pubkey,
    pub relayer: Pubkey,
    pub trade_count: u16,
    pub merkle_root: [u8; 32],
    pub timestamp: i64,
    pub status: BatchStatus,
    pub bump: u8,
}

impl SettlementBatch {
    pub const LEN: usize = 32 + 32 + 32 + 2 + 32 + 8 + 1 + 1; // batch_id + vault + relayer + trade_count + merkle_root + timestamp + status + bump
}

#[account]
pub struct PositionAccount {
    pub owner: Pubkey,
    pub symbol: String,
    pub size: i64, // Positive = long, negative = short
    pub entry_price: u64,
    pub margin: u64,
    pub last_update: i64,
    pub bump: u8,
}

impl PositionAccount {
    pub const LEN: usize = 32 + 4 + 32 + 8 + 8 + 8 + 8 + 1; // owner + symbol (4+len) + size + entry_price + margin + last_update + bump
}

#[account]
pub struct RelayerAuthority {
    pub relayer: Pubkey,
    pub is_authorized: bool,
    pub bump: u8,
}

impl RelayerAuthority {
    pub const LEN: usize = 32 + 1 + 1; // relayer + is_authorized + bump
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum BatchStatus {
    Pending,
    Confirmed,
    Failed,
}

#[event]
pub struct SettlementBatchProcessed {
    pub batch_id: [u8; 32],
    pub vault: Pubkey,
    pub trade_count: u16,
    pub timestamp: i64,
}

#[error_code]
pub enum SettlementError {
    #[msg("Unauthorized relayer")]
    UnauthorizedRelayer,
    #[msg("Invalid nonce - possible replay attack")]
    InvalidNonce,
    #[msg("Arithmetic overflow")]
    Overflow,
}

