//! Executes the compiled ORE Mint program against the SPL Token program.
//!
//! Run with `cargo test-sbf -p ore-mint-program` so the `.so` is built and
//! `SBF_OUT_DIR` points at it. Mollusk marks the treasury as a signer without
//! a private key, which a normal banks client cannot do for that fixed address.

use {
    mollusk_svm::{
        result::{InstructionResult, ProgramResult},
        Mollusk,
    },
    mollusk_svm_programs_token::token,
    solana_account::Account,
    solana_instruction::{AccountMeta, Instruction},
    solana_program::{program_option::COption, program_pack::Pack, pubkey::Pubkey as SplPubkey},
    solana_program_error::ProgramError,
    solana_pubkey::Pubkey,
    solana_rent::Rent,
    spl_token::state::{Account as TokenAccount, AccountState, Mint},
};

const PROGRAM_ID: &str = "mintzxW6Kckmeyh1h6Zfdj9QcYgCzhPSGiC8ChZ6fCx";
const MINT_ADDRESS: &str = "oreoU2P8bN6jkk3jbaiVxYnG1dCXcYxwhwyK9jSybcp";
const TREASURY_ADDRESS: &str = "45db2FSR4mcXdSVVZbKbwojU6uYDpMyhpEi7cC8nHaWG";
const AUTHORITY_SEED: &[u8] = b"authority";
const TOKEN_DECIMALS: u8 = 11;
const ONE_ORE: u64 = 100_000_000_000;
const MAX_MINT_AMOUNT: u64 = 2 * ONE_ORE;
const MAX_SUPPLY: u64 = 3_000_000 * ONE_ORE;
const AUTHORITY_DISCRIMINATOR: u8 = 100;
const AUTHORITY_SIZE: usize = 16;
const ERR_MAX_AMOUNT: u32 = 0;
const ERR_MAX_SUPPLY: u32 = 1;
const ERR_FREQUENCY: u32 = 2;

fn pk(bytes: [u8; 32]) -> Pubkey {
    Pubkey::new_from_array(bytes)
}

fn parse_pk(value: &str) -> Pubkey {
    value.parse().unwrap()
}

fn spl_pk(pubkey: &Pubkey) -> SplPubkey {
    SplPubkey::new_from_array(pubkey.to_bytes())
}

fn program_id() -> Pubkey {
    parse_pk(PROGRAM_ID)
}

fn treasury() -> Pubkey {
    parse_pk(TREASURY_ADDRESS)
}

fn mint_address() -> Pubkey {
    parse_pk(MINT_ADDRESS)
}

fn authority() -> Pubkey {
    Pubkey::find_program_address(&[AUTHORITY_SEED], &program_id()).0
}

fn ata() -> Pubkey {
    let associated = spl_associated_token_account::get_associated_token_address(
        &spl_pk(&treasury()),
        &spl_pk(&mint_address()),
    );
    Pubkey::new_from_array(associated.to_bytes())
}

fn token_program_id() -> Pubkey {
    Pubkey::new_from_array(spl_token::ID.to_bytes())
}

fn mint_data(amount: u64) -> Vec<u8> {
    let mut data = vec![1];
    data.extend_from_slice(&amount.to_le_bytes());
    data
}

fn rent_exempt(space: usize) -> u64 {
    Rent::default().minimum_balance(space)
}

fn owned(owner: Pubkey, data: Vec<u8>, lamports: u64) -> Account {
    Account {
        lamports,
        data,
        owner,
        executable: false,
        rent_epoch: 0,
    }
}

fn authority_account(last_mint_at: u64) -> Account {
    let mut data = vec![0; AUTHORITY_SIZE];
    data[0] = AUTHORITY_DISCRIMINATOR;
    data[8..16].copy_from_slice(&last_mint_at.to_le_bytes());
    let lamports = rent_exempt(data.len());
    owned(program_id(), data, lamports)
}

