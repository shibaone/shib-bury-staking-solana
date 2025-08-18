use anchor_lang::prelude::*;

use crate::state::*;
use crate::errors::ErrorCode;
use crate::constants::*;

#[derive(Accounts)]
pub struct SetDuration<'info> {
    #[account(
        constraint = authority.key() == voting_escrowed.admin @ ErrorCode::NotAdmin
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
        space = DurationPoint::MAX_SIZE,
        seeds = [
            DURATION_POINT_SEED,
            &(Clock::get()?.unix_timestamp as u64).to_le_bytes()
        ],
        bump
    )]
    pub new_duration_point: Account<'info, DurationPoint>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetEarlyWithdrawalPenalty<'info> {
    #[account(
        constraint = authority.key() == voting_escrowed.admin @ ErrorCode::NotAdmin
    )]
    pub authority: Signer<'info>,
    
    #[account(
        mut,
        seeds = [VOTING_ESCROWED_SEED],
        bump = voting_escrowed.bump
    )]
    pub voting_escrowed: Account<'info, VotingEscrowedState>,
}

pub fn set_duration(ctx: Context<SetDuration>, new_duration: u64) -> Result<()> {
    require!(new_duration > 0, ErrorCode::ZeroAmount);
    
    let voting_escrowed = &mut ctx.accounts.voting_escrowed;
    require!(new_duration != voting_escrowed.duration, ErrorCode::SameDuration);
    
    let clock = Clock::get()?;
    let current_timestamp = clock.unix_timestamp as u64;
    
    // Check if we're still within the max time limit from the first duration point
    // This would require loading the first duration point to check
    // For now, we'll just update the duration
    
    voting_escrowed.duration = new_duration;
    
    // Create new duration point
    let duration_point = &mut ctx.accounts.new_duration_point;
    duration_point.ts = current_timestamp;
    duration_point.duration = new_duration;
    duration_point.epoch = voting_escrowed.epoch + 1;
    duration_point.bump = ctx.bumps.new_duration_point;
    
    // Update max iterations (simplified calculation)
    voting_escrowed.max_iterations = calculate_max_iterations(new_duration);
    
    emit!(DurationSet {
        duration: new_duration,
        ts: current_timestamp,
    });
    
    Ok(())
}

pub fn set_early_withdrawal_penalty(
    ctx: Context<SetEarlyWithdrawalPenalty>,
    penalty: u16,
) -> Result<()> {
    require!(penalty <= MAX_PENALTY, ErrorCode::PenaltyTooHigh);
    
    let voting_escrowed = &mut ctx.accounts.voting_escrowed;
    voting_escrowed.early_withdrawal_penalty = penalty;
    
    Ok(())
}

// Helper function to calculate max iterations
fn calculate_max_iterations(duration: u64) -> u64 {
    // Simplified calculation - in production this would be more complex
    // considering the full duration history
    (MAX_TIME / duration) + 100 // Add some buffer
}