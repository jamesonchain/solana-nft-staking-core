
use {
    anchor_lang::{
        prelude::Pubkey,
        solana_program::{instruction::Instruction as AnchorInstruction, system_program},
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_instruction::{AccountMeta, Instruction},
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_pubkey::Pubkey as LitePubkey,
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

fn lite_pubkey(key: Pubkey) -> LitePubkey {
    LitePubkey::new_from_array(key.to_bytes())
}

fn lite_instruction(instruction: AnchorInstruction) -> Instruction {
    let accounts = instruction
        .accounts
        .into_iter()
        .map(|account| AccountMeta {
            pubkey: lite_pubkey(account.pubkey),
            is_signer: account.is_signer,
            is_writable: account.is_writable,
        })
        .collect();

    Instruction {
        program_id: lite_pubkey(instruction.program_id),
        accounts,
        data: instruction.data,
    }
}

#[test]
fn test_initialize() {
    let program_id = solana_nft_staking_core::id();
    let payer = Keypair::new();
    let counter = Pubkey::find_program_address(
        &[solana_nft_staking_core::constants::COUNTER_SEED],
        &program_id,
    )
    .0;
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/solana_nft_staking_core.so"
    ));
    svm.add_program(lite_pubkey(program_id), bytes).unwrap();
    svm.airdrop(&lite_pubkey(payer.pubkey()), 1_000_000_000)
        .unwrap();

    let instruction = lite_instruction(AnchorInstruction::new_with_bytes(
        program_id,
        &solana_nft_staking_core::instruction::Initialize {}.data(),
        solana_nft_staking_core::accounts::Initialize {
            payer: payer.pubkey(),
            counter,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    ));

    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(
        &[instruction],
        Some(&lite_pubkey(payer.pubkey())),
        &blockhash,
    );
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&payer]).unwrap();

    let res = svm.send_transaction(tx);
    assert!(res.is_ok());

    let counter_account = svm.get_account(&lite_pubkey(counter)).unwrap();
    let mut data: &[u8] = &counter_account.data;
    let counter_state = solana_nft_staking_core::state::Counter::try_deserialize(&mut data).unwrap();
    assert_eq!(counter_state.count, 0);
    assert_eq!(counter_state.authority, payer.pubkey());

    let instruction = lite_instruction(AnchorInstruction::new_with_bytes(
        program_id,
        &solana_nft_staking_core::instruction::Increment {}.data(),
        solana_nft_staking_core::accounts::Increment {
            counter,
            authority: payer.pubkey(),
        }
        .to_account_metas(None),
    ));

    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(
        &[instruction],
        Some(&lite_pubkey(payer.pubkey())),
        &blockhash,
    );
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&payer]).unwrap();

    let res = svm.send_transaction(tx);
    assert!(res.is_ok());

    let counter_account = svm.get_account(&lite_pubkey(counter)).unwrap();
    let mut data: &[u8] = &counter_account.data;
    let counter_state = solana_nft_staking_core::state::Counter::try_deserialize(&mut data).unwrap();
    assert_eq!(counter_state.count, 1);
    assert_eq!(counter_state.authority, payer.pubkey());
}