fn mint_account(supply: u64, mint_authority: &Pubkey) -> Account {
    let state = Mint {
        mint_authority: COption::Some(spl_pk(mint_authority)),
        supply,
        decimals: TOKEN_DECIMALS,
        is_initialized: true,
        freeze_authority: COption::None,
    };
    let mut data = vec![0; Mint::LEN];
    Mint::pack(state, &mut data).unwrap();
    let lamports = rent_exempt(data.len());
    owned(token_program_id(), data, lamports)
}

fn token_account(amount: u64) -> Account {
    let state = TokenAccount {
        mint: spl_pk(&mint_address()),
        owner: spl_pk(&treasury()),
        amount,
        delegate: COption::None,
        state: AccountState::Initialized,
        is_native: COption::None,
        delegated_amount: 0,
        close_authority: COption::None,
    };
    let mut data = vec![0; TokenAccount::LEN];
    TokenAccount::pack(state, &mut data).unwrap();
    let lamports = rent_exempt(data.len());
    owned(token_program_id(), data, lamports)
}

fn harness() -> Mollusk {
    let mut mollusk = Mollusk::new(&program_id(), "ore_mint");
    token::add_program(&mut mollusk);
    mollusk
}

fn ix(data: Vec<u8>, accounts: Vec<AccountMeta>) -> Instruction {
    Instruction {
        program_id: program_id(),
        accounts,
        data,
    }
}

fn mint_ix(
    amount: u64,
    signer: Pubkey,
    signer_signs: bool,
    authority_key: Pubkey,
    mint_key: Pubkey,
    destination: Pubkey,
    token_program: Pubkey,
) -> Instruction {
    ix(
        mint_data(amount),
        vec![
            AccountMeta::new(signer, signer_signs),
            AccountMeta::new(authority_key, false),
            AccountMeta::new(mint_key, false),
            AccountMeta::new(destination, false),
            AccountMeta::new_readonly(token_program, false),
        ],
    )
}

struct MintWorld {
    signer: Pubkey,
    signer_signs: bool,
    authority_key: Pubkey,
    authority: Account,
    mint_key: Pubkey,
    mint: Account,
    destination: Pubkey,
    destination_account: Account,
    token_program: Pubkey,
    token_program_account: Account,
}

impl MintWorld {
    fn ready(supply: u64, last_mint_at: u64) -> Self {
        let (token_program, token_program_account) = token::keyed_account();
        Self {
            signer: treasury(),
            signer_signs: true,
            authority_key: authority(),
            authority: authority_account(last_mint_at),
            mint_key: mint_address(),
            mint: mint_account(supply, &authority()),
            destination: ata(),
            destination_account: token_account(0),
            token_program,
            token_program_account,
        }
    }

    fn accounts(&self) -> Vec<(Pubkey, Account)> {
        vec![
            (
                self.signer,
                owned(self.system_owner(), vec![], 1_000_000_000),
            ),
            (self.authority_key, self.authority.clone()),
            (self.mint_key, self.mint.clone()),
            (self.destination, self.destination_account.clone()),
            (self.token_program, self.token_program_account.clone()),
        ]
    }

    fn system_owner(&self) -> Pubkey {
        mollusk_svm::program::keyed_account_for_system_program().0
    }

    fn instruction(&self, amount: u64) -> Instruction {
        mint_ix(
            amount,
            self.signer,
            self.signer_signs,
            self.authority_key,
            self.mint_key,
            self.destination,
            self.token_program,
        )
    }
}

fn assert_success(result: &InstructionResult) {
    assert_eq!(result.program_result, ProgramResult::Success, "{result:?}");
}

fn assert_failure(result: &InstructionResult, expected: ProgramError) {
    assert_eq!(
        result.program_result,
        ProgramResult::Failure(expected),
        "{result:?}"
    );
}

fn custom(code: u32) -> ProgramError {
    ProgramError::Custom(code)
}

fn supply_of(account: &Account) -> u64 {
    Mint::unpack(&account.data).unwrap().supply
}

fn balance_of(account: &Account) -> u64 {
    TokenAccount::unpack(&account.data).unwrap().amount
}

fn last_mint_at(account: &Account) -> u64 {
    u64::from_le_bytes(account.data[8..16].try_into().unwrap())
}

