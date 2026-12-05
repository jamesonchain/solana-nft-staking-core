# NFT Staking Core

This project teaches NFT staking on Solana.
It uses Anchor and Metaplex Core.
LiteSVM runs the program tests.

## Instructions

`create_collection` creates the Core collection, reward mint, statistics attribute, Oracle adapter, and crank vault.
`mint_nft` creates a Core NFT with freeze and burn delegates controlled by the config PDA.
`stake` checks the NFT owner, freezes the NFT, creates a stake record, and increments the collection count.
`claim_rewards` mints rewards for the time since the last claim and keeps the NFT staked.
`unstake` pays rewards since the last claim, thaws the NFT, closes the stake record, and decrements the collection count.
`burn_staked_nft` pays a one time bonus, thaws and burns the NFT, closes the stake record, and decrements the collection count.
`update_oracle` stores whether transfers are open and pays a caller near an opening or closing boundary.
`transfer_nft` transfers through Core and passes the collection Oracle account for validation.

## Tests

Run `NO_DNA=1 anchor build` to build the program.
Run `NO_DNA=1 anchor test` to build and run the LiteSVM tests.
The tests load the Metaplex Core program from `fixtures/mpl_core.so`.

## Notes

Passed. The final local build succeeded. The LiteSVM suite reported one passed test and zero failed tests.
Passed. The test checks staking, claims, owner rejection, freeze and thaw behavior, burn rewards, collection statistics, Oracle transfer windows, and crank payments.
Partial. Metaplex Core leaves a one byte Uninitialized tombstone after a burn. The address remains in LiteSVM account storage, but it no longer decodes as an NFT.
Partial. The crank vault receives fixed initial funding when the collection is created. There is no vault refill instruction.
Not finished. No requested instruction remains unfinished.