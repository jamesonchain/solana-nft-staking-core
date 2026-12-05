use anchor_lang::prelude::*;

#[constant]
pub const CONFIG_SEED: &[u8] = b"config";

#[constant]
pub const STAKE_SEED: &[u8] = b"stake";

// This seed gives each staked asset its own record.