fn run_mint(mollusk: &mut Mollusk, slot: u64, world: &MintWorld, amount: u64) -> InstructionResult {
    mollusk.warp_to_slot(slot);
    mollusk.process_instruction(&world.instruction(amount), &world.accounts())
}

#[test]
fn init_records_the_current_slot_on_the_authority_pda() {
    let mut mollusk = harness();
    let slot = 42;
    mollusk.warp_to_slot(slot);

    let payer = pk([7; 32]);
    let (system_program, system_account) = mollusk_svm::program::keyed_account_for_system_program();
    let payer_account = owned(system_program, vec![], 1_000_000_000);
    let authority_account = owned(system_program, vec![], 0);
    let instruction = ix(
        vec![0],
        vec![
            AccountMeta::new(payer, true),
            AccountMeta::new(authority(), false),
            AccountMeta::new_readonly(system_program, false),
        ],
    );

    let result = mollusk.process_instruction(
        &instruction,
        &[
            (payer, payer_account),
            (authority(), authority_account),
            (system_program, system_account),
        ],
    );
    assert_success(&result);

    let created = result.get_account(&authority()).unwrap();
    assert_eq!(created.owner, program_id());
    assert_eq!(created.data.len(), AUTHORITY_SIZE);
    assert_eq!(created.data[0], AUTHORITY_DISCRIMINATOR);
    assert_eq!(&created.data[1..8], &[0; 7]);
    assert_eq!(last_mint_at(created), slot);
    assert_eq!(created.lamports, rent_exempt(AUTHORITY_SIZE));
    assert_eq!(
        result.get_account(&payer).unwrap().lamports,
        1_000_000_000 - rent_exempt(AUTHORITY_SIZE)
    );
}

#[test]
fn init_rejects_a_second_call_a_missing_signature_and_the_wrong_address() {
    let mut mollusk = harness();
    mollusk.warp_to_slot(10);
    let payer = pk([7; 32]);
    let (system_program, system_account) = mollusk_svm::program::keyed_account_for_system_program();
    let payer_account = owned(system_program, vec![], 1_000_000_000);

    let init = |authority_key: Pubkey, authority_account: Account, signs: bool| {
        let instruction = ix(
            vec![0],
            vec![
                AccountMeta::new(payer, signs),
                AccountMeta::new(authority_key, false),
                AccountMeta::new_readonly(system_program, false),
            ],
        );
        mollusk.process_instruction(
            &instruction,
            &[
                (payer, payer_account.clone()),
                (authority_key, authority_account),
                (system_program, system_account.clone()),
            ],
        )
    };

    let created = init(authority(), owned(system_program, vec![], 0), true);
    assert_success(&created);

    let again = init(
        authority(),
        created.get_account(&authority()).unwrap().clone(),
        true,
    );
    assert_failure(&again, ProgramError::AccountAlreadyInitialized);

    let unsigned = init(authority(), owned(system_program, vec![], 0), false);
    assert_failure(&unsigned, ProgramError::MissingRequiredSignature);

    let wrong_address = pk([9; 32]);
    let wrong = init(wrong_address, owned(system_program, vec![], 0), true);
    assert_failure(&wrong, ProgramError::InvalidSeeds);
}

#[test]
fn treasury_can_mint_the_maximum_amount_after_the_required_gap() {
    let mut mollusk = harness();
    let world = MintWorld::ready(0, 1_000);
    let result = run_mint(&mut mollusk, 1_150, &world, MAX_MINT_AMOUNT);
    assert_success(&result);
    assert_eq!(
        supply_of(result.get_account(&world.mint_key).unwrap()),
        MAX_MINT_AMOUNT
    );
    assert_eq!(
        balance_of(result.get_account(&world.destination).unwrap()),
        MAX_MINT_AMOUNT
    );
    assert_eq!(
        last_mint_at(result.get_account(&world.authority_key).unwrap()),
        1_150
    );
}

