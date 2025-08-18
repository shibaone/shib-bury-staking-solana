use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer, Mint};

use crate::state::*;
use crate::errors::ErrorCode;
use crate::constants::*;

#[derive(Accounts)]
#[instruction(amount: u64, lock_duration: u64)]
pub struct CreateLock<'info> {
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
        constraint = user_token_account.mint == voting_escrowed.token_mint,
        constraint = user_token_account.owner == user.key(),
    )]
    pub user_token_account: Account<'info, TokenAccount>,
    
    #[account(
        mut,
        constraint = vault_token_account.mint == voting_escrowed.token_mint,
    )]
    pub vault_token_account: Account<'info, TokenAccount>,
    
    #[account(
        init,
        payer = user,
        space = UserLock::MAX_SIZE,
        seeds = [
            USER_LOCK_SEED,
            user.key().as_ref(),
            &(voting_escrowed.token_id_counter + 1).to_le_bytes()
        ],
        bump
    )]
    pub user_lock: Account<'info, UserLock>,
    
    #[account(
        init,
        payer = user,
        space = UserPoint::MAX_SIZE,
        seeds = [
            USER_POINT_SEED,
            user.key().as_ref(),
            &(voting_escrowed.token_id_counter + 1).to_le_bytes(),
            &1u64.to_le_bytes() // epoch 1
        ],
        bump
    )]
    pub user_point: Account<'info, UserPoint>,
    
    #[account(
        mut,
        seeds = [GLOBAL_POINT_SEED, &voting_escrowed.epoch.to_le_bytes()],
        bump
    )]
    pub current_global_point: Account<'info, GlobalPoint>,
    
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn create_lock(
    ctx: Context<CreateLock>,
    amount: u64,
    lock_duration: u64,
    crosschain_fees: Vec<u64>,
) -> Result<()> {
    require!(amount > 0, ErrorCode::ZeroAmount);
    
    let clock = Clock::get()?;
    let current_timestamp = clock.unix_timestamp as u64;
    
    let voting_escrowed = &mut ctx.accounts.voting_escrowed;
    
    // Check if user already has a lock
    // In Solana, we can use PDA existence as a check
    
    // Calculate unlock time rounded down to duration
    let unlock_time = ((current_timestamp + lock_duration) / voting_escrowed.duration) * voting_escrowed.duration;
    
    require!(unlock_time > current_timestamp, ErrorCode::LockDurationNotInFuture);
    require!(unlock_time <= current_timestamp + MAX_TIME, ErrorCode::LockDurationTooLong);
    
    // Increment token ID counter
    voting_escrowed.token_id_counter += 1;
    let token_id = voting_escrowed.token_id_counter;
    
    // Initialize user lock
    let user_lock = &mut ctx.accounts.user_lock;
    user_lock.owner = ctx.accounts.user.key();
    user_lock.token_id = token_id;
    user_lock.amount = amount as i64;
    user_lock.end = unlock_time;
    user_lock.chain_id = voting_escrowed.chain_id;
    user_lock.created_at = current_timestamp;
    user_lock.bump = ctx.bumps.user_lock;
    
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
    
    // Create checkpoint for this lock
    checkpoint_user(
        &mut ctx.accounts.user_point,
        &ctx.accounts.user_lock,
        token_id,
        current_timestamp,
        ctx.bumps.user_point,
    )?;
    
    // Update global checkpoint
    update_global_checkpoint(
        &mut ctx.accounts.current_global_point,
        voting_escrowed,
        current_timestamp,
    )?;
    
    // Emit events
    emit!(Transfer {
        from: Pubkey::default(),
        to: ctx.accounts.user.key(),
        token_id,
    });
    
    emit!(Deposit {
        chain_id: voting_escrowed.chain_id,
        provider: ctx.accounts.user.key(),
        token_id,
        deposit_type: DepositType::CreateLockType,
        value: amount,
        locktime: unlock_time,
        ts: current_timestamp,
    });
    
    emit!(Supply {
        prev_supply: supply_before,
        supply: voting_escrowed.supply,
    });
    
    Ok(())
}

fn checkpoint_user(
    user_point: &mut UserPoint,
    user_lock: &UserLock,
    token_id: u64,
    timestamp: u64,
    bump: u8,
) -> Result<()> {
    let clock = Clock::get()?;
    
    // Calculate slope and bias
    let slope = user_lock.amount / I_MAX_TIME;
    let bias = slope * (user_lock.end as i64 - timestamp as i64);
    
    user_point.owner = user_lock.owner;
    user_point.token_id = token_id;
    user_point.bias = bias.max(0);
    user_point.slope = slope;
    user_point.ts = timestamp;
    user_point.blk = clock.slot;
    user_point.epoch = 1; // First epoch for this user
    user_point.bump = bump;
    
    Ok(())
}

fn update_global_checkpoint(
    global_point: &mut GlobalPoint,
    voting_escrowed: &VotingEscrowedState,
    timestamp: u64,
) -> Result<()> {
    let clock = Clock::get()?;
    
    // This is a simplified version - in production, you'd need more complex logic
    // to handle the global point history and epoch management
    global_point.ts = timestamp;
    global_point.blk = clock.slot;
    
    Ok(())
}