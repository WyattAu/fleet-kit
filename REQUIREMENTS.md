# Requirements — fleet-kit

Numbered, testable requirements. Every requirement maps to at least one
named test; doc comments on implementing items carry `REQ-FLEET-NNN`
tags. Provenance: ADR-0039; consumers per ADR-0040.

## Interface requirements

| ID | Requirement | Priority |
|----|-------------|----------|
| REQ-FLEET-001 | Registry-write leases: a live lease blocks a second holder (identity in the error); expiry reclaims deterministically; time is an explicit `now` argument | MUST |
| REQ-FLEET-002 | Only the lease holder releases; a non-holder release is rejected and the lease survives | MUST |
| REQ-FLEET-003 | Job specs are byte-stable (BTreeMap ordering); results carry addresses, never payloads | MUST |
| REQ-FLEET-004 | The contract crate builds for wasm32 targets (pure logic, lane 4) — build-only claim until CI verifies both targets | SHOULD |
| REQ-FLEET-005 | Arbitrary lease sequences never panic and never outlive their expiry (fuzz target) | MUST |

## Template (toolchain) requirements

| ID | Requirement | Priority |
|----|-------------|----------|
| REQ-T-001 | `make ci` runs the same scripts CI runs; no CI-only steps | MUST |
| REQ-T-002 | Fresh clone reaches green `make ci` with zero manual steps | MUST |
| REQ-T-003 | Monorepo layout: the contract crate (`fleet-kit`) plus the xtask runner; the daemon lands as `fleet-daemon` | MUST |
