use anchor_lang::prelude::*;

use crate::state::*;
use crate::constants::*;

#[derive(Accounts)]
pub struct Checkpoint<'info> {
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
        seeds = [GLOBAL_POINT_SEED, &voting_escrowed.epoch.to_le_bytes()],
        bump
    )]
    pub current_global_point: Account<'info, GlobalPoint>,
}

pub fn checkpoint(ctx: Context<Checkpoint>) -> Result<()> {
    let clock = Clock::get()?;
    let current_timestamp = clock.unix_timestamp as u64;
    
    let voting_escrowed = &ctx.accounts.voting_escrowed;
    let global_point = &mut ctx.accounts.current_global_point;
    
    // Update global point with current timestamp and block
    // This is a simplified checkpoint - in production, you would need
    // more complex logic to handle epoch transitions and slope changes
    global_point.ts = current_timestamp;
    global_point.blk = clock.slot;
    
    Ok(())
}