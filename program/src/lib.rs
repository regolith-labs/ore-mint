mod init;
mod mint_ore;

use init::*;
use mint_ore::*;

use ore_mint_api::instruction::*;
use solana_security_txt::security_txt;
use steel::*;

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    data: &[u8],
) -> ProgramResult {
    let (ix, data) = parse_instruction(&ore_mint_api::ID, program_id, data)?;

    match ix {
        OreMintInstruction::Init => process_init(accounts, data)?,
        OreMintInstruction::MintORE => process_mint_ore(accounts, data)?,
    }

    Ok(())
}

entrypoint!(process_instruction);

#[cfg(test)]
mod policy_tests {
    use ore_mint_api::{
        consts::{
            AUTHORITY, MAX_MINT_AMOUNT, MAX_SUPPLY, MINT_ADDRESS, MIN_SLOTS_BETWEEN_MINT, ONE_ORE,
            TOKEN_DECIMALS, TREASURY_ADDRESS,
        },
        error::OreMintError,
        instruction::OreMintInstruction,
        state::{Authority, OreAccount},
        ID,
    };

    /// These literals are repeated by `program/svm-tests`, which executes the
    /// compiled program. This test fails if the source constants move away
    /// from the policy that suite checks.
    #[test]
    fn stated_policy_matches_the_svm_suite() {
        assert_eq!(
            ID.to_string(),
            "mintzxW6Kckmeyh1h6Zfdj9QcYgCzhPSGiC8ChZ6fCx"
        );
        assert_eq!(
            MINT_ADDRESS.to_string(),
            "oreoU2P8bN6jkk3jbaiVxYnG1dCXcYxwhwyK9jSybcp"
        );
        assert_eq!(
            TREASURY_ADDRESS.to_string(),
            "45db2FSR4mcXdSVVZbKbwojU6uYDpMyhpEi7cC8nHaWG"
        );
        assert_eq!(AUTHORITY, b"authority");
        assert_eq!(TOKEN_DECIMALS, 11);
        assert_eq!(ONE_ORE, 10u64.pow(TOKEN_DECIMALS as u32));
        assert_eq!(MAX_MINT_AMOUNT, 2 * ONE_ORE);
        assert_eq!(MAX_SUPPLY, 3_000_000 * ONE_ORE);
        assert_eq!(MIN_SLOTS_BETWEEN_MINT, 150);
        assert_eq!(OreAccount::Authority as u8, 100);
        assert_eq!(8 + std::mem::size_of::<Authority>(), 16);
        assert_eq!(OreMintInstruction::Init as u8, 0);
        assert_eq!(OreMintInstruction::MintORE as u8, 1);
        assert_eq!(OreMintError::MaxAmountExceeded as u32, 0);
        assert_eq!(OreMintError::MaxSupplyExceeded as u32, 1);
        assert_eq!(OreMintError::MintFrequencyExceeded as u32, 2);
    }
}

security_txt! {
    name: "ORE Mint",
    project_url: "https://ore.supply",
    contacts: "email:hardhatchad@gmail.com,discord:hardhatchad",
    policy: "https://github.com/regolith-labs/ore-mint/blob/master/SECURITY.md",
    preferred_languages: "en",
    source_code: "https://github.com/regolith-labs/ore-mint"
}
