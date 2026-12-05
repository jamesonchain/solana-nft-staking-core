use anchor_lang::prelude::*;

#[constant]
pub const CONFIG_SEED: &[u8] = b"config";

#[constant]
pub const STAKE_SEED: &[u8] = b"stake";

pub const BURN_BONUS_REWARD: u64 = 100_000;

pub const ORACLE_SEED: &[u8] = b"oracle";
pub const VAULT_SEED: &[u8] = b"crank_vault";
pub const CRANK_VAULT_FUNDING: u64 = 20_000_000;
pub const CRANK_REWARD_LAMPORTS: u64 = 100_000;
pub const CRANK_WINDOW_SECONDS: i64 = 300;
pub const ORACLE_VALIDATION_SPACE: usize = 5;
pub const OPEN_HOUR_SECONDS: i64 = 9 * 60 * 60;
pub const CLOSE_HOUR_SECONDS: i64 = 17 * 60 * 60;

// This seed gives each staked asset its own record.
