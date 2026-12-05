use anchor_lang::{prelude::*, solana_program::program::invoke};
use anchor_spl::{token::Mint, token::Token};
use mpl_core::{
    instructions::CreateCollectionV2Builder,
    types::{Attribute, Attributes, Plugin, PluginAuthority, PluginAuthorityPair},
};

use crate::{
    constants::CONFIG_SEED,
    core_cpi::{core_pubkey, to_anchor_instruction, Core},
    state::Config,
};

#[derive(Accounts)]
pub struct CreateCollection<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut)]
    pub collection: Signer<'info>,
    #[account(
        init,
        payer = payer,
        space = 8 + Config::INIT_SPACE,
        seeds = [CONFIG_SEED],
        bump
    )]
    pub config: Account<'info, Config>,
    #[account(
        init,
        payer = payer,
        mint::decimals = 0,
        mint::authority = config
    )]
    pub reward_mint: Account<'info, Mint>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub core_program: Program<'info, Core>,
}

pub fn handle_create_collection(
    ctx: Context<CreateCollection>,
    name: String,
    uri: String,
    reward_rate: u64,
) -> Result<()> {
    let instruction = CreateCollectionV2Builder::new()
        .collection(core_pubkey(ctx.accounts.collection.key()))
        .update_authority(Some(core_pubkey(ctx.accounts.config.key())))
        .payer(core_pubkey(ctx.accounts.payer.key()))
        .name(name)
        .uri(uri)
        .plugins(vec![PluginAuthorityPair {
            plugin: Plugin::Attributes(Attributes {
                attribute_list: vec![Attribute {
                    key: "total_staked".to_string(),
                    value: "0".to_string(),
                }],
            }),
            authority: Some(PluginAuthority::UpdateAuthority),
        }])
        .instruction();
    let instruction = to_anchor_instruction(instruction);

    invoke(
        &instruction,
        &[
            ctx.accounts.collection.to_account_info(),
            ctx.accounts.config.to_account_info(),
            ctx.accounts.payer.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
            ctx.accounts.core_program.to_account_info(),
        ],
    )?;

    ctx.accounts.config.authority = ctx.accounts.payer.key();
    ctx.accounts.config.collection = ctx.accounts.collection.key();
    ctx.accounts.config.reward_mint = ctx.accounts.reward_mint.key();
    ctx.accounts.config.reward_rate = reward_rate;
    ctx.accounts.config.bump = ctx.bumps.config;

    Ok(())
}