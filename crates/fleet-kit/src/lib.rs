#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]
//! The fleet control-plane contract (ADR-0039).
//!
//! Pure types and explicit-parameter logic (io-lanes lane 4): a clock
//! is a `now: u64` argument, never a syscall - so lease semantics are
//! replayable and tests are byte-deterministic. Transport arrives with
//! eventbusd; health-signal envelopes land then. Consumers per
//! ADR-0040: `offload-build.sh` cutover, clawdius fleet work, and the
//! registry-write leases that make incident
//! inc-manifest-parallel-registration-collision structurally
//! impossible.

extern crate alloc;

pub mod job;
pub mod lease;

pub use job::{JobResult, JobSpec};
pub use lease::{Lease, LeaseError, LeaseTable};
