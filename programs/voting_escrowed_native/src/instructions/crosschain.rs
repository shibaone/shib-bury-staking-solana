// Native crosschain message handling
use anchor_lang::prelude::*;
use crate::state::*;

#[derive(Accounts)]
pub struct ReceiveRemoteCreateLock<'info> {
    pub authority: Signer<'info>,
    #[account(mut)]
    pub voting_escrowed: Account<'info, VotingEscrowedNativeState>,
    #[account(mut)]
    pub user_lock: Account<'info, UserNativeLock>,
}

#[derive(Accounts)]
pub struct ReceiveRemoteIncreaseAmount<'info> {
    pub authority: Signer<'info>,
    #[account(mut)]
    pub voting_escrowed: Account<'info, VotingEscrowedNativeState>,
    #[account(mut)]
    pub user_lock: Account<'info, UserNativeLock>,
}

#[derive(Accounts)]
pub struct ReceiveRemoteIncreaseUnlockTime<'info> {
    pub authority: Signer<'info>,
    pub voting_escrowed: Account<'info, VotingEscrowedNativeState>,
    #[account(mut)]
    pub user_lock: Account<'info, UserNativeLock>,
}

#[derive(Accounts)]
pub struct ReceiveRemoteWithdraw<'info> {
    pub authority: Signer<'info>,
    #[account(mut)]
    pub voting_escrowed: Account<'info, VotingEscrowedNativeState>,
    #[account(mut)]
    pub user_lock: Account<'info, UserNativeLock>,
}

pub fn receive_remote_create_lock(
    _ctx: Context<ReceiveRemoteCreateLock>,
    _amount: u64,
    _lock_duration: u64,
    _owner: Pubkey,
    _token_id: u64,
    _chain_id: u64,
    _timestamp: u64,
) -> Result<()> {
    Ok(())
}

pub fn receive_remote_increase_amount(
    _ctx: Context<ReceiveRemoteIncreaseAmount>,
    _amount: u64,
    _token_id: u64,
    _chain_id: u64,
    _timestamp: u64,
) -> Result<()> {
    Ok(())
}

pub fn receive_remote_increase_unlock_time(
    _ctx: Context<ReceiveRemoteIncreaseUnlockTime>,
    _lock_duration: u64,
    _token_id: u64,
    _chain_id: u64,
    _timestamp: u64,
) -> Result<()> {
    Ok(())
}

pub fn receive_remote_withdraw(
    _ctx: Context<ReceiveRemoteWithdraw>,
    _token_id: u64,
    _chain_id: u64,
    _sender: Pubkey,
    _timestamp: u64,
) -> Result<()> {
    Ok(())
}