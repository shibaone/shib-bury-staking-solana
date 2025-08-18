use anchor_lang::prelude::*;

#[account]
pub struct VotingEscrowedNativeState {
    pub authority: Pubkey,
    pub chain_id: u64,
    pub crosschain_handler: Option<Pubkey>,
    pub logic_processor: Option<Pubkey>,
    pub admin: Pubkey,
    pub supported_chains: Vec<u64>,
    pub early_withdrawal_penalty: u16, // in basis points (3000 = 30%)
    pub fee_recipient: Pubkey,
    pub name: String,
    pub symbol: String,
    pub version: String,
    pub decimals: u8,
    pub epoch: u64,
    pub supply: u64, // Total SOL locked
    pub token_id_counter: u64,
    pub duration: u64,
    pub max_iterations: u64,
    pub max_time: u64, // 4 years in seconds
    pub bump: u8,
}

impl VotingEscrowedNativeState {
    pub const MAX_SIZE: usize = 8 + // discriminator
        32 + // authority
        8 + // chain_id
        33 + // crosschain_handler (Option<Pubkey>)
        33 + // logic_processor (Option<Pubkey>)
        32 + // admin
        (4 + 10 * 8) + // supported_chains (max 10 chains)
        2 + // early_withdrawal_penalty
        32 + // fee_recipient
        (4 + 64) + // name (max 64 chars)
        (4 + 32) + // symbol (max 32 chars)
        (4 + 16) + // version (max 16 chars)
        1 + // decimals
        8 + // epoch
        8 + // supply
        8 + // token_id_counter
        8 + // duration
        8 + // max_iterations
        8 + // max_time
        1 + // bump
        100; // padding
}

#[account]
pub struct UserNativeLock {
    pub owner: Pubkey,
    pub token_id: u64,
    pub amount: u64, // SOL amount in lamports
    pub end: u64,
    pub chain_id: u64,
    pub created_at: u64,
    pub bump: u8,
}

impl UserNativeLock {
    pub const MAX_SIZE: usize = 8 + // discriminator
        32 + // owner
        8 + // token_id
        8 + // amount
        8 + // end
        8 + // chain_id
        8 + // created_at
        1 + // bump
        50; // padding
}

#[account]
pub struct UserNativePoint {
    pub owner: Pubkey,
    pub token_id: u64,
    pub bias: i64,
    pub slope: i64,
    pub ts: u64,
    pub blk: u64,
    pub epoch: u64,
    pub bump: u8,
}

impl UserNativePoint {
    pub const MAX_SIZE: usize = 8 + // discriminator
        32 + // owner
        8 + // token_id
        8 + // bias
        8 + // slope
        8 + // ts
        8 + // blk
        8 + // epoch
        1 + // bump
        50; // padding
}

#[account]
pub struct GlobalNativePoint {
    pub bias: i64,
    pub slope: i64,
    pub ts: u64,
    pub blk: u64,
    pub epoch: u64,
    pub bump: u8,
}

impl GlobalNativePoint {
    pub const MAX_SIZE: usize = 8 + // discriminator
        8 + // bias
        8 + // slope
        8 + // ts
        8 + // blk
        8 + // epoch
        1 + // bump
        50; // padding
}

#[account]
pub struct DurationNativePoint {
    pub ts: u64,
    pub duration: u64,
    pub epoch: u64,
    pub bump: u8,
}

impl DurationNativePoint {
    pub const MAX_SIZE: usize = 8 + // discriminator
        8 + // ts
        8 + // duration
        8 + // epoch
        1 + // bump
        50; // padding
}

#[account]
pub struct SlopeNativeChange {
    pub epoch: u64,
    pub slope: i64,
    pub bump: u8,
}

impl SlopeNativeChange {
    pub const MAX_SIZE: usize = 8 + // discriminator
        8 + // epoch
        8 + // slope
        1 + // bump
        50; // padding
}

#[account]
pub struct DelegateNativeCheckpoint {
    pub delegate: Pubkey,
    pub token_ids: Vec<u64>,
    pub timestamp: u64,
    pub epoch: u32,
    pub bump: u8,
}

impl DelegateNativeCheckpoint {
    pub const MAX_SIZE: usize = 8 + // discriminator
        32 + // delegate
        (4 + 256 * 8) + // token_ids (max 256 tokens)
        8 + // timestamp
        4 + // epoch
        1 + // bump
        50; // padding
}

#[account]
pub struct DelegateNativeRecord {
    pub user: Pubkey,
    pub delegate: Pubkey,
    pub checkpoint_count: u32,
    pub bump: u8,
}

impl DelegateNativeRecord {
    pub const MAX_SIZE: usize = 8 + // discriminator
        32 + // user
        32 + // delegate
        4 + // checkpoint_count
        1 + // bump
        50; // padding
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq)]
pub enum DepositType {
    CreateLockType,
    DepositForType,
    IncreaseLockAmount,
    IncreaseUnlockTime,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct CrosschainMessage {
    pub selector: [u8; 4],
    pub data: Vec<u8>,
}

// Events
#[event]
pub struct Transfer {
    pub from: Pubkey,
    pub to: Pubkey,
    pub token_id: u64,
}

#[event]
pub struct Deposit {
    pub chain_id: u64,
    pub provider: Pubkey,
    pub token_id: u64,
    pub deposit_type: DepositType,
    pub value: u64,
    pub locktime: u64,
    pub ts: u64,
}

#[event]
pub struct Withdraw {
    pub chain_id: u64,
    pub provider: Pubkey,
    pub token_id: u64,
    pub value: u64,
    pub ts: u64,
}

#[event]
pub struct Supply {
    pub prev_supply: u64,
    pub supply: u64,
}

#[event]
pub struct DurationSet {
    pub duration: u64,
    pub ts: u64,
}

#[event]
pub struct ChangedDelegate {
    pub delegator: Pubkey,
    pub from_delegate: Pubkey,
    pub to_delegate: Pubkey,
}