use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub authority: Pubkey,
    pub collection: Pubkey,
    pub reward_mint: Pubkey,
    pub reward_rate: u64,
    pub bump: u8,
    pub last_rewarded_boundary: i64,
}

#[account]
#[derive(InitSpace)]
pub struct StakeRecord {
    pub owner: Pubkey,
    pub asset: Pubkey,
    pub staked_at: i64,
    pub last_claim_at: i64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq)]
pub enum OracleResult {
    Approved,
    Rejected,
    Pass,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq)]
pub enum OracleValidation {
    Uninitialized,
    V1 {
        create: OracleResult,
        transfer: OracleResult,
        burn: OracleResult,
        update: OracleResult,
    },
}

#[account]
pub struct OracleState {
    pub validation: OracleValidation,
}
