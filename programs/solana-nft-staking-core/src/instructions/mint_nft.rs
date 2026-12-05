use anchor_lang::{prelude::*, solana_program::program::invoke_signed};
use mpl_core::{
    instructions::CreateV2Builder,
    types::{BurnDelegate, FreezeDelegate, Plugin, PluginAuthority, PluginAuthorityPair},
};

use crate::{
    constants::CONFIG_SEED,
    core_cpi::{core_pubkey, to_anchor_instruction, Core, CORE_ID},
    state::Config,
};

#[derive(Accounts)]
pub struct MintNft<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(mut)]
    pub asset: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    /// CHECK: The address must match the collection stored in Config.
    #[account(mut, address = config.collection, owner = CORE_ID)]
    pub collection: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    pub core_program: Program<'info, Core>,
}

pub fn handle_mint_nft(ctx: Context<MintNft>, name: String, uri: String) -> Result<()> {
    let instruction = CreateV2Builder::new()
        .asset(core_pubkey(ctx.accounts.asset.key()))
        .collection(Some(core_pubkey(ctx.accounts.collection.key())))
        .authority(Some(core_pubkey(ctx.accounts.config.key())))
        .payer(core_pubkey(ctx.accounts.owner.key()))
        .owner(Some(core_pubkey(ctx.accounts.owner.key())))
        .name(name)
        .uri(uri)
        .plugins(vec![
            PluginAuthorityPair {
                plugin: Plugin::FreezeDelegate(FreezeDelegate { frozen: false }),
                authority: Some(PluginAuthority::Address {
                    address: core_pubkey(ctx.accounts.config.key()),
                }),
            },
            PluginAuthorityPair {
                plugin: Plugin::BurnDelegate(BurnDelegate {}),
                authority: Some(PluginAuthority::Address {
                    address: core_pubkey(ctx.accounts.config.key()),
                }),
            },
        ])
        .instruction();
    let instruction = to_anchor_instruction(instruction);

    let bump = [ctx.accounts.config.bump];
    let signer_seeds: &[&[u8]] = &[CONFIG_SEED, &bump];
    invoke_signed(
        &instruction,
        &[
            ctx.accounts.asset.to_account_info(),
            ctx.accounts.collection.to_account_info(),
            ctx.accounts.config.to_account_info(),
            ctx.accounts.owner.to_account_info(),
            ctx.accounts.owner.to_account_info(),
            ctx.accounts.owner.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
            ctx.accounts.core_program.to_account_info(),
            ctx.accounts.core_program.to_account_info(),
        ],
        &[signer_seeds],
    )?;

    Ok(())
}