use anchor_lang::prelude::*;
use anchor_lang::system_program;

use crate::state::*;
use crate::errors::ErrorCode;
use crate::constants::*;

#[derive(Accounts)]
pub struct IncreaseAmount<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(
        mut,
        seeds = [VOTING_ESCROWED_NATIVE_SEED],
        bump = voting_escrowed.bump
    )]
    pub voting_escrowed: Account<'info, VotingEscrowedNativeState>,
    
    #[account(
        mut,
        seeds = [USER_NATIVE_LOCK_SEED, user.key().as_ref(), &user_lock.token_id.to_le_bytes()],
        bump = user_lock.bump,
        constraint = user_lock.owner == user.key() @ ErrorCode::NotOwner
    )]
    pub user_lock: Account<'info, UserNativeLock>,
    
    /// CHECK: This account is used to hold SOL for the staking vault
    #[account(
        mut,
        seeds = [VAULT_AUTHORITY_SEED],
        bump
    )]
    pub vault_authority: AccountInfo<'info>,
    
    pub system_program: Program<'info, System>,
}

pub fn increase_amount(
    ctx: Context<IncreaseAmount>,
    amount: u64,
    crosschain_fees: Vec<u64>,
) -> Result<()> {
    require!(amount > 0, ErrorCode::ZeroAmount);
    
    let clock = Clock::get()?;
    let current_timestamp = clock.unix_timestamp as u64;
    
    let user_lock = &mut ctx.accounts.user_lock;
    let voting_escrowed = &mut ctx.accounts.voting_escrowed;
    
    // Check if lock exists and is not expired
    require!(user_lock.amount > 0, ErrorCode::NoLockFound);
    require!(user_lock.end > current_timestamp, ErrorCode::LockExpired);
    
    // Update lock amount
    user_lock.amount = user_lock.amount
        .checked_add(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    
    // Update supply
    let supply_before = voting_escrowed.supply;
    voting_escrowed.supply = supply_before
        .checked_add(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    
    // Transfer SOL from user to vault
    system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.user.to_account_info(),
                to: ctx.accounts.vault_authority.to_account_info(),
            },
        ),
        amount,
    )?;
    
    // Emit events
    emit!(Deposit {
        chain_id: voting_escrowed.chain_id,
        provider: ctx.accounts.user.key(),
        token_id: user_lock.token_id,
        deposit_type: DepositType::IncreaseLockAmount,
        value: amount,
        locktime: user_lock.end,
        ts: current_timestamp,
    });
    
    emit!(Supply {
        prev_supply: supply_before,
        supply: voting_escrowed.supply,
    });
    
    Ok(())
}