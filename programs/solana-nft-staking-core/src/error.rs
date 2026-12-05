use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("The signer does not own this Core asset")]
    WrongOwner,
    #[msg("The Core asset data is invalid")]
    InvalidAsset,
    #[msg("The current time is earlier than the recorded stake time")]
    InvalidTime,
    #[msg("Reward calculation overflowed")]
    MathOverflow,
    #[msg("The collection is missing a valid total_staked attribute")]
    InvalidCollectionStats,
}
