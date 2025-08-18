use anchor_lang::prelude::*;

use crate::state::*;
use crate::errors::ErrorCode;
use crate::constants::*;

#[derive(Accounts)]
pub struct ReceiveRemoteCreateLock<'info> {
    #[account(
        constraint = authority.key() == voting_escrowed.logic_processor.unwrap() @ ErrorCode::NotLogicProcessor
    )]
    pub authority: Signer<'info>,
    
    #[account(
        mut,
        seeds = [VOTING_ESCROWED_SEED],
        bump = voting_escrowed.bump
    )]
    pub voting_escrowed: Account<'info, VotingEscrowedState>,
    
    #[account(
        init,
        payer = authority,
        space = UserLock::MAX_SIZE,
        seeds = [
            USER_LOCK_SEED,
            owner.as_ref(),
            &(voting_escrowed.token_id_counter + 1).to_le_bytes()
        ],
        bump
    )]
    pub user_lock: Account<'info, UserLock>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ReceiveRemoteIncreaseAmount<'info> {
    #[account(
        constraint = authority.key() == voting_escrowed.logic_processor.unwrap() @ ErrorCode::NotLogicProcessor
    )]
    pub authority: Signer<'info>,
    
    #[account(
        mut,
        seeds = [VOTING_ESCROWED_SEED],
        bump = voting_escrowed.bump
    )]
    pub voting_escrowed: Account<'info, VotingEscrowedState>,
    
    #[account(mut)]
    pub user_lock: Account<'info, UserLock>,
}

#[derive(Accounts)]
pub struct ReceiveRemoteIncreaseUnlockTime<'info> {
    #[account(
        constraint = authority.key() == voting_escrowed.logic_processor.unwrap() @ ErrorCode::NotLogicProcessor
    )]
    pub authority: Signer<'info>,
    
    #[account(
        seeds = [VOTING_ESCROWED_SEED],
        bump = voting_escrowed.bump
    )]
    pub voting_escrowed: Account<'info, VotingEscrowedState>,
    
    #[account(mut)]
    pub user_lock: Account<'info, UserLock>,
}

#[derive(Accounts)]
pub struct ReceiveRemoteWithdraw<'info> {
    #[account(
        constraint = authority.key() == voting_escrowed.logic_processor.unwrap() @ ErrorCode::NotLogicProcessor
    )]
    pub authority: Signer<'info>,
    
    #[account(
        mut,
        seeds = [VOTING_ESCROWED_SEED],
        bump = voting_escrowed.bump
    )]
    pub voting_escrowed: Account<'info, VotingEscrowedState>,
    
    #[account(
        mut,
        close = authority
    )]
    pub user_lock: Account<'info, UserLock>,
}

pub fn receive_remote_create_lock(
    ctx: Context<ReceiveRemoteCreateLock>,
    amount: u64,
    lock_duration: u64,
    owner: Pubkey,
    token_id: u64,
    chain_id: u64,
    timestamp: u64,
) -> Result<()> {
    let voting_escrowed = &mut ctx.accounts.voting_escrowed;
    
    // Calculate unlock time
    let unlock_time = ((timestamp + lock_duration) / voting_escrowed.duration) * voting_escrowed.duration;
    
    // Increment token ID counter
    voting_escrowed.token_id_counter += 1;
    let new_token_id = voting_escrowed.token_id_counter;
    
    // Update supply
    let supply_before = voting_escrowed.supply;
    voting_escrowed.supply = supply_before
        .checked_add(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    
    // Initialize user lock
    let user_lock = &mut ctx.accounts.user_lock;
    user_lock.owner = owner;
    user_lock.token_id = new_token_id;
    user_lock.amount = amount as i64;
    user_lock.end = unlock_time;
    user_lock.chain_id = chain_id;
    user_lock.created_at = timestamp;
    user_lock.bump = ctx.bumps.user_lock;
    
    // Emit events
    emit!(Transfer {
        from: Pubkey::default(),
        to: owner,
        token_id: new_token_id,
    });
    
    emit!(Deposit {
        chain_id,
        provider: owner,
        token_id: new_token_id,
        deposit_type: DepositType::CreateLockType,
        value: amount,
        locktime: unlock_time,
        ts: timestamp,
    });
    
    emit!(Supply {
        prev_supply: supply_before,
        supply: voting_escrowed.supply,
    });
    
    Ok(())
}

pub fn receive_remote_increase_amount(
    ctx: Context<ReceiveRemoteIncreaseAmount>,
    amount: u64,
    token_id: u64,
    chain_id: u64,
    timestamp: u64,
) -> Result<()> {
    let voting_escrowed = &mut ctx.accounts.voting_escrowed;
    let user_lock = &mut ctx.accounts.user_lock;
    
    // Update lock amount
    user_lock.amount = user_lock.amount
        .checked_add(amount as i64)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    
    // Update supply
    let supply_before = voting_escrowed.supply;
    voting_escrowed.supply = supply_before
        .checked_add(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    
    // Emit events
    emit!(Deposit {
        chain_id,
        provider: user_lock.owner,
        token_id: user_lock.token_id,
        deposit_type: DepositType::IncreaseLockAmount,
        value: amount,
        locktime: user_lock.end,
        ts: timestamp,
    });
    
    emit!(Supply {
        prev_supply: supply_before,
        supply: voting_escrowed.supply,
    });
    
    Ok(())
}

pub fn receive_remote_increase_unlock_time(
    ctx: Context<ReceiveRemoteIncreaseUnlockTime>,
    lock_duration: u64,
    token_id: u64,
    chain_id: u64,
    timestamp: u64,
) -> Result<()> {
    let voting_escrowed = &ctx.accounts.voting_escrowed;
    let user_lock = &mut ctx.accounts.user_lock;
    
    // Calculate new unlock time
    let new_unlock_time = ((timestamp + lock_duration) / voting_escrowed.duration) * voting_escrowed.duration;
    user_lock.end = new_unlock_time;
    
    // Emit event
    emit!(Deposit {
        chain_id,
        provider: user_lock.owner,
        token_id: user_lock.token_id,
        deposit_type: DepositType::IncreaseUnlockTime,
        value: 0,
        locktime: new_unlock_time,
        ts: timestamp,
    });
    
    Ok(())
}

pub fn receive_remote_withdraw(
    ctx: Context<ReceiveRemoteWithdraw>,
    token_id: u64,
    chain_id: u64,
    sender: Pubkey,
    timestamp: u64,
) -> Result<()> {
    let voting_escrowed = &mut ctx.accounts.voting_escrowed;
    let user_lock = &ctx.accounts.user_lock;
    
    let withdraw_amount = user_lock.amount as u64;
    
    // Update supply
    let supply_before = voting_escrowed.supply;
    voting_escrowed.supply = supply_before
        .checked_sub(withdraw_amount)
        .ok_or(ErrorCode::ArithmeticUnderflow)?;
    
    // Emit events
    emit!(Transfer {
        from: user_lock.owner,
        to: Pubkey::default(),
        token_id: user_lock.token_id,
    });
    
    emit!(Withdraw {
        chain_id,
        provider: user_lock.owner,
        token_id: user_lock.token_id,
        value: withdraw_amount,
        ts: timestamp,
    });
    
    emit!(Supply {
        prev_supply: supply_before,
        supply: voting_escrowed.supply,
    });
    
    Ok(())
}