use anchor_lang::prelude::*;

use crate::state::*;
use crate::errors::ErrorCode;
use crate::constants::*;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    
    #[account(
        init,
        payer = authority,
        space = VotingEscrowedNativeState::MAX_SIZE,
        seeds = [VOTING_ESCROWED_NATIVE_SEED],
        bump
    )]
    pub voting_escrowed: Account<'info, VotingEscrowedNativeState>,
    
    #[account(
        init,
        payer = authority,
        space = GlobalNativePoint::MAX_SIZE,
        seeds = [GLOBAL_NATIVE_POINT_SEED, &0u64.to_le_bytes()],
        bump
    )]
    pub initial_global_point: Account<'info, GlobalNativePoint>,
    
    #[account(
        init,
        payer = authority,
        space = DurationNativePoint::MAX_SIZE,
        seeds = [DURATION_NATIVE_POINT_SEED, &0u64.to_le_bytes()],
        bump
    )]
    pub initial_duration_point: Account<'info, DurationNativePoint>,
    
    /// CHECK: This account is used to hold SOL for the staking vault
    #[account(
        init,
        payer = authority,
        space = 0,
        seeds = [VAULT_AUTHORITY_SEED],
        bump
    )]
    pub vault_authority: AccountInfo<'info>,
    
    pub system_program: Program<'info, System>,
}

pub fn initialize(
    ctx: Context<Initialize>,
    chain_id: u64,
    supported_chains: Vec<u64>,
    duration: u64,
    early_withdrawal_penalty: u16,
) -> Result<()> {
    require!(early_withdrawal_penalty <= MAX_PENALTY, ErrorCode::PenaltyTooHigh);
    require!(duration > 0, ErrorCode::ZeroAmount);
    
    let clock = Clock::get()?;
    let current_timestamp = clock.unix_timestamp as u64;
    let current_slot = clock.slot;
    
    let voting_escrowed = &mut ctx.accounts.voting_escrowed;
    voting_escrowed.authority = ctx.accounts.authority.key();
    voting_escrowed.chain_id = chain_id;
    voting_escrowed.crosschain_handler = None;
    voting_escrowed.logic_processor = None;
    voting_escrowed.admin = ctx.accounts.authority.key();
    voting_escrowed.supported_chains = supported_chains;
    voting_escrowed.early_withdrawal_penalty = early_withdrawal_penalty;
    voting_escrowed.fee_recipient = ctx.accounts.authority.key();
    
    // Set metadata for native SOL staking
    voting_escrowed.name = NAME.to_string();
    voting_escrowed.symbol = SYMBOL.to_string();
    voting_escrowed.version = VERSION.to_string();
    voting_escrowed.decimals = DECIMALS;
    
    // Initialize state variables
    voting_escrowed.epoch = 0;
    voting_escrowed.supply = 0;
    voting_escrowed.token_id_counter = 0;
    voting_escrowed.duration = duration;
    voting_escrowed.max_iterations = 1000; // Will be calculated properly
    voting_escrowed.max_time = MAX_TIME;
    voting_escrowed.bump = ctx.bumps.voting_escrowed;
    
    // Initialize global point history
    let global_point = &mut ctx.accounts.initial_global_point;
    global_point.bias = 0;
    global_point.slope = 0;
    global_point.ts = current_timestamp;
    global_point.blk = current_slot;
    global_point.epoch = 0;
    global_point.bump = ctx.bumps.initial_global_point;
    
    // Initialize duration point history
    let duration_point = &mut ctx.accounts.initial_duration_point;
    duration_point.ts = current_timestamp;
    duration_point.duration = duration;
    duration_point.epoch = 0;
    duration_point.bump = ctx.bumps.initial_duration_point;
    
    emit!(DurationSet {
        duration,
        ts: current_timestamp,
    });
    
    // Emit mock Transfer events for NFT initialization
    emit!(Transfer {
        from: Pubkey::default(),
        to: voting_escrowed.key(),
        token_id: 0,
    });
    
    emit!(Transfer {
        from: voting_escrowed.key(),
        to: Pubkey::default(),
        token_id: 0,
    });
    
    Ok(())
}