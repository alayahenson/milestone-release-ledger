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

## Demo (run on Stellar Testnet, 2026-12-26)

Contract ID: `CBYCGRGWHVT4P4UPXVFPQISVNPO3TQK23OJREE3JHKVC6HFRGJAWZ42Q`

The sequence below was executed on Stellar Testnet; outputs are the
actual return values:

```
init(admin, beneficiary=admin, total=100, milestones=3)
release(admin, 0) -> 33
release(admin, 1) -> 33
release(admin, 2) -> 34   # last entry records the remainder
status() -> (100, 100, 3)
```

Transaction hashes (Stellar Testnet):

- WASM upload: `2c8457960694a9d7840e8848f1b3b434383947f3036e116f80cb83c178e06a7c`
- Deploy: `101b3203e22049548598c4f6d60aee4a6a24756d80290d2717c20cf876fd6d37`
- init: `bff82cf747b8dbb7c3aa8879f28268afce7e74fdf4cde19016abb500ab8227c5`
- release 0: `75b85202fb8bc6f09fdd6f891d0dbdd868013e2f10d5b4d1d613e7bddf61b1c5`
- release 1: `66b453a55987f566d5a607c0dd2804ded3bb6ce81daf1f639eab9e4947bce704`
- release 2: `adc3fc064256e187b95f6669d45c3345ab4a6aed08b1567aea2de85de0f15991`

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

Deployment and signing were done under controlled identity handling;
the contract ID and transaction hashes above are the public Testnet
record. No wallet credentials are stored in this repo.
