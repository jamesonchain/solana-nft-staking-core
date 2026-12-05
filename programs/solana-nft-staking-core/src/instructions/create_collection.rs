use anchor_lang::{
    prelude::*,
    solana_program::program::invoke,
    system_program,
};
use anchor_spl::token::{Mint, Token};
use mpl_core::{
    instructions::CreateCollectionV2Builder,
    types::{
        Attribute, Attributes, ExternalCheckResult, ExternalPluginAdapterInitInfo,
        HookableLifecycleEvent, OracleInitInfo, Plugin, PluginAuthority, PluginAuthorityPair,
        ValidationResultsOffset,
    },
};

use crate::{
    constants::{CONFIG_SEED, CRANK_VAULT_FUNDING, ORACLE_SEED, VAULT_SEED},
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
    #[account(
        init,
        payer = payer,
        space = 0,
        seeds = [VAULT_SEED],
        bump,
        owner = system_program.key()
    )]
    /// CHECK: This is initialized as a system-owned PDA and only holds crank lamports.
    pub crank_vault: UncheckedAccount<'info>,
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
        .external_plugin_adapters(vec![ExternalPluginAdapterInitInfo::Oracle(
            OracleInitInfo {
                base_address: core_pubkey(
                    Pubkey::find_program_address(&[ORACLE_SEED], &crate::ID).0,
                ),
                init_plugin_authority: None,
                lifecycle_checks: vec![(
                    HookableLifecycleEvent::Transfer,
                    ExternalCheckResult { flags: 4 },
                )],
                base_address_config: None,
                results_offset: Some(ValidationResultsOffset::Anchor),
            },
        )])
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

    system_program::transfer(
        CpiContext::new(
            system_program::ID,
            system_program::Transfer {
                from: ctx.accounts.payer.to_account_info(),
                to: ctx.accounts.crank_vault.to_account_info(),
            },
        ),
        CRANK_VAULT_FUNDING,
    )?;

    ctx.accounts.config.authority = ctx.accounts.payer.key();
    ctx.accounts.config.collection = ctx.accounts.collection.key();
    ctx.accounts.config.reward_mint = ctx.accounts.reward_mint.key();
    ctx.accounts.config.reward_rate = reward_rate;
    ctx.accounts.config.bump = ctx.bumps.config;
    ctx.accounts.config.last_rewarded_boundary = -1;

    Ok(())
}