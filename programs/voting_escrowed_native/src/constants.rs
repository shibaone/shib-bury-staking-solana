use anchor_lang::prelude::*;

// Seeds for PDA derivation
pub const VOTING_ESCROWED_NATIVE_SEED: &[u8] = b"voting_escrowed_native";
pub const USER_NATIVE_LOCK_SEED: &[u8] = b"user_native_lock";
pub const USER_NATIVE_POINT_SEED: &[u8] = b"user_native_point";
pub const GLOBAL_NATIVE_POINT_SEED: &[u8] = b"global_native_point";
pub const DURATION_NATIVE_POINT_SEED: &[u8] = b"duration_native_point";
pub const SLOPE_NATIVE_CHANGE_SEED: &[u8] = b"slope_native_change";
pub const DELEGATE_NATIVE_CHECKPOINT_SEED: &[u8] = b"delegate_native_checkpoint";
pub const DELEGATE_NATIVE_RECORD_SEED: &[u8] = b"delegate_native_record";
pub const VAULT_AUTHORITY_SEED: &[u8] = b"vault_authority_native";

// Constants
pub const MAX_TIME: u64 = 4 * 365 * 24 * 60 * 60; // 4 years in seconds
pub const I_MAX_TIME: i64 = MAX_TIME as i64;
pub const MULTIPLIER: u64 = 1_000_000_000; // 1e9 for precision
pub const WEEK: u64 = 7 * 24 * 60 * 60; // 1 week in seconds
pub const MAX_PENALTY: u16 = 10000; // 100% in basis points
pub const DEFAULT_PENALTY: u16 = 3000; // 30% in basis points
pub const MAX_ASSIGNED_TOKEN_IDS: usize = 256;

// Chain ID for Solana (using a placeholder value)
pub const SOLANA_CHAIN_ID: u64 = 101;

// Version info
pub const VERSION: &str = "1.0.0";
pub const NAME: &str = "veBONE SHIBASWAP";
pub const SYMBOL: &str = "veBONE";
pub const DECIMALS: u8 = 9; // Solana standard (SOL has 9 decimals)

// Minimum SOL amounts (to prevent dust)
pub const MIN_LOCK_AMOUNT: u64 = 1_000_000_000; // 1 SOL in lamports

// Selector constants for crosschain messages
pub const CREATE_LOCK_SELECTOR: [u8; 4] = [0x12, 0x34, 0x56, 0x78]; // placeholder
pub const INCREASE_AMOUNT_SELECTOR: [u8; 4] = [0x23, 0x45, 0x67, 0x89]; // placeholder
pub const INCREASE_UNLOCK_TIME_SELECTOR: [u8; 4] = [0x34, 0x56, 0x78, 0x9A]; // placeholder
pub const DEPOSIT_FOR_SELECTOR: [u8; 4] = [0x45, 0x67, 0x89, 0xAB]; // placeholder
pub const WITHDRAW_SELECTOR: [u8; 4] = [0x56, 0x78, 0x9A, 0xBC]; // placeholder