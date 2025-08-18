use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::state::*;
use crate::errors::ErrorCode;
use crate::constants::*;

#[derive(Accounts)]
#[instruction(amount: u64)]
pub struct IncreaseAmount<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(
        mut,
        seeds = [VOTING_ESCROWED_SEED],
        bump = voting_escrowed.bump
    )]
    pub voting_escrowed: Account<'info, VotingEscrowedState>,
    
    #[account(
        mut,
        seeds = [USER_LOCK_SEED, user.key().as_ref(), &user_lock.token_id.to_le_bytes()],
        bump = user_lock.bump,
        constraint = user_lock.owner == user.key() @ ErrorCode::NotOwner
    )]
    pub user_lock: Account<'info, UserLock>,
    
    #[account(
        mut,
        constraint = user_token_account.mint == voting_escrowed.token_mint,
        constraint = user_token_account.owner == user.key(),
    )]
    pub user_token_account: Account<'info, TokenAccount>,
    
    #[account(
        mut,
        constraint = vault_token_account.mint == voting_escrowed.token_mint,
    )]
    pub vault_token_account: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>,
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
    let old_amount = user_lock.amount;
    user_lock.amount = user_lock.amount
        .checked_add(amount as i64)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    
    // Update supply
    let supply_before = voting_escrowed.supply;
    voting_escrowed.supply = supply_before
        .checked_add(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    
    // Transfer tokens from user to vault
    let transfer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.user_token_account.to_account_info(),
            to: ctx.accounts.vault_token_account.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        },
    );
    token::transfer(transfer_ctx, amount)?;
    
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