use anchor_lang::{prelude::*, solana_program::program::invoke_signed};
use mpl_core::{
    instructions::UpdateCollectionPluginV1Builder,
    types::{Attributes, Plugin, PluginType},
};

use crate::{
    constants::CONFIG_SEED,
    core_cpi::{core_pubkey, to_anchor_instruction},
    error::ErrorCode,
};

pub fn adjust_total_staked<'info>(
    collection: &AccountInfo<'info>,
    payer: &AccountInfo<'info>,
    config: &AccountInfo<'info>,
    system_program: &AccountInfo<'info>,
    core_program: &AccountInfo<'info>,
    config_bump: u8,
    increase: bool,
) -> Result<()> {
    let (_, mut attributes, _) = mpl_core::fetch_collection_plugin::<Attributes>(
        collection,
        PluginType::Attributes,
    )
    .map_err(|_| error!(ErrorCode::InvalidCollectionStats))?;

    let total = attributes
        .attribute_list
        .iter_mut()
        .find(|attribute| attribute.key == "total_staked")
        .ok_or(ErrorCode::InvalidCollectionStats)?;
    let current = total
        .value
        .parse::<u64>()
        .map_err(|_| error!(ErrorCode::InvalidCollectionStats))?;
    let updated = if increase {
        current.checked_add(1).ok_or(ErrorCode::MathOverflow)?
    } else {
        current.checked_sub(1).ok_or(ErrorCode::InvalidCollectionStats)?
    };
    total.value = updated.to_string();

    let instruction = UpdateCollectionPluginV1Builder::new()
        .collection(core_pubkey(collection.key()))
        .payer(core_pubkey(payer.key()))
        .authority(Some(core_pubkey(config.key())))
        .system_program(core_pubkey(system_program.key()))
        .plugin(Plugin::Attributes(attributes))
        .instruction();
    let instruction = to_anchor_instruction(instruction);

    let bump = [config_bump];
    let signer_seeds: &[&[u8]] = &[CONFIG_SEED, &bump];
    invoke_signed(
        &instruction,
        &[
            collection.clone(),
            payer.clone(),
            config.clone(),
            system_program.clone(),
            core_program.clone(),
            core_program.clone(),
        ],
        &[signer_seeds],
    )?;

    Ok(())
}