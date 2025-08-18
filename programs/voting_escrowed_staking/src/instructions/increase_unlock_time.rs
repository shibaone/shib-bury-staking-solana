use anchor_lang::prelude::*;

use crate::state::*;
use crate::errors::ErrorCode;
use crate::constants::*;

#[derive(Accounts)]
#[instruction(lock_duration: u64)]
pub struct IncreaseUnlockTime<'info> {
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
}

pub fn increase_unlock_time(
    ctx: Context<IncreaseUnlockTime>,
    lock_duration: u64,
    crosschain_fees: Vec<u64>,
) -> Result<()> {
    let clock = Clock::get()?;
    let current_timestamp = clock.unix_timestamp as u64;
    
    let user_lock = &mut ctx.accounts.user_lock;
    let voting_escrowed = &ctx.accounts.voting_escrowed;
    
    // Check if lock exists and is not expired
    require!(user_lock.amount > 0, ErrorCode::NoLockFound);
    require!(user_lock.end > current_timestamp, ErrorCode::LockExpired);
    
    // Calculate new unlock time
    let new_unlock_time = ((current_timestamp + lock_duration) / voting_escrowed.duration) * voting_escrowed.duration;
    
    require!(new_unlock_time > user_lock.end, ErrorCode::LockDurationNotInFuture);
    require!(new_unlock_time <= current_timestamp + MAX_TIME, ErrorCode::LockDurationTooLong);
    
    // Update lock end time
    user_lock.end = new_unlock_time;
    
    // Emit event
    emit!(Deposit {
        chain_id: voting_escrowed.chain_id,
        provider: ctx.accounts.user.key(),
        token_id: user_lock.token_id,
        deposit_type: DepositType::IncreaseUnlockTime,
        value: 0,
        locktime: new_unlock_time,
        ts: current_timestamp,
    });
    
    Ok(())
}