#[test]
fn mint_rejects_one_base_unit_over_the_per_mint_cap() {
    let mut mollusk = harness();
    let world = MintWorld::ready(0, 1_000);
    let result = run_mint(&mut mollusk, 1_150, &world, MAX_MINT_AMOUNT + 1);
    assert_failure(&result, custom(ERR_MAX_AMOUNT));
    assert_eq!(supply_of(result.get_account(&world.mint_key).unwrap()), 0);
    assert_eq!(
        last_mint_at(result.get_account(&world.authority_key).unwrap()),
        1_000
    );
}

#[test]
fn mint_accepts_the_last_remaining_supply_and_rejects_one_more() {
    let mut mollusk = harness();
    let supply = MAX_SUPPLY - 1;
    let world = MintWorld::ready(supply, 1_000);

    let exact = run_mint(&mut mollusk, 1_150, &world, 1);
    assert_success(&exact);
    assert_eq!(
        supply_of(exact.get_account(&world.mint_key).unwrap()),
        MAX_SUPPLY
    );

    let over = run_mint(&mut mollusk, 1_150, &world, 2);
    assert_failure(&over, custom(ERR_MAX_SUPPLY));
    assert_eq!(
        supply_of(over.get_account(&world.mint_key).unwrap()),
        supply
    );
}

#[test]
fn mint_rejects_any_positive_amount_once_supply_is_capped_or_overflowed() {
    let mut mollusk = harness();

    let capped = MintWorld::ready(MAX_SUPPLY, 1_000);
    let at_cap = run_mint(&mut mollusk, 1_150, &capped, 1);
    assert_failure(&at_cap, custom(ERR_MAX_SUPPLY));
    assert_eq!(
        supply_of(at_cap.get_account(&capped.mint_key).unwrap()),
        MAX_SUPPLY
    );

    let overflowed = MintWorld::ready(u64::MAX, 1_000);
    let overflow = run_mint(&mut mollusk, 1_150, &overflowed, 1);
    assert_failure(&overflow, custom(ERR_MAX_SUPPLY));
    assert_eq!(
        supply_of(overflow.get_account(&overflowed.mint_key).unwrap()),
        u64::MAX
    );
}

#[test]
fn supply_cap_holds_across_successful_mints() {
    let mut mollusk = harness();
    let mut world = MintWorld::ready(MAX_SUPPLY - MAX_MINT_AMOUNT, 1_000);

    let first = run_mint(&mut mollusk, 1_150, &world, MAX_MINT_AMOUNT);
    assert_success(&first);
    world.mint = first.get_account(&world.mint_key).unwrap().clone();
    world.destination_account = first.get_account(&world.destination).unwrap().clone();
    world.authority = first.get_account(&world.authority_key).unwrap().clone();

    let second = run_mint(&mut mollusk, 1_300, &world, 1);
    assert_failure(&second, custom(ERR_MAX_SUPPLY));
    assert_eq!(
        supply_of(second.get_account(&world.mint_key).unwrap()),
        MAX_SUPPLY
    );
    assert_eq!(
        last_mint_at(second.get_account(&world.authority_key).unwrap()),
        1_150
    );
}

#[test]
fn cooldown_is_150_slots_and_a_clock_behind_the_last_mint_cannot_mint() {
    let mut mollusk = harness();
    let world = MintWorld::ready(0, 1_000);

    let too_soon = run_mint(&mut mollusk, 1_149, &world, 1);
    assert_failure(&too_soon, custom(ERR_FREQUENCY));

    let exact = run_mint(&mut mollusk, 1_150, &world, 1);
    assert_success(&exact);

    let behind = run_mint(&mut mollusk, 999, &world, 1);
    assert_failure(&behind, custom(ERR_FREQUENCY));
    assert_eq!(supply_of(behind.get_account(&world.mint_key).unwrap()), 0);
    assert_eq!(
        last_mint_at(behind.get_account(&world.authority_key).unwrap()),
        1_000
    );
}

