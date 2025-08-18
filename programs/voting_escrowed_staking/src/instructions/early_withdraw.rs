use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::state::*;
use crate::errors::ErrorCode;
use crate::constants::*;

#[derive(Accounts)]
pub struct EarlyWithdraw<'info> {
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
        seeds = [USER_LOCK_SEED, user.key().as_ref(), &user_lock.token_id.to_le_bytes()],
        bump = user_lock.bump,
        constraint = user_lock.owner == user.key() @ ErrorCode::NotOwner,
        close = user
    )]
    pub user_lock: Account<'info, UserLock>,
    
    #[account(
        mut,
        constraint = user_token_account.mint == voting_escrowed.token_mint,
        constraint = user_token_account.owner == user.key(),
    )]
    pub user_token_account: Account<'info, TokenAccount>,
    
    #[account(
        mut,
        constraint = fee_token_account.mint == voting_escrowed.token_mint,
    )]
    pub fee_token_account: Account<'info, TokenAccount>,
    
    #[account(
        mut,
        constraint = vault_token_account.mint == voting_escrowed.token_mint,
    )]
    pub vault_token_account: Account<'info, TokenAccount>,
    
    #[account(
        seeds = [b"vault_authority"],
        bump
    )]
    pub vault_authority: SystemAccount<'info>,
    
    pub token_program: Program<'info, Token>,
}

pub fn early_withdraw(
    ctx: Context<EarlyWithdraw>,
    crosschain_fees: Vec<u64>,
) -> Result<()> {
    let clock = Clock::get()?;
    let current_timestamp = clock.unix_timestamp as u64;
    
    let user_lock = &ctx.accounts.user_lock;
    let voting_escrowed = &mut ctx.accounts.voting_escrowed;
    
    let total_amount = user_lock.amount as u64;
    
    // Calculate penalty
    let penalty = (total_amount as u128 * voting_escrowed.early_withdrawal_penalty as u128) / 10000u128;
    let penalty = penalty as u64;
    let withdraw_amount = total_amount
        .checked_sub(penalty)
        .ok_or(ErrorCode::ArithmeticUnderflow)?;
    
    // Update supply
    let supply_before = voting_escrowed.supply;
    voting_escrowed.supply = supply_before
        .checked_sub(total_amount)
        .ok_or(ErrorCode::ArithmeticUnderflow)?;
    
    // Transfer tokens from vault to user (minus penalty)
    let vault_authority_seeds = &[
        b"vault_authority",
        &[ctx.bumps.vault_authority]
    ];
    let signer_seeds = &[&vault_authority_seeds[..]];
    
    if withdraw_amount > 0 {
        let transfer_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault_token_account.to_account_info(),
                to: ctx.accounts.user_token_account.to_account_info(),
                authority: ctx.accounts.vault_authority.to_account_info(),
            },
            signer_seeds,
        );
        token::transfer(transfer_ctx, withdraw_amount)?;
    }
    
    // Transfer penalty to fee recipient
    if penalty > 0 {
        let fee_transfer_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault_token_account.to_account_info(),
                to: ctx.accounts.fee_token_account.to_account_info(),
                authority: ctx.accounts.vault_authority.to_account_info(),
            },
            signer_seeds,
        );
        token::transfer(fee_transfer_ctx, penalty)?;
    }
    
    // Emit events
    emit!(Transfer {
        from: ctx.accounts.user.key(),
        to: Pubkey::default(),
        token_id: user_lock.token_id,
    });
    
    emit!(Withdraw {
        chain_id: voting_escrowed.chain_id,
        provider: ctx.accounts.user.key(),
        token_id: user_lock.token_id,
        value: total_amount,
        ts: current_timestamp,
    });
    
    emit!(Supply {
        prev_supply: supply_before,
        supply: voting_escrowed.supply,
    });
    
    Ok(())
}