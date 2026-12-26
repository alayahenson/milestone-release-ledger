# Milestone Release Ledger (Stellar / Soroban)

A milestone release ledger: an admin initializes a total amount and
milestone count for a beneficiary, then records one milestone release
at a time. Each milestone can be recorded once; the last entry records
the remainder so rounding never strands an amount in the ledger.
`status` returns (total, released, milestones).

**Scope, stated plainly:** this is an accounting / release ledger. It
does not custody funds and does not transfer tokens — `release`
updates the ledger and returns the amount. No payout is claimed.

## Prerequisites

- Rust >= 1.91 (rustup), `wasm32v1-none` target (`rustup target add wasm32v1-none`)
- Stellar CLI 30.x (major version >= soroban-sdk 30)
- No environment variables required for build/test; deployment identity
  is supplied separately under controlled handling, never in this repo.

## One-step reproduction

```bash
stellar contract build
```

Requires Rust >= 1.91, `wasm32v1-none` target, Stellar CLI 30.x
(soroban-sdk 30.0.0). Output: `target/wasm32v1-none/release/milestone_vault.wasm`.

## Demo (expected, not yet run on testnet)

The testnet sequence below is the planned demo; the outputs are
**expected values from the unit tests, not records of a run yet**:

```
init(admin, beneficiary, total=100, milestones=3)
release(admin, 0) -> 33
release(admin, 1) -> 33
release(admin, 2) -> 34   # last entry records the remainder
status() -> (100, 100, 3)
```

Rules: only the stored admin may release; each milestone index records
once; the final milestone records total minus already-released, so
rounding remainder goes to the last entry.

## Tests

```bash
cargo test
```

Covers rounding (last milestone records remainder), duplicate release
rejection, and non-admin release rejection.

## Testnet

Deployment and signing are done under controlled identity handling;
contract ID and transaction hash are recorded in the submission after
deployment. No wallet credentials are stored in this repo.
