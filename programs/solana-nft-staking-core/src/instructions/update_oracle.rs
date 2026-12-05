use anchor_lang::{
    prelude::*,
    solana_program::{program::invoke_signed, system_instruction},
};

use crate::{
    constants::{
        CLOSE_HOUR_SECONDS, CONFIG_SEED, CRANK_REWARD_LAMPORTS, CRANK_WINDOW_SECONDS,
        OPEN_HOUR_SECONDS, ORACLE_SEED, ORACLE_VALIDATION_SPACE, VAULT_SEED,
    },
    state::{Config, OracleResult, OracleState, OracleValidation},
};

#[derive(Accounts)]
pub struct UpdateOracle<'info> {
    #[account(mut)]
    pub caller: Signer<'info>,
    #[account(mut, seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(
        init_if_needed,
        payer = caller,
        space = 8 + ORACLE_VALIDATION_SPACE,
        seeds = [ORACLE_SEED],
        bump
    )]
    pub oracle: Account<'info, OracleState>,
    /// CHECK: This is the system-owned PDA vault seeded by the program.
    #[account(mut, seeds = [VAULT_SEED], bump, owner = system_program::ID)]
    pub crank_vault: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handle_update_oracle(ctx: Context<UpdateOracle>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let day_start = now.div_euclid(86_400) * 86_400;
    let seconds_in_day = now.rem_euclid(86_400);
    let is_open = (OPEN_HOUR_SECONDS..CLOSE_HOUR_SECONDS).contains(&seconds_in_day);

    ctx.accounts.oracle.validation = OracleValidation::V1 {
        create: OracleResult::Pass,
        transfer: if is_open {
            OracleResult::Pass
        } else {
            OracleResult::Rejected
        },
        burn: OracleResult::Pass,
        update: OracleResult::Pass,
    };

    let open_boundary = day_start + OPEN_HOUR_SECONDS;
    let close_boundary = day_start + CLOSE_HOUR_SECONDS;
    let boundary = if (now - open_boundary).abs() <= CRANK_WINDOW_SECONDS {
        Some(open_boundary)
    } else if (now - close_boundary).abs() <= CRANK_WINDOW_SECONDS {
        Some(close_boundary)
    } else {
        None
    };

    if let Some(boundary) = boundary {
        if ctx.accounts.config.last_rewarded_boundary != boundary {
            let bump = [ctx.bumps.crank_vault];
            let signer_seeds: &[&[u8]] = &[VAULT_SEED, &bump];
            let instruction = system_instruction::transfer(
                &ctx.accounts.crank_vault.key(),
                &ctx.accounts.caller.key(),
                CRANK_REWARD_LAMPORTS,
            );
            invoke_signed(
                &instruction,
                &[
                    ctx.accounts.crank_vault.to_account_info(),
                    ctx.accounts.caller.to_account_info(),
                    ctx.accounts.system_program.to_account_info(),
                ],
                &[signer_seeds],
            )?;
            ctx.accounts.config.last_rewarded_boundary = boundary;
        }
    }

    Ok(())
}