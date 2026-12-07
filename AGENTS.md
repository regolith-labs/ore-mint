# ore-mint (on-chain program)

Read before changing anything here. The launcher follows the ORE engineering playbook; this file is the repo-local copy of the rules that matter here.

## What this repo is, and is not
Holds mint authority for the ORE token and enforces emission rules: 11 decimals, `MAX_MINT_AMOUNT` 2 ORE, `MIN_SLOTS_BETWEEN_MINT` 150, `MAX_SUPPLY` 3,000,000 ORE. Instructions: Init, MintORE. Only the mining treasury may request a mint.
- `api/` is the published SDK crate `ore-mint-api` (0.1.3), `program/` is the SBF program, `cli/` is the client. Program ID `mintzxW6Kckmeyh1h6Zfdj9QcYgCzhPSGiC8ChZ6fCx`.
- Depends on `steel` 4.0.4 (older than `ore`, `ore-stake`, `ore-lst`, and `ore-liq`, which use 4.0.9). Depended on by `ore`, `ore-stake`, `ore-lst`, `x100-app`.
- It is NOT the HTTP API, the UI, or the framework (`steel`).

## Neighbors: what to change where
| Need | Repo |
|---|---|
| Shared macros, parsers, CPI helpers | `steel` |
| Mining rounds, deploy, claim | `ore` |
| How it appears in the app or API | `x100-app`, `ore-api` |
| Sibling programs (staking, stORE, mint, liquidity) | `ore-stake`, `ore-lst`, `ore-liq` |

## Local build and test
- rustc 1.83.0 (pinned by `rust-toolchain.toml`). `cargo build --locked --workspace` builds the api, program and cli on the host. Use it to check compilation.
- `cargo test --locked --workspace` passes. The only test is the `test_id` that `declare_id!` generates; there are no written tests.
- There is no `localnet.sh` in this repo.
- The README mentions `cargo test-sbf`, but there is no `tests/` directory. Say what you actually ran. Building the SBF binary needs `cargo build-sbf`, which needs the Solana toolchain.

## Risk tier
**High.** On-chain program: funds, rewards or minting. Changes only for a real issue, and any change to instructions, account layouts, constants or math goes to the maintainer as a spec before code. The maintainer upgrades the program; you never do.
Reviewer runs the full panel (`/deslop`, `/thermo-nuclear-code-quality-review`, `/no-comments`, `/blast-radius`, `/interrogate`). Keep the code readable: the maintainer reads it.
- A new `ore-mint-api` version is published by the maintainer only. Every consumer listed above pins to it afterwards.
- Workspace `repository` metadata points at `regolith-labs/ore`. `documentation` points at `https://docs.rs/ore-api/latest/ore_api/`. Leave both unless asked.

## Process for every change
1. Confirm this is the right repo (rule below). Read this file, then the task brief.
2. State the intent and the smallest change that meets it. Prefer deleting to adding. No guard for a state you have not shown is reachable.
3. Interfaces shared with another repo: spec them first (`/architect`). A program change is an interface change for every consumer: the spec goes to the maintainer first.
4. Implement, reusing existing helpers. Run the local commands above and report exactly what you ran.
5. Self-pass on your diff with `/deslop` and `/no-comments`, then open the PR ready for review using `.github/pull_request_template.md`. Title: `type(scope): subject`.
6. Report the PR to whoever launched you, then apply the independent reviewer's findings. Two rounds maximum. PRs opened by the maintainer's coding agents go through an agent review loop run by the launching bot; PRs from human engineers are not part of it.
7. Never merge, deploy, upgrade a program or publish a crate. The maintainer does that.
8. If the change needs a new crate version published, stop and tell the launcher which crate and version. The maintainer publishes, then you update the pin.

## Wrong-repo rule
If the task needs a change that belongs in another repo (see the neighbors above), stop. Change nothing, and report to the launcher: the repo you think is right and why. Do not "just fix it here".

## Report back
When you open the PR, tell the launcher: PR link, tier, two-sentence summary, net lines changed, the commands you ran and their result, and anything unproven. After review, add the verdict and round count. Keep it short: link first, evidence second, no pasted code.

Never write the maintainer's real name in PR titles, descriptions, commits, branch names, code, comments or docs. Write "the maintainer" or "@HardhatChad".
