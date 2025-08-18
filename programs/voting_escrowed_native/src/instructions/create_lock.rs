use anchor_lang::prelude::*;
use anchor_lang::system_program;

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
        seeds = [VOTING_ESCROWED_NATIVE_SEED],
        bump = voting_escrowed.bump
    )]
    pub voting_escrowed: Account<'info, VotingEscrowedNativeState>,
    
    #[account(
        init,
        payer = user,
        space = UserNativeLock::MAX_SIZE,
        seeds = [
            USER_NATIVE_LOCK_SEED,
            user.key().as_ref(),
            &(voting_escrowed.token_id_counter + 1).to_le_bytes()
        ],
        bump
    )]
    pub user_lock: Account<'info, UserNativeLock>,
    
    #[account(
        init,
        payer = user,
        space = UserNativePoint::MAX_SIZE,
        seeds = [
            USER_NATIVE_POINT_SEED,
            user.key().as_ref(),
            &(voting_escrowed.token_id_counter + 1).to_le_bytes(),
            &1u64.to_le_bytes() // epoch 1
        ],
        bump
    )]
    pub user_point: Account<'info, UserNativePoint>,
    
    #[account(
        mut,
        seeds = [GLOBAL_NATIVE_POINT_SEED, &voting_escrowed.epoch.to_le_bytes()],
        bump
    )]
    pub current_global_point: Account<'info, GlobalNativePoint>,
    
    /// CHECK: This account is used to hold SOL for the staking vault
    #[account(
        mut,
        seeds = [VAULT_AUTHORITY_SEED],
        bump
    )]
    pub vault_authority: AccountInfo<'info>,
    
    pub system_program: Program<'info, System>,
}

pub fn create_lock(
    ctx: Context<CreateLock>,
    amount: u64,
    lock_duration: u64,
    crosschain_fees: Vec<u64>,
) -> Result<()> {
    require!(amount >= MIN_LOCK_AMOUNT, ErrorCode::ZeroAmount);
    
    let clock = Clock::get()?;
    let current_timestamp = clock.unix_timestamp as u64;
    
    let voting_escrowed = &mut ctx.accounts.voting_escrowed;
    
    // Calculate unlock time rounded down to duration
    let unlock_time = ((current_timestamp + lock_duration) / voting_escrowed.duration) * voting_escrowed.duration;
    
    require!(unlock_time > current_timestamp, ErrorCode::LockDurationNotInFuture);
    require!(unlock_time <= current_timestamp + MAX_TIME, ErrorCode::LockDurationTooLong);
    
    // Calculate total crosschain fees
    let total_crosschain_fees: u64 = crosschain_fees.iter().sum();
    
    // Verify that the user sent enough SOL (staking amount + crosschain fees)
    let required_lamports = amount + total_crosschain_fees;
    require!(
        ctx.accounts.user.to_account_info().lamports() >= required_lamports,
        ErrorCode::InsufficientBalance
    );
    
    // Increment token ID counter
    voting_escrowed.token_id_counter += 1;
    let token_id = voting_escrowed.token_id_counter;
    
    // Initialize user lock
    let user_lock = &mut ctx.accounts.user_lock;
    user_lock.owner = ctx.accounts.user.key();
    user_lock.token_id = token_id;
    user_lock.amount = amount;
    user_lock.end = unlock_time;
    user_lock.chain_id = voting_escrowed.chain_id;
    user_lock.created_at = current_timestamp;
    user_lock.bump = ctx.bumps.user_lock;
    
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
    
    // Create checkpoint for this lock
    checkpoint_user(
        &mut ctx.accounts.user_point,
        &ctx.accounts.user_lock,
        token_id,
        current_timestamp,
        ctx.bumps.user_point,
    )?;
    
    // Update global checkpoint (simplified)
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
    user_point: &mut UserNativePoint,
    user_lock: &UserNativeLock,
    token_id: u64,
    timestamp: u64,
    bump: u8,
) -> Result<()> {
    let clock = Clock::get()?;
    
    // Calculate slope and bias
    let slope = user_lock.amount as i64 / I_MAX_TIME;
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
    global_point: &mut GlobalNativePoint,
    voting_escrowed: &VotingEscrowedNativeState,
    timestamp: u64,
) -> Result<()> {
    let clock = Clock::get()?;
    
    // This is a simplified version - in production, you'd need more complex logic
    // to handle the global point history and epoch management
    global_point.ts = timestamp;
    global_point.blk = clock.slot;
    
    Ok(())
}