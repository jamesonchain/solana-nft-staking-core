use anchor_lang::prelude::Pubkey;

pub struct Core;

impl anchor_lang::Id for Core {
    fn id() -> Pubkey {
        core_pubkey(mpl_core::ID)
    }
}

pub const CORE_ID: Pubkey = anchor_lang::prelude::pubkey!("CoREENxT6tW1HoK8ypY1SxRMZTcVPm7R94rH4PZNhX7d");

pub fn core_pubkey(key: Pubkey) -> solana_program_3::pubkey::Pubkey {
    solana_program_3::pubkey::Pubkey::new_from_array(key.to_bytes())
}

pub fn anchor_pubkey(key: solana_program_3::pubkey::Pubkey) -> Pubkey {
    Pubkey::new_from_array(key.to_bytes())
}

pub fn to_anchor_instruction(
    instruction: solana_program_3::instruction::Instruction,
) -> anchor_lang::solana_program::instruction::Instruction {
    // Core and Anchor use different Solana crate versions, so I copy the key bytes here.
    let accounts = instruction
        .accounts
        .into_iter()
        .map(|account| anchor_lang::solana_program::instruction::AccountMeta {
            pubkey: anchor_pubkey(account.pubkey),
            is_signer: account.is_signer,
            is_writable: account.is_writable,
        })
        .collect();

    anchor_lang::solana_program::instruction::Instruction {
        program_id: anchor_pubkey(instruction.program_id),
        accounts,
        data: instruction.data,
    }
}