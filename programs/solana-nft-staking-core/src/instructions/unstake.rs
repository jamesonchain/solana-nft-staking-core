use anchor_lang::{prelude::*, solana_program::program::invoke_signed};
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, Mint, MintTo, Token, TokenAccount},
};
use mpl_core::{
    accounts::BaseAssetV1,
    instructions::UpdatePluginV1Builder,
    types::{FreezeDelegate, Plugin},
};

use crate::{
    constants::{CONFIG_SEED, STAKE_SEED},
    core_cpi::{core_pubkey, to_anchor_instruction, Core, CORE_ID},
    error::ErrorCode,
    state::{Config, StakeRecord},
};

#[derive(Accounts)]
pub struct Unstake<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    /// CHECK: The address must match the collection stored in Config.
    #[account(mut, address = config.collection, owner = CORE_ID)]
    pub collection: UncheckedAccount<'info>,
    /// CHECK: The owner constraint verifies Core ownership and the handler decodes the asset owner.
    #[account(mut, owner = CORE_ID)]
    pub asset: UncheckedAccount<'info>,
    #[account(
        mut,
        close = owner,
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
    pub core_program: Program<'info, Core>,
}

pub fn handle_unstake(ctx: Context<Unstake>) -> Result<()> {
    let asset_data = BaseAssetV1::from_bytes(&ctx.accounts.asset.try_borrow_data()?)
        .map_err(|_| error!(ErrorCode::InvalidAsset))?;
    require_keys_eq!(
        core_pubkey(ctx.accounts.owner.key()),
        asset_data.owner,
        ErrorCode::WrongOwner
    );

    let elapsed = Clock::get()?
        .unix_timestamp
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

    let instruction = UpdatePluginV1Builder::new()
        .asset(core_pubkey(ctx.accounts.asset.key()))
        .collection(Some(core_pubkey(ctx.accounts.collection.key())))
        .payer(core_pubkey(ctx.accounts.owner.key()))
        .authority(Some(core_pubkey(ctx.accounts.config.key())))
        .plugin(Plugin::FreezeDelegate(FreezeDelegate { frozen: false }))
        .instruction();
    let instruction = to_anchor_instruction(instruction);
    invoke_signed(
        &instruction,
        &[
            ctx.accounts.asset.to_account_info(),
            ctx.accounts.collection.to_account_info(),
            ctx.accounts.owner.to_account_info(),
            ctx.accounts.config.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
            ctx.accounts.core_program.to_account_info(),
            ctx.accounts.core_program.to_account_info(),
        ],
        &[signer_seeds],
    )?;

    let collection = ctx.accounts.collection.to_account_info();
    let owner = ctx.accounts.owner.to_account_info();
    let config = ctx.accounts.config.to_account_info();
    let system_program = ctx.accounts.system_program.to_account_info();
    let core_program = ctx.accounts.core_program.to_account_info();
    super::collection_stats::adjust_total_staked(
        &collection,
        &owner,
        &config,
        &system_program,
        &core_program,
        ctx.accounts.config.bump,
        false,
    )?;

    Ok(())
}