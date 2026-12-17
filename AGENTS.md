# AGENTS.md — instructions for AI coding agents

Project: **fleet-kit** — the fleet control-plane contract (ADR-0039):
registry-write leases, job specifications with address-based results.

Provenance: scope ADR-0039 (ratified 2026-12-15) · namespace ADR-0037
(`crates_planned`: `fleet-kit`, `fleet-daemon`; both measured free
2026-12-15) · consumers ADR-0040 (`offload-build.sh` cutover, clawdius
fleet work, registry-write leases) · semver ADR-0041 (0.x, breaking =
MINOR; 1.0 earned). First typed primitive is the incident-27 structural
fix: registry-write leases.

## Non-negotiable contract

1. **Scripts are canonical.** `scripts/*` do the work; `make` wraps
   them; CI runs the same scripts. NEVER add CI-only steps.
2. **Clock is an argument.** Every time-dependent operation takes
   `now: u64` explicitly; no syscall, no `Instant` in the contract
   crate. Same inputs, byte-identical outcomes, forever.
3. **Results are addresses, not attachments** (logs and artifacts are
   locations the farm exposes, matching offload.log/SCP semantics).
4. **Never weaken the gates.** Coverage, lints, and policy lower only
   via an ADR with justification.
5. **Decisions get ADRs.** Layout, gate, or tooling changes require
   `docs/adr/NNNN-*.md` (Status/Context/Decision/Consequences).

## Stack

Rust (edition 2021, MSRV 1.85), zero runtime dependencies; pure logic
per io-lanes lane 4. Transport arrives with eventbusd (January);
health-signal envelopes land then. The daemon (`fleet-daemon`) is a
separate crate; this repo is the contract.

## Commands

- `make ci` — contract + fmt-check + lint + test + vet (the merge gate)
- `make build` / `make test` / `make lint` / `make fmt-check`
- `make vet` — cargo-vet supply chain; keep `supply-chain/` committed
- `./scripts/check-contract.sh` — the OMNI-CORE contract gate

## Requirements

`REQUIREMENTS.md` maps REQ-FLEET-NNN ids to named tests; doc comments on
implementing items carry the tags.
