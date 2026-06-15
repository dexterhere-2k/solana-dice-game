# Dice Game (Solana / Anchor)

A two-player dice betting program on Solana. The player picks a target roll
and posts a bet, the house resolves the roll on-chain in a separate
instruction in the same transaction, and the program pays the player out of
a vault PDA when the resolved roll is below the target. A 1.5% edge is taken
on every winning payout.

The project is a single Anchor workspace: one on-chain program under
`programs/anchor-1-dice-game/`, a TypeScript integration suite under
`tests/`, and the standard migration / config files at the workspace root.

## How the game works

1. **Initialize** — the house funds a vault PDA (`["vault", house]`). All
   payouts come out of this account.
2. **Place a bet** — the player picks a target `roll` (between 1 and 99) and
   deposits `amount` lamports (at least 0.01 SOL) into the vault. A `Bet`
   account PDA is created from `["bet", vault, player, seed]`.
3. **Submit roll + resolve** — the house builds a single transaction
   containing two instructions:
   - `submit_roll(roll: u8)` — a no-op on-chain. Its job is to put a
     verifiable, well-shaped instruction into the transaction at index 0.
   - `resolve_bet()` — uses the instructions sysvar to read the `submit_roll`
     instruction that came before it, verifies it was signed by the house
     and references the same bet, and then either pays the player from the
     vault or closes the bet without paying out. In both cases the `Bet`
     account is closed and its rent is returned to the player.
4. **Refund** — if the house never resolves the bet, the player can call
   `refund_bet` after 1000 slots have elapsed to reclaim their deposit and
   rent.

## Why submit_roll + introspection (design notes)

A naive version of this game has the house sign the resolved roll with an
Ed25519 key off-chain and the program verifies that signature against the
Ed25519 native program. That works, but it forces the house to manage a
signing key for every roll, and it makes the off-chain client a bit heavier.

This program takes a different approach. It defines its own `submit_roll`
instruction; the house just calls it as the first instruction of the
transaction. `resolve_bet` reads that instruction back out of the
instructions sysvar, checks the discriminator, checks the signer, and
checks that the bet account matches. The house still has to sign the
transaction, but it doesn't need a separate signing key, and the off-chain
flow is just "build a tx with two instructions."

Tradeoff: this only works when `submit_roll` and `resolve_bet` land in the
same transaction, which is what we want for a dice game anyway.

## Program instructions

| Instruction   | Signer    | What it does                                                                 |
|---------------|-----------|------------------------------------------------------------------------------|
| `initialize`  | house     | Funds the vault PDA with `amount` lamports.                                  |
| `place_bet`   | player    | Creates a `Bet` PDA and deposits `amount` lamports into the vault.            |
| `submit_roll` | house     | No-op on-chain. Carries the resolved `roll: u8` to be read by `resolve_bet`. |
| `resolve_bet` | house     | Reads `submit_roll` via introspection, pays the player if they won, closes.  |
| `refund_bet`  | player    | Returns the deposit + rent to the player once 1000 slots have elapsed.       |

## Account layout

### PDAs

| Account | Seeds                                     | Owner      |
|---------|-------------------------------------------|------------|
| `vault` | `["vault", house]`                        | system     |
| `bet`   | `["bet", vault, player, seed (le bytes)]` | the program |

### `Bet` state

| Field    | Type     | Description                                       |
|----------|----------|---------------------------------------------------|
| `player` | `Pubkey` | the bettor                                        |
| `seed`   | `u128`   | client-supplied; makes the PDA unique             |
| `slot`   | `u64`    | slot at which the bet was placed                  |
| `amount` | `u64`    | bet amount in lamports                            |
| `roll`   | `u8`     | target roll — player wins if `roll > resolved`    |
| `bump`   | `u8`     | PDA bump                                          |

## Payout math

If `bet.roll > resolved_roll`, the player wins:

```
payout = bet.amount * (10_000 - HOUSE_EDGE_BASIS_POINTS) / (bet.roll - 1) / 100
```

`HOUSE_EDGE_BASIS_POINTS` is `150`, so the effective house edge is 1.5%.
Lower target rolls (closer to 1) are harder to hit, so the multiplier is
larger. A bet of 0.01 SOL on roll = 50 pays out roughly
`0.01 * 9850 / 49 / 100` SOL ≈ `0.00201` SOL when the resolved roll is
between 1 and 49.

## Error codes

| Error                          | Meaning                                                                |
|--------------------------------|------------------------------------------------------------------------|
| `BumpError`                    | PDA bump derivation failed                                             |
| `Overflow`                     | Arithmetic overflow in payout math                                    |
| `MinimumBet` / `MaximumBet`    | Bet amount out of range                                               |
| `MinimumRoll` / `MaximumRoll`  | Target roll out of range (must be in 1..=99)                          |
| `TimeoutNotReached`            | `refund_bet` called before 1000 slots have elapsed                    |
| `InvalidIntrospectedProgram`   | Instruction at index 0 does not target this program                   |
| `InvalidIntrospectedInstruction` | Instruction at index 0 is not a valid `submit_roll` call             |
| `InvalidRollSigner`            | The `house` account in the introspected `submit_roll` doesn't sign     |
| `BetMismatch`                  | The `bet` account in the introspected `submit_roll` doesn't match     |
| `InvalidRollValue`             | The submitted `roll` byte is not in `1..=100`                          |

## Prerequisites

- Rust `1.89.0` (pinned via `rust-toolchain.toml`)
- Solana CLI `>= 1.18`
- Anchor CLI `0.31.x`
- Node.js `>= 20`, Yarn `1.x`
- A local Solana validator (`solana-test-validator`) for `anchor test`

## Build and test

```bash
yarn install
anchor build
anchor test            # spins up a local validator and runs the integration suite
```

The integration suite lives in `tests/anchor-1-dice-game.ts` and covers:
placing a bet, resolving a winning bet (payout + rent refund, account
closure), resolving a losing bet (no payout, rent still refunded), rejecting
`resolve_bet` when the introspected `submit_roll` was signed by a non-house
account, and rejecting `refund_bet` before the timeout has elapsed.

## Project layout

```
.
├── Anchor.toml
├── Cargo.toml
├── Cargo.lock
├── package.json
├── tsconfig.json
├── rust-toolchain.toml
├── yarn.lock
├── migrations/
│   └── deploy.ts
├── programs/
│   └── anchor-1-dice-game/
│       ├── Cargo.toml
│       ├── src/
│       │   ├── lib.rs
│       │   ├── state.rs
│       │   ├── error.rs
│       │   ├── constants.rs
│       │   ├── instructions.rs
│       │   └── instructions/
│       │       ├── initialize.rs
│       │       ├── place_bet.rs
│       │       ├── submit_roll.rs
│       │       ├── resolve_bet.rs
│       │       └── refund_bet.rs
│       └── tests/
│           └── test_initialize.rs
└── tests/
    └── anchor-1-dice-game.ts
```

## Configuration

The on-chain program ID is declared in `programs/anchor-1-dice-game/src/lib.rs`
and mirrored in `Anchor.toml` under `[programs.localnet]`. If you regenerate
the program keypair (`anchor keys sync`), update both files in the same
commit.

`Anchor.toml` points the provider at `localnet` and `~/.config/solana/id.json`
by default. For devnet or mainnet, change the `[provider]` cluster and wallet
settings before deploying.

## License

ISC — see `package.json`.
