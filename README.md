# ORE Mint

ORE Mint manages the mint authority of the ORE token and secures emissions rules.


## API
- [`Consts`](api/src/consts.rs) – Program constants.
- [`Error`](api/src/error.rs) – Custom program errors.
- [`Instruction`](api/src/instruction.rs) – Declared instructions and arguments.

## Instructions

- [`MintORE`](program/src/mint_ore.rs) - Mints new ORE tokens to the treasury.

## State
- [`Authority`](api/src/state/authority.rs) - Holds the mint authority.


## Tests

The integration tests execute the compiled program together with the SPL Token program. They cover initialization, the treasury signer, the 2 ORE mint cap, the 3,000,000 ORE supply cap, the 150-slot gap, and rejected substitutions of the mint, destination, token program, and authority.

From the repository root:

```
cargo test-sbf -p ore-mint-program
```

For line coverage, use llvm-cov:

```
cargo llvm-cov
```