#[test]
fn two_mints_accumulate_only_after_another_150_slots() {
    let mut mollusk = harness();
    let mut world = MintWorld::ready(0, 1_000);

    let first = run_mint(&mut mollusk, 1_150, &world, ONE_ORE);
    assert_success(&first);
    world.mint = first.get_account(&world.mint_key).unwrap().clone();
    world.destination_account = first.get_account(&world.destination).unwrap().clone();
    world.authority = first.get_account(&world.authority_key).unwrap().clone();

    let early = run_mint(&mut mollusk, 1_299, &world, ONE_ORE);
    assert_failure(&early, custom(ERR_FREQUENCY));
    assert_eq!(
        supply_of(early.get_account(&world.mint_key).unwrap()),
        ONE_ORE
    );

    let second = run_mint(&mut mollusk, 1_300, &world, ONE_ORE);
    assert_success(&second);
    assert_eq!(
        supply_of(second.get_account(&world.mint_key).unwrap()),
        2 * ONE_ORE
    );
    assert_eq!(
        balance_of(second.get_account(&world.destination).unwrap()),
        2 * ONE_ORE
    );
    assert_eq!(
        last_mint_at(second.get_account(&world.authority_key).unwrap()),
        1_300
    );
}

#[test]
fn zero_amount_mints_nothing_and_still_starts_the_cooldown() {
    let mut mollusk = harness();
    let mut world = MintWorld::ready(0, 1_000);

    let zero = run_mint(&mut mollusk, 1_150, &world, 0);
    assert_success(&zero);
    assert_eq!(supply_of(zero.get_account(&world.mint_key).unwrap()), 0);
    assert_eq!(balance_of(zero.get_account(&world.destination).unwrap()), 0);
    assert_eq!(
        last_mint_at(zero.get_account(&world.authority_key).unwrap()),
        1_150
    );

    world.authority = zero.get_account(&world.authority_key).unwrap().clone();
    let follow_up = run_mint(&mut mollusk, 1_151, &world, 1);
    assert_failure(&follow_up, custom(ERR_FREQUENCY));
}

#[test]
fn a_failed_token_mint_does_not_move_the_cooldown_or_supply() {
    let mut mollusk = harness();
    let mut world = MintWorld::ready(50, 1_000);
    // The mint authority is not this program's PDA, so SPL Token rejects the CPI
    // after this program has already written last_mint_at in memory.
    world.mint = mint_account(50, &treasury());

    let result = run_mint(&mut mollusk, 1_150, &world, 1);
    assert!(result.program_result.is_err(), "{result:?}");
    assert_eq!(supply_of(result.get_account(&world.mint_key).unwrap()), 50);
    assert_eq!(
        balance_of(result.get_account(&world.destination).unwrap()),
        0
    );
    assert_eq!(
        last_mint_at(result.get_account(&world.authority_key).unwrap()),
        1_000
    );
}

#[test]
fn only_the_treasury_signature_can_request_a_mint() {
    let mut mollusk = harness();

    let mut stranger = MintWorld::ready(0, 1_000);
    stranger.signer = pk([4; 32]);
    let wrong_signer = run_mint(&mut mollusk, 1_150, &stranger, 1);
    assert_failure(&wrong_signer, ProgramError::InvalidAccountData);
    assert_eq!(
        supply_of(wrong_signer.get_account(&stranger.mint_key).unwrap()),
        0
    );

    let mut unsigned = MintWorld::ready(0, 1_000);
    unsigned.signer_signs = false;
    let missing_sig = run_mint(&mut mollusk, 1_150, &unsigned, 1);
    assert_failure(&missing_sig, ProgramError::MissingRequiredSignature);
    assert_eq!(
        supply_of(missing_sig.get_account(&unsigned.mint_key).unwrap()),
        0
    );
}

