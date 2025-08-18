use anchor_lang::prelude::*;

use crate::state::*;
use crate::errors::ErrorCode;
use crate::constants::*;

#[derive(Accounts)]
#[instruction(delegate: Pubkey)]
pub struct DelegateVotes<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(
        seeds = [VOTING_ESCROWED_SEED],
        bump = voting_escrowed.bump
    )]
    pub voting_escrowed: Account<'info, VotingEscrowedState>,
    
    #[account(
        init_if_needed,
        payer = user,
        space = DelegateRecord::MAX_SIZE,
        seeds = [DELEGATE_RECORD_SEED, user.key().as_ref()],
        bump
    )]
    pub delegate_record: Account<'info, DelegateRecord>,
    
    #[account(
        init,
        payer = user,
        space = DelegateCheckpoint::MAX_SIZE,
        seeds = [
            DELEGATE_CHECKPOINT_SEED,
            delegate.as_ref(),
            &Clock::get()?.unix_timestamp.to_le_bytes()
        ],
        bump
    )]
    pub new_delegate_checkpoint: Account<'info, DelegateCheckpoint>,
    
    pub system_program: Program<'info, System>,
}

pub fn delegate_votes(ctx: Context<DelegateVotes>, delegate: Pubkey) -> Result<()> {
    let clock = Clock::get()?;
    let current_timestamp = clock.unix_timestamp as u64;
    
    let delegate_record = &mut ctx.accounts.delegate_record;
    let old_delegate = delegate_record.delegate;
    
    // Update delegate record
    delegate_record.user = ctx.accounts.user.key();
    delegate_record.delegate = delegate;
    delegate_record.checkpoint_count += 1;
    delegate_record.bump = ctx.bumps.delegate_record;
    
    // Create new checkpoint for the delegate
    let new_checkpoint = &mut ctx.accounts.new_delegate_checkpoint;
    new_checkpoint.delegate = delegate;
    new_checkpoint.token_ids = vec![]; // Will be populated with user's token IDs
    new_checkpoint.timestamp = current_timestamp;
    new_checkpoint.epoch = delegate_record.checkpoint_count;
    new_checkpoint.bump = ctx.bumps.new_delegate_checkpoint;
    
    // Emit delegation change event
    emit!(ChangedDelegate {
        delegator: ctx.accounts.user.key(),
        from_delegate: old_delegate,
        to_delegate: delegate,
    });
    
    Ok(())
}