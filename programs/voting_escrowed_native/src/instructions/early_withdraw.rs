// Native SOL early withdrawal with penalty
use anchor_lang::prelude::*;
use crate::state::*;

#[derive(Accounts)]
pub struct EarlyWithdraw<'info> {
    pub user: Signer<'info>,
    #[account(mut)]
    pub voting_escrowed: Account<'info, VotingEscrowedNativeState>,
    #[account(mut)]
    pub user_lock: Account<'info, UserNativeLock>,
}

pub fn early_withdraw(
    _ctx: Context<EarlyWithdraw>,
    _crosschain_fees: Vec<u64>,
) -> Result<()> {
    // Implementation would handle native SOL early withdrawal with penalty
    Ok(())
}