#[test]
fn substituted_mint_destination_token_program_or_authority_cannot_mint() {
    let mut mollusk = harness();
    let slot = 1_150;

    let mut wrong_mint = MintWorld::ready(0, 1_000);
    wrong_mint.mint_key = pk([5; 32]);
    let wrong_mint_result = run_mint(&mut mollusk, slot, &wrong_mint, 1);
    assert_failure(&wrong_mint_result, ProgramError::InvalidAccountData);

    let mut wrong_destination = MintWorld::ready(0, 1_000);
    wrong_destination.destination = pk([6; 32]);
    let wrong_destination_result = run_mint(&mut mollusk, slot, &wrong_destination, 1);
    assert_failure(&wrong_destination_result, ProgramError::InvalidAccountData);
    assert_eq!(
        supply_of(
            wrong_destination_result
                .get_account(&wrong_destination.mint_key)
                .unwrap()
        ),
        0
    );

    let mut wrong_program = MintWorld::ready(0, 1_000);
    let (system_program, system_account) = mollusk_svm::program::keyed_account_for_system_program();
    wrong_program.token_program = system_program;
    wrong_program.token_program_account = system_account;
    let wrong_program_result = run_mint(&mut mollusk, slot, &wrong_program, 1);
    assert_failure(&wrong_program_result, ProgramError::InvalidAccountData);
    assert_eq!(
        supply_of(
            wrong_program_result
                .get_account(&wrong_program.mint_key)
                .unwrap()
        ),
        0
    );

    let mut lookalike = MintWorld::ready(0, 1_000);
    lookalike.authority_key = pk([8; 32]);
    lookalike.authority.lamports = rent_exempt(AUTHORITY_SIZE);
    let lookalike_result = run_mint(&mut mollusk, slot, &lookalike, 1);
    assert!(
        lookalike_result.program_result.is_err(),
        "{lookalike_result:?}"
    );
    assert_eq!(
        supply_of(lookalike_result.get_account(&lookalike.mint_key).unwrap()),
        0
    );
    assert_eq!(
        last_mint_at(
            lookalike_result
                .get_account(&lookalike.authority_key)
                .unwrap()
        ),
        1_000
    );
}

#[test]
fn malformed_instruction_data_and_missing_accounts_are_rejected() {
    let mut mollusk = harness();
    mollusk.warp_to_slot(1_150);
    let world = MintWorld::ready(0, 1_000);

    let unknown = ix(vec![9], world.instruction(1).accounts);
    let unknown_result = mollusk.process_instruction(&unknown, &world.accounts());
    assert_failure(&unknown_result, ProgramError::InvalidInstructionData);

    let truncated = ix(vec![1, 1, 2, 3], world.instruction(1).accounts);
    let truncated_result = mollusk.process_instruction(&truncated, &world.accounts());
    assert_failure(&truncated_result, ProgramError::InvalidInstructionData);

    let mut short = world.instruction(1);
    short.accounts.pop();
    let accounts = world.accounts()[..4].to_vec();
    let short_result = mollusk.process_instruction(&short, &accounts);
    assert_failure(&short_result, ProgramError::NotEnoughAccountKeys);
}

#[test]
fn init_then_mint_obeys_the_cooldown_created_by_init() {
    let mut mollusk = harness();
    let payer = pk([7; 32]);
    let (system_program, system_account) = mollusk_svm::program::keyed_account_for_system_program();
    mollusk.warp_to_slot(500);

    let init_result = mollusk.process_instruction(
        &ix(
            vec![0],
            vec![
                AccountMeta::new(payer, true),
                AccountMeta::new(authority(), false),
                AccountMeta::new_readonly(system_program, false),
            ],
        ),
        &[
            (payer, owned(system_program, vec![], 1_000_000_000)),
            (authority(), owned(system_program, vec![], 0)),
            (system_program, system_account),
        ],
    );
    assert_success(&init_result);

    let mut world = MintWorld::ready(0, 0);
    world.authority = init_result.get_account(&authority()).unwrap().clone();

    let early = run_mint(&mut mollusk, 649, &world, 1);
    assert_failure(&early, custom(ERR_FREQUENCY));

    let ready = run_mint(&mut mollusk, 650, &world, 1);
    assert_success(&ready);
    assert_eq!(supply_of(ready.get_account(&world.mint_key).unwrap()), 1);
    assert_eq!(
        balance_of(ready.get_account(&world.destination).unwrap()),
        1
    );
    assert_eq!(
        last_mint_at(ready.get_account(&world.authority_key).unwrap()),
        650
    );
}
