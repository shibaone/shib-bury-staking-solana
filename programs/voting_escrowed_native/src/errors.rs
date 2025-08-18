use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Not authorized to perform this action")]
    NotAuthorized,
    
    #[msg("Not admin")]
    NotAdmin,
    
    #[msg("Not logic processor")]
    NotLogicProcessor,
    
    #[msg("Not owner")]
    NotOwner,
    
    #[msg("Zero address")]
    ZeroAddress,
    
    #[msg("Zero amount")]
    ZeroAmount,
    
    #[msg("Already staked")]
    AlreadyStaked,
    
    #[msg("Invalid token ID")]
    InvalidTokenId,
    
    #[msg("Lock duration not in future")]
    LockDurationNotInFuture,
    
    #[msg("Lock duration too long")]
    LockDurationTooLong,
    
    #[msg("No lock found")]
    NoLockFound,
    
    #[msg("Lock expired")]
    LockExpired,
    
    #[msg("Lock not expired")]
    LockNotExpired,
    
    #[msg("Same duration")]
    SameDuration,
    
    #[msg("Duration too long")]
    DurationTooLong,
    
    #[msg("Invalid input")]
    InvalidInput,
    
    #[msg("Invalid crosschain fees")]
    InvalidCrosschainFees,
    
    #[msg("No crosschain connector")]
    NoCrosschainConnector,
    
    #[msg("Insufficient balance")]
    InsufficientBalance,
    
    #[msg("Arithmetic overflow")]
    ArithmeticOverflow,
    
    #[msg("Arithmetic underflow")]
    ArithmeticUnderflow,
    
    #[msg("Invalid timestamp")]
    InvalidTimestamp,
    
    #[msg("Penalty cannot exceed 100%")]
    PenaltyTooHigh,
    
    #[msg("Representative would exceed token assignment limit")]
    TokenAssignmentLimitExceeded,
    
    #[msg("Invalid signature")]
    InvalidSignature,
    
    #[msg("Signature expired")]
    SignatureExpired,
    
    #[msg("Incorrect nonce")]
    IncorrectNonce,
    
    #[msg("Transfer failed")]
    TransferFailed,
    
    #[msg("Insufficient contract balance")]
    InsufficientContractBalance,
    
    #[msg("Staking amount does not match value")]
    StakingAmountMismatch,
}