use {
    anchor_lang::{
        prelude::Pubkey,
        solana_program::{
            account_info::AccountInfo,
            instruction::Instruction as AnchorInstruction,
            system_program,
        },
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    anchor_spl::{associated_token, token::TokenAccount},
    litesvm::LiteSVM,
    mpl_core::instructions::TransferV1Builder,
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

fn send(
    svm: &mut LiteSVM,
    payer: Pubkey,
    instructions: &[Instruction],
    signers: &[&Keypair],
) -> std::result::Result<(), String> {
    let message = Message::new_with_blockhash(
        instructions,
        Some(&lite_pubkey(payer)),
        &svm.latest_blockhash(),
    );
    let transaction = VersionedTransaction::try_new(VersionedMessage::Legacy(message), signers)
        .map_err(|error| format!("could not sign transaction: {error:?}"))?;

    svm.send_transaction(transaction)
        .map(|_| ())
        .map_err(|error| format!("transaction failed: {error:?}"))
}

fn claim_rewards_instruction(
    owner: Pubkey,
    program_id: Pubkey,
    config: Pubkey,
    asset: Pubkey,
    stake_record: Pubkey,
    reward_mint: Pubkey,
    reward_account: Pubkey,
) -> Instruction {
    lite_instruction(AnchorInstruction::new_with_bytes(
        program_id,
        &solana_nft_staking_core::instruction::ClaimRewards {}.data(),
        solana_nft_staking_core::accounts::ClaimRewards {
            owner,
            config,
            asset,
            stake_record,
            reward_mint,
            reward_account,
            token_program: anchor_spl::token::ID,
            associated_token_program: associated_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    ))
}

fn update_oracle_instruction(
    program_id: Pubkey,
    caller: Pubkey,
    config: Pubkey,
    oracle: Pubkey,
    crank_vault: Pubkey,
) -> Instruction {
    lite_instruction(AnchorInstruction::new_with_bytes(
        program_id,
        &solana_nft_staking_core::instruction::UpdateOracle {}.data(),
        solana_nft_staking_core::accounts::UpdateOracle {
            caller,
            config,
            oracle,
            crank_vault,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    ))
}

fn program_transfer_instruction(
    program_id: Pubkey,
    owner: Pubkey,
    config: Pubkey,
    collection: Pubkey,
    asset: Pubkey,
    oracle: Pubkey,
    new_owner: Pubkey,
) -> Instruction {
    lite_instruction(AnchorInstruction::new_with_bytes(
        program_id,
        &solana_nft_staking_core::instruction::TransferNft {}.data(),
        solana_nft_staking_core::accounts::TransferNft {
            owner,
            config,
            collection,
            asset,
            oracle,
            new_owner,
            system_program: system_program::ID,
            core_program: Pubkey::new_from_array(mpl_core::ID.to_bytes()),
        }
        .to_account_metas(None),
    ))
}

fn core_transfer_instruction(
    asset: Pubkey,
    collection: Pubkey,
    payer: Pubkey,
    new_owner: Pubkey,
    oracle: Pubkey,
) -> Instruction {
    let oracle_meta = solana_program_3::instruction::AccountMeta::new_readonly(
        solana_program_3::pubkey::Pubkey::new_from_array(oracle.to_bytes()),
        false,
    );
    lite_instruction(
        TransferV1Builder::new()
            .asset(solana_program_3::pubkey::Pubkey::new_from_array(
                asset.to_bytes(),
            ))
            .collection(Some(solana_program_3::pubkey::Pubkey::new_from_array(
                collection.to_bytes(),
            )))
            .payer(solana_program_3::pubkey::Pubkey::new_from_array(
                payer.to_bytes(),
            ))
            .authority(Some(solana_program_3::pubkey::Pubkey::new_from_array(
                payer.to_bytes(),
            )))
            .new_owner(solana_program_3::pubkey::Pubkey::new_from_array(
                new_owner.to_bytes(),
            ))
            .add_remaining_account(oracle_meta)
            .instruction(),
    )
}

fn reward_balance(svm: &LiteSVM, reward_account: Pubkey) -> u64 {
    let account = svm.get_account(&lite_pubkey(reward_account)).unwrap();
    let mut data: &[u8] = &account.data;
    TokenAccount::try_deserialize(&mut data).unwrap().amount
}

fn total_staked(svm: &LiteSVM, collection: Pubkey) -> u64 {
    let account = svm.get_account(&lite_pubkey(collection)).unwrap();
    let owner = Pubkey::new_from_array(mpl_core::ID.to_bytes());
    let mut lamports = account.lamports;
    let mut data = account.data;
    let account_info = AccountInfo::new(
        &collection,
        false,
        false,
        &mut lamports,
        &mut data,
        &owner,
        false,
    );
    let (_, attributes, _) = mpl_core::fetch_collection_plugin::<mpl_core::types::Attributes>(
        &account_info,
        mpl_core::types::PluginType::Attributes,
    )
    .unwrap();
    attributes
        .attribute_list
        .iter()
        .find(|attribute| attribute.key == "total_staked")
        .unwrap()
        .value
        .parse()
        .unwrap()
}

#[test]
fn test_create_stake_and_unstake() {
    let program_id = solana_nft_staking_core::id();
    let payer = Keypair::new();
    let collection = Keypair::new();
    let reward_mint = Keypair::new();
    let asset = Keypair::new();
    let recipient = Keypair::new();
    let attacker = Keypair::new();
    let config = Pubkey::find_program_address(
        &[solana_nft_staking_core::constants::CONFIG_SEED],
        &program_id,
    )
    .0;
    let crank_vault = Pubkey::find_program_address(
        &[solana_nft_staking_core::constants::VAULT_SEED],
        &program_id,
    )
    .0;
    let oracle = Pubkey::find_program_address(
        &[solana_nft_staking_core::constants::ORACLE_SEED],
        &program_id,
    )
    .0;
    let stake_record = Pubkey::find_program_address(
        &[
            solana_nft_staking_core::constants::STAKE_SEED,
            asset.pubkey().as_ref(),
        ],
        &program_id,
    )
    .0;

    let mut svm = LiteSVM::new();
    let core_bytes = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/mpl_core.so"
    ));
    svm.add_program(lite_pubkey(mpl_core::ID), core_bytes)
        .unwrap();
    let program_bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/solana_nft_staking_core.so"
    ));
    svm.add_program(lite_pubkey(program_id), program_bytes)
        .unwrap();
    svm.airdrop(&lite_pubkey(payer.pubkey()), 5_000_000_000)
        .unwrap();
    svm.airdrop(&lite_pubkey(attacker.pubkey()), 1_000_000_000)
        .unwrap();
    svm.airdrop(&lite_pubkey(recipient.pubkey()), 1_000_000_000)
        .unwrap();

    let create_collection = lite_instruction(AnchorInstruction::new_with_bytes(
        program_id,
        &solana_nft_staking_core::instruction::CreateCollection {
            name: "Staking Collection".to_string(),
            uri: "https://example.com/collection.json".to_string(),
            reward_rate: 2,
        }
        .data(),
        solana_nft_staking_core::accounts::CreateCollection {
            payer: payer.pubkey(),
            collection: collection.pubkey(),
            config,
            reward_mint: reward_mint.pubkey(),
            crank_vault,
            system_program: system_program::ID,
            token_program: anchor_spl::token::ID,
            core_program: Pubkey::new_from_array(mpl_core::ID.to_bytes()),
        }
        .to_account_metas(None),
    ));
    send(
        &mut svm,
        payer.pubkey(),
        &[create_collection],
        &[&payer, &collection, &reward_mint],
    )
    .unwrap_or_else(|error| panic!("{error}"));

    let mut clock: solana_clock::Clock = svm.get_sysvar();
    clock.slot = 100;
    clock.unix_timestamp = 10 * 60 * 60;
    svm.set_sysvar(&clock);
    let oracle_update = update_oracle_instruction(
        program_id,
        payer.pubkey(),
        config,
        oracle,
        crank_vault,
    );
    send(&mut svm, payer.pubkey(), &[oracle_update], &[&payer])
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(total_staked(&svm, collection.pubkey()), 0);

    let mint_nft = lite_instruction(AnchorInstruction::new_with_bytes(
        program_id,
        &solana_nft_staking_core::instruction::MintNft {
            name: "First Stake".to_string(),
            uri: "https://example.com/asset.json".to_string(),
        }
        .data(),
        solana_nft_staking_core::accounts::MintNft {
            owner: payer.pubkey(),
            asset: asset.pubkey(),
            config,
            collection: collection.pubkey(),
            system_program: system_program::ID,
            core_program: Pubkey::new_from_array(mpl_core::ID.to_bytes()),
        }
        .to_account_metas(None),
    ));
    send(
        &mut svm,
        payer.pubkey(),
        &[mint_nft],
        &[&payer, &asset],
    )
    .unwrap_or_else(|error| panic!("{error}"));

    let stake = lite_instruction(AnchorInstruction::new_with_bytes(
        program_id,
        &solana_nft_staking_core::instruction::Stake {}.data(),
        solana_nft_staking_core::accounts::Stake {
            owner: payer.pubkey(),
            config,
            collection: collection.pubkey(),
            asset: asset.pubkey(),
            stake_record,
            system_program: system_program::ID,
            core_program: Pubkey::new_from_array(mpl_core::ID.to_bytes()),
        }
        .to_account_metas(None),
    ));
    send(&mut svm, payer.pubkey(), &[stake], &[&payer])
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(total_staked(&svm, collection.pubkey()), 1);

    clock.slot = 1_000;
    clock.unix_timestamp += 600;
    svm.set_sysvar(&clock);

    let reward_account = associated_token::get_associated_token_address(
        &payer.pubkey(),
        &reward_mint.pubkey(),
    );
    let wrong_owner_account = associated_token::get_associated_token_address(
        &attacker.pubkey(),
        &reward_mint.pubkey(),
    );
    let wrong_owner_claim = claim_rewards_instruction(
        attacker.pubkey(),
        program_id,
        config,
        asset.pubkey(),
        stake_record,
        reward_mint.pubkey(),
        wrong_owner_account,
    );
    let wrong_owner_error = send(
        &mut svm,
        attacker.pubkey(),
        &[wrong_owner_claim],
        &[&attacker],
    )
    .expect_err("a different wallet must not claim this stake");
    assert!(wrong_owner_error.contains("ConstraintHasOne"), "{wrong_owner_error}");

    let claim = claim_rewards_instruction(
        payer.pubkey(),
        program_id,
        config,
        asset.pubkey(),
        stake_record,
        reward_mint.pubkey(),
        reward_account,
    );
    send(&mut svm, payer.pubkey(), &[claim.clone()], &[&payer])
        .unwrap_or_else(|error| panic!("{error}"));
    let first_claim_balance = reward_balance(&svm, reward_account);
    assert_eq!(first_claim_balance, 1_200);

    svm.expire_blockhash();
    send(&mut svm, payer.pubkey(), &[claim], &[&payer])
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(reward_balance(&svm, reward_account), first_claim_balance);

    let frozen_transfer = core_transfer_instruction(
        asset.pubkey(),
        collection.pubkey(),
        payer.pubkey(),
        recipient.pubkey(),
        oracle,
    );
    let frozen_error = send(&mut svm, payer.pubkey(), &[frozen_transfer], &[&payer])
        .expect_err("a staked asset must reject transfers");
    assert!(
        frozen_error.contains("freeze_delegate.rs") && frozen_error.contains(":Reject"),
        "{frozen_error}"
    );

    clock = svm.get_sysvar();
    clock.slot = 2_000;
    clock.unix_timestamp += 600;
    svm.set_sysvar(&clock);

    let unstake = lite_instruction(AnchorInstruction::new_with_bytes(
        program_id,
        &solana_nft_staking_core::instruction::Unstake {}.data(),
        solana_nft_staking_core::accounts::Unstake {
            owner: payer.pubkey(),
            config,
            collection: collection.pubkey(),
            asset: asset.pubkey(),
            stake_record,
            reward_mint: reward_mint.pubkey(),
            reward_account,
            token_program: anchor_spl::token::ID,
            associated_token_program: associated_token::ID,
            system_program: system_program::ID,
            core_program: Pubkey::new_from_array(mpl_core::ID.to_bytes()),
        }
        .to_account_metas(None),
    ));
    send(&mut svm, payer.pubkey(), &[unstake], &[&payer])
        .unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(reward_balance(&svm, reward_account), 2_400);
    assert_eq!(total_staked(&svm, collection.pubkey()), 0);
    assert!(svm.get_account(&lite_pubkey(stake_record)).is_none());

    svm.expire_blockhash();
    let thawed_transfer = core_transfer_instruction(
        asset.pubkey(),
        collection.pubkey(),
        payer.pubkey(),
        recipient.pubkey(),
        oracle,
    );
    send(&mut svm, payer.pubkey(), &[thawed_transfer], &[&payer])
        .unwrap_or_else(|error| panic!("{error}"));

    let burn_asset = Keypair::new();
    let burn_stake_record = Pubkey::find_program_address(
        &[
            solana_nft_staking_core::constants::STAKE_SEED,
            burn_asset.pubkey().as_ref(),
        ],
        &program_id,
    )
    .0;
    let mint_burn_asset = lite_instruction(AnchorInstruction::new_with_bytes(
        program_id,
        &solana_nft_staking_core::instruction::MintNft {
            name: "Burn Bonus NFT".to_string(),
            uri: "https://example.com/burn.json".to_string(),
        }
        .data(),
        solana_nft_staking_core::accounts::MintNft {
            owner: payer.pubkey(),
            asset: burn_asset.pubkey(),
            config,
            collection: collection.pubkey(),
            system_program: system_program::ID,
            core_program: Pubkey::new_from_array(mpl_core::ID.to_bytes()),
        }
        .to_account_metas(None),
    ));
    send(
        &mut svm,
        payer.pubkey(),
        &[mint_burn_asset],
        &[&payer, &burn_asset],
    )
    .unwrap_or_else(|error| panic!("{error}"));

    let stake_burn_asset = lite_instruction(AnchorInstruction::new_with_bytes(
        program_id,
        &solana_nft_staking_core::instruction::Stake {}.data(),
        solana_nft_staking_core::accounts::Stake {
            owner: payer.pubkey(),
            config,
            collection: collection.pubkey(),
            asset: burn_asset.pubkey(),
            stake_record: burn_stake_record,
            system_program: system_program::ID,
            core_program: Pubkey::new_from_array(mpl_core::ID.to_bytes()),
        }
        .to_account_metas(None),
    ));
    send(&mut svm, payer.pubkey(), &[stake_burn_asset], &[&payer])
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(total_staked(&svm, collection.pubkey()), 1);


    clock.slot = 3_000;
    clock.unix_timestamp = 9 * 60 * 60 - 60;
    svm.set_sysvar(&clock);
    let vault_before_open_crank = svm.get_balance(&lite_pubkey(crank_vault)).unwrap();
    let boundary_update = update_oracle_instruction(
        program_id,
        payer.pubkey(),
        config,
        oracle,
        crank_vault,
    );
    send(&mut svm, payer.pubkey(), &[boundary_update.clone()], &[&payer])
        .unwrap_or_else(|error| panic!("{error}"));
    let vault_after_open_crank = svm.get_balance(&lite_pubkey(crank_vault)).unwrap();
    assert_eq!(
        vault_before_open_crank - vault_after_open_crank,
        solana_nft_staking_core::constants::CRANK_REWARD_LAMPORTS
    );

    svm.expire_blockhash();
    send(&mut svm, payer.pubkey(), &[boundary_update], &[&payer])
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        svm.get_balance(&lite_pubkey(crank_vault)).unwrap(),
        vault_after_open_crank
    );

    let time_restricted_asset = Keypair::new();
    let mint_time_asset = lite_instruction(AnchorInstruction::new_with_bytes(
        program_id,
        &solana_nft_staking_core::instruction::MintNft {
            name: "Time Restricted NFT".to_string(),
            uri: "https://example.com/time.json".to_string(),
        }
        .data(),
        solana_nft_staking_core::accounts::MintNft {
            owner: payer.pubkey(),
            asset: time_restricted_asset.pubkey(),
            config,
            collection: collection.pubkey(),
            system_program: system_program::ID,
            core_program: Pubkey::new_from_array(mpl_core::ID.to_bytes()),
        }
        .to_account_metas(None),
    ));
    send(
        &mut svm,
        payer.pubkey(),
        &[mint_time_asset],
        &[&payer, &time_restricted_asset],
    )
    .unwrap_or_else(|error| panic!("{error}"));

    let outside_hours_transfer = program_transfer_instruction(
        program_id,
        payer.pubkey(),
        config,
        collection.pubkey(),
        time_restricted_asset.pubkey(),
        oracle,
        recipient.pubkey(),
    );
    assert!(send(
        &mut svm,
        payer.pubkey(),
        &[outside_hours_transfer.clone()],
        &[&payer],
    )
    .is_err());

    clock = svm.get_sysvar();
    clock.slot = 4_000;
    clock.unix_timestamp = 9 * 60 * 60 + 5 * 60;
    svm.set_sysvar(&clock);
    svm.expire_blockhash();
    let vault_before_open_hours = svm.get_balance(&lite_pubkey(crank_vault)).unwrap();
    let update_open = update_oracle_instruction(
        program_id,
        payer.pubkey(),
        config,
        oracle,
        crank_vault,
    );
    send(&mut svm, payer.pubkey(), &[update_open], &[&payer])
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        svm.get_balance(&lite_pubkey(crank_vault)).unwrap(),
        vault_before_open_hours
    );

    svm.expire_blockhash();
    let inside_hours_transfer = program_transfer_instruction(
        program_id,
        payer.pubkey(),
        config,
        collection.pubkey(),
        time_restricted_asset.pubkey(),
        oracle,
        recipient.pubkey(),
    );
    send(&mut svm, payer.pubkey(), &[inside_hours_transfer], &[&payer])
        .unwrap_or_else(|error| panic!("{error}"));

    clock = svm.get_sysvar();
    clock.slot = 5_000;
    clock.unix_timestamp = 17 * 60 * 60;
    svm.set_sysvar(&clock);
    let vault_before_close_crank = svm.get_balance(&lite_pubkey(crank_vault)).unwrap();
    let update_close = update_oracle_instruction(
        program_id,
        payer.pubkey(),
        config,
        oracle,
        crank_vault,
    );
    send(&mut svm, payer.pubkey(), &[update_close], &[&payer])
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        vault_before_close_crank - svm.get_balance(&lite_pubkey(crank_vault)).unwrap(),
        solana_nft_staking_core::constants::CRANK_REWARD_LAMPORTS
    );

    let closed_hours_transfer = program_transfer_instruction(
        program_id,
        recipient.pubkey(),
        config,
        collection.pubkey(),
        time_restricted_asset.pubkey(),
        oracle,
        payer.pubkey(),
    );
    assert!(send(
        &mut svm,
        recipient.pubkey(),
        &[closed_hours_transfer],
        &[&recipient],
    )
    .is_err());
    let attacker_reward_account = associated_token::get_associated_token_address(
        &attacker.pubkey(),
        &reward_mint.pubkey(),
    );
    let wrong_owner_burn = lite_instruction(AnchorInstruction::new_with_bytes(
        program_id,
        &solana_nft_staking_core::instruction::BurnStakedNft {}.data(),
        solana_nft_staking_core::accounts::BurnStakedNft {
            owner: attacker.pubkey(),
            config,
            collection: collection.pubkey(),
            asset: burn_asset.pubkey(),
            stake_record: burn_stake_record,
            reward_mint: reward_mint.pubkey(),
            reward_account: attacker_reward_account,
            token_program: anchor_spl::token::ID,
            associated_token_program: associated_token::ID,
            system_program: system_program::ID,
            core_program: Pubkey::new_from_array(mpl_core::ID.to_bytes()),
        }
        .to_account_metas(None),
    ));
    let wrong_burn_error = send(
        &mut svm,
        attacker.pubkey(),
        &[wrong_owner_burn],
        &[&attacker],
    )
    .expect_err("a different wallet must not burn this stake");
    assert!(wrong_burn_error.contains("ConstraintHasOne"), "{wrong_burn_error}");

    let burn = lite_instruction(AnchorInstruction::new_with_bytes(
        program_id,
        &solana_nft_staking_core::instruction::BurnStakedNft {}.data(),
        solana_nft_staking_core::accounts::BurnStakedNft {
            owner: payer.pubkey(),
            config,
            collection: collection.pubkey(),
            asset: burn_asset.pubkey(),
            stake_record: burn_stake_record,
            reward_mint: reward_mint.pubkey(),
            reward_account,
            token_program: anchor_spl::token::ID,
            associated_token_program: associated_token::ID,
            system_program: system_program::ID,
            core_program: Pubkey::new_from_array(mpl_core::ID.to_bytes()),
        }
        .to_account_metas(None),
    ));
    send(&mut svm, payer.pubkey(), &[burn], &[&payer])
        .unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(reward_balance(&svm, reward_account), 102_400);
    assert_eq!(total_staked(&svm, collection.pubkey()), 0);
    let burned_asset = svm
        .get_account(&lite_pubkey(burn_asset.pubkey()))
        .expect("Core keeps an Uninitialized tombstone after burn");
    assert_eq!(burned_asset.data.as_slice(), &[0]);
    assert!(mpl_core::accounts::BaseAssetV1::from_bytes(&burned_asset.data).is_err());
    assert!(svm.get_account(&lite_pubkey(burn_stake_record)).is_none());
}