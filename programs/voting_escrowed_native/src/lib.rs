use anchor_lang::prelude::*;
use anchor_lang::system_program;

declare_id!("3cs368s6HboYbv3h4u8PDoLZG7mKJK14azJF7azJc3ZW");

pub mod state;
pub mod instructions;
pub mod errors;
pub mod constants;

use state::*;
use instructions::*;
use errors::*;
use constants::*;

#[program]
pub mod voting_escrowed_native {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        chain_id: u64,
        supported_chains: Vec<u64>,
        duration: u64,
        early_withdrawal_penalty: u16,
    ) -> Result<()> {
        instructions::initialize(ctx, chain_id, supported_chains, duration, early_withdrawal_penalty)
    }

    pub fn create_lock(
        ctx: Context<CreateLock>,
        amount: u64,
        lock_duration: u64,
        crosschain_fees: Vec<u64>,
    ) -> Result<()> {
        instructions::create_lock(ctx, amount, lock_duration, crosschain_fees)
    }

    pub fn increase_amount(
        ctx: Context<IncreaseAmount>,
        amount: u64,
        crosschain_fees: Vec<u64>,
    ) -> Result<()> {
        instructions::increase_amount(ctx, amount, crosschain_fees)
    }

    pub fn increase_unlock_time(
        ctx: Context<IncreaseUnlockTime>,
        lock_duration: u64,
        crosschain_fees: Vec<u64>,
    ) -> Result<()> {
        instructions::increase_unlock_time(ctx, lock_duration, crosschain_fees)
    }

    pub fn withdraw(
        ctx: Context<Withdraw>,
        crosschain_fees: Vec<u64>,
    ) -> Result<()> {
        instructions::withdraw(ctx, crosschain_fees)
    }

    pub fn early_withdraw(
        ctx: Context<EarlyWithdraw>,
        crosschain_fees: Vec<u64>,
    ) -> Result<()> {
        instructions::early_withdraw(ctx, crosschain_fees)
    }

    pub fn checkpoint(ctx: Context<Checkpoint>) -> Result<()> {
        instructions::checkpoint(ctx)
    }

    pub fn delegate_votes(ctx: Context<DelegateVotes>, delegate: Pubkey) -> Result<()> {
        instructions::delegate_votes(ctx, delegate)
    }

    pub fn set_duration(ctx: Context<SetDuration>, new_duration: u64) -> Result<()> {
        instructions::set_duration(ctx, new_duration)
    }

    pub fn set_early_withdrawal_penalty(
        ctx: Context<SetEarlyWithdrawalPenalty>,
        penalty: u16,
    ) -> Result<()> {
        instructions::set_early_withdrawal_penalty(ctx, penalty)
    }

    // Native-specific crosschain functions
    pub fn receive_remote_create_lock(
        ctx: Context<ReceiveRemoteCreateLock>,
        amount: u64,
        lock_duration: u64,
        owner: Pubkey,
        token_id: u64,
        chain_id: u64,
        timestamp: u64,
    ) -> Result<()> {
        instructions::receive_remote_create_lock(
            ctx,
            amount,
            lock_duration,
            owner,
            token_id,
            chain_id,
            timestamp,
        )
    }

    pub fn receive_remote_increase_amount(
        ctx: Context<ReceiveRemoteIncreaseAmount>,
        amount: u64,
        token_id: u64,
        chain_id: u64,
        timestamp: u64,
    ) -> Result<()> {
        instructions::receive_remote_increase_amount(ctx, amount, token_id, chain_id, timestamp)
    }

    pub fn receive_remote_increase_unlock_time(
        ctx: Context<ReceiveRemoteIncreaseUnlockTime>,
        lock_duration: u64,
        token_id: u64,
        chain_id: u64,
        timestamp: u64,
    ) -> Result<()> {
        instructions::receive_remote_increase_unlock_time(
            ctx,
            lock_duration,
            token_id,
            chain_id,
            timestamp,
        )
    }

    pub fn receive_remote_withdraw(
        ctx: Context<ReceiveRemoteWithdraw>,
        token_id: u64,
        chain_id: u64,
        sender: Pubkey,
        timestamp: u64,
    ) -> Result<()> {
        instructions::receive_remote_withdraw(ctx, token_id, chain_id, sender, timestamp)
    }
}