pub mod constants;
pub mod core_cpi;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("BFWgBVro2XghN3Zgw3cYE6EoJ2ixvnigyteDmyKnJgHc");

#[program]
pub mod solana_nft_staking_core {
    use super::*;

    pub fn create_collection(
        ctx: Context<CreateCollection>,
        name: String,
        uri: String,
        reward_rate: u64,
    ) -> Result<()> {
        crate::instructions::create_collection::handle_create_collection(ctx, name, uri, reward_rate)
    }

    pub fn mint_nft(ctx: Context<MintNft>, name: String, uri: String) -> Result<()> {
        crate::instructions::mint_nft::handle_mint_nft(ctx, name, uri)
    }

    pub fn claim_rewards(ctx: Context<ClaimRewards>) -> Result<()> {
        crate::instructions::claim_rewards::handle_claim_rewards(ctx)
    }

    pub fn burn_staked_nft(ctx: Context<BurnStakedNft>) -> Result<()> {
        crate::instructions::burn_staked_nft::handle_burn_staked_nft(ctx)
    }

    pub fn update_oracle(ctx: Context<UpdateOracle>) -> Result<()> {
        crate::instructions::update_oracle::handle_update_oracle(ctx)
    }

    pub fn transfer_nft(ctx: Context<TransferNft>) -> Result<()> {
        crate::instructions::transfer_nft::handle_transfer_nft(ctx)
    }

    pub fn stake(ctx: Context<Stake>) -> Result<()> {
        crate::instructions::stake::handle_stake(ctx)
    }

    pub fn unstake(ctx: Context<Unstake>) -> Result<()> {
        crate::instructions::unstake::handle_unstake(ctx)
    }
}
