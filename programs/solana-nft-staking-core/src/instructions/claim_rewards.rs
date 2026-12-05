use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, Mint, MintTo, Token, TokenAccount},
};
use mpl_core::accounts::BaseAssetV1;

use crate::{
    constants::{CONFIG_SEED, STAKE_SEED},
    core_cpi::{core_pubkey, CORE_ID},
    error::ErrorCode,
    state::{Config, StakeRecord},
};

#[derive(Accounts)]
pub struct ClaimRewards<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    /// CHECK: The owner constraint verifies Core ownership and the handler decodes the asset owner.
    #[account(owner = CORE_ID)]
    pub asset: UncheckedAccount<'info>,
    #[account(
        mut,
        seeds = [STAKE_SEED, asset.key().as_ref()],
        bump,
        has_one = owner,
        constraint = stake_record.asset == asset.key()
    )]
    pub stake_record: Account<'info, StakeRecord>,
    #[account(mut, address = config.reward_mint, mint::authority = config)]
    pub reward_mint: Account<'info, Mint>,
    #[account(
        init_if_needed,
        payer = owner,
        associated_token::mint = reward_mint,
        associated_token::authority = owner
    )]
    pub reward_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handle_claim_rewards(ctx: Context<ClaimRewards>) -> Result<()> {
    let asset_data = BaseAssetV1::from_bytes(&ctx.accounts.asset.try_borrow_data()?)
        .map_err(|_| error!(ErrorCode::InvalidAsset))?;
    require_keys_eq!(
        core_pubkey(ctx.accounts.owner.key()),
        asset_data.owner,
        ErrorCode::WrongOwner
    );

    let now = Clock::get()?.unix_timestamp;
    let elapsed = now
        .checked_sub(ctx.accounts.stake_record.last_claim_at)
        .ok_or(ErrorCode::InvalidTime)?;
    let elapsed = u64::try_from(elapsed).map_err(|_| error!(ErrorCode::InvalidTime))?;
    let reward = elapsed
        .checked_mul(ctx.accounts.config.reward_rate)
        .ok_or(ErrorCode::MathOverflow)?;

    let bump = [ctx.accounts.config.bump];
    let signer_seeds: &[&[u8]] = &[CONFIG_SEED, &bump];
    token::mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            MintTo {
                mint: ctx.accounts.reward_mint.to_account_info(),
                to: ctx.accounts.reward_account.to_account_info(),
                authority: ctx.accounts.config.to_account_info(),
            },
            &[signer_seeds],
        ),
        reward,
    )?;

    // Each claim starts a new reward interval.
    ctx.accounts.stake_record.last_claim_at = now;

    Ok(())
}