use anchor_lang::{prelude::*, solana_program::program::invoke};
use mpl_core::instructions::TransferV1Builder;

use crate::{
    constants::{CONFIG_SEED, ORACLE_SEED},
    core_cpi::{core_pubkey, to_anchor_instruction, Core, CORE_ID},
    state::{Config, OracleState},
};

#[derive(Accounts)]
pub struct TransferNft<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    /// CHECK: The address and owner must match the configured Core collection.
    #[account(mut, address = config.collection, owner = CORE_ID)]
    pub collection: UncheckedAccount<'info>,
    /// CHECK: The owner constraint verifies that Core owns this asset.
    #[account(mut, owner = CORE_ID)]
    pub asset: UncheckedAccount<'info>,
    #[account(seeds = [ORACLE_SEED], bump)]
    pub oracle: Account<'info, OracleState>,
    /// CHECK: Core validates the new owner during the transfer CPI.
    pub new_owner: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    pub core_program: Program<'info, Core>,
}

pub fn handle_transfer_nft(ctx: Context<TransferNft>) -> Result<()> {
    let remaining_oracle = solana_program_3::instruction::AccountMeta::new_readonly(
        core_pubkey(ctx.accounts.oracle.key()),
        false,
    );
    let instruction = TransferV1Builder::new()
        .asset(core_pubkey(ctx.accounts.asset.key()))
        .collection(Some(core_pubkey(ctx.accounts.collection.key())))
        .payer(core_pubkey(ctx.accounts.owner.key()))
        .authority(Some(core_pubkey(ctx.accounts.owner.key())))
        .new_owner(core_pubkey(ctx.accounts.new_owner.key()))
        .system_program(Some(core_pubkey(ctx.accounts.system_program.key())))
        .add_remaining_account(remaining_oracle)
        .instruction();
    let instruction = to_anchor_instruction(instruction);

    invoke(
        &instruction,
        &[
            ctx.accounts.asset.to_account_info(),
            ctx.accounts.collection.to_account_info(),
            ctx.accounts.owner.to_account_info(),
            ctx.accounts.owner.to_account_info(),
            ctx.accounts.new_owner.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
            ctx.accounts.core_program.to_account_info(),
            ctx.accounts.oracle.to_account_info(),
            ctx.accounts.core_program.to_account_info(),
        ],
    )?;

    Ok(())
}