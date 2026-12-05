use anchor_lang::prelude::*;

#[constant]
pub const CONFIG_SEED: &[u8] = b"config";

#[constant]
pub const STAKE_SEED: &[u8] = b"stake";

pub const BURN_BONUS_REWARD: u64 = 100_000;

// This seed gives each staked asset its own record.
