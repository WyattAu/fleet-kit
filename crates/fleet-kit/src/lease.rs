//! Registry-write leases (the incident-27 structural fix): a shared
//! registry (estate.yml-class files) is written only by the lease
//! holder, for a bounded TTL, with deterministic reclaim. Time is an
//! argument, never a syscall (REQ-FLEET-001).

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};

/// One held lease.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lease {
    /// The protected subject (e.g. `estate.yml:alloc-suite`).
    pub subject: String,
    /// The writer holding the lease.
    pub holder: String,
    /// Expiry as a unix timestamp; `now >= expires_at_unix` reclaims.
    pub expires_at_unix: u64,
}

/// Lease acquisition failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaseError {
    /// Another live holder owns the subject.
    Held {
        /// The current holder's identity.
        holder: String,
        /// When the blocking lease expires (unix timestamp).
        expires_at_unix: u64,
    },
}

/// The lease table: deterministic ordering (`BTreeMap`, per the
/// estate.data serialization doctrine), explicit time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LeaseTable {
    leases: BTreeMap<String, Lease>,
}

impl LeaseTable {
    /// Create an empty table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Acquire the lease on `subject` for `ttl_secs` from `now`.
    /// A held subject fails with [`LeaseError::Held`]; an expired
    /// lease is reclaimed silently (deterministic takeover).
    ///
    /// # Errors
    /// [`LeaseError::Held`] when a live lease exists.
    pub fn acquire(
        &mut self,
        subject: &str,
        holder: &str,
        now: u64,
        ttl_secs: u64,
    ) -> Result<Lease, LeaseError> {
        match self.leases.get(subject) {
            Some(existing) if now < existing.expires_at_unix => Err(LeaseError::Held {
                holder: existing.holder.clone(),
                expires_at_unix: existing.expires_at_unix,
            }),
            _ => {
                let lease = Lease {
                    subject: subject.to_string(),
                    holder: holder.to_string(),
                    expires_at_unix: now.saturating_add(ttl_secs),
                };
                self.leases.insert(subject.to_string(), lease.clone());
                Ok(lease)
            }
        }
    }

    /// Release a subject; only the holder may release. Returns whether
    /// the release happened.
    pub fn release(&mut self, subject: &str, holder: &str) -> bool {
        match self.leases.get(subject) {
            Some(lease) if lease.holder == holder => {
                self.leases.remove(subject);
                true
            }
            _ => false,
        }
    }

    /// Whether `holder` currently holds a live lease on `subject`.
    #[must_use]
    pub fn held_by(&self, subject: &str, holder: &str, now: u64) -> bool {
        self.leases
            .get(subject)
            .is_some_and(|l| l.holder == holder && now < l.expires_at_unix)
    }

    /// Number of leases (live and expired; expiry is evaluated on use).
    #[must_use]
    pub fn len(&self) -> usize {
        self.leases.len()
    }

    /// Whether the table holds no leases.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.leases.is_empty()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    /// REQ-FLEET-001: a live lease blocks a second holder with the
    /// holder's identity in the error.
    #[test]
    fn live_lease_blocks_second_holder() {
        let mut table = LeaseTable::new();
        table
            .acquire("estate.yml", "session-a", 1000, 600)
            .expect("first");
        let second = table.acquire("estate.yml", "session-b", 1001, 600);
        assert_eq!(
            second,
            Err(LeaseError::Held {
                holder: "session-a".into(),
                expires_at_unix: 1600,
            })
        );
    }

    /// REQ-FLEET-001: expiry reclaims deterministically - the same
    /// `now` always yields the same outcome.
    #[test]
    fn expired_lease_reclaims_silently() {
        let mut table = LeaseTable::new();
        table
            .acquire("estate.yml", "session-a", 1000, 600)
            .expect("first");
        let reclaimed = table.acquire("estate.yml", "session-b", 1600, 600);
        assert!(reclaimed.is_ok(), "expired leases take over");
        assert!(table.held_by("estate.yml", "session-b", 1601));
        assert!(!table.held_by("estate.yml", "session-a", 1601));
    }

    /// REQ-FLEET-002: only the holder releases; a non-holder's
    /// release is rejected and the lease survives.
    #[test]
    fn only_holder_releases() {
        let mut table = LeaseTable::new();
        table
            .acquire("estate.yml", "session-a", 1000, 600)
            .expect("first");
        assert!(!table.release("estate.yml", "session-b"));
        assert!(table.release("estate.yml", "session-a"));
        assert!(table.is_empty());
    }
}

#[cfg(test)]
mod skew_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    //! REQ-FLEET-001 under clock skew: leases survive backward jumps
    //! (an NTP correction never extends or transfers a lease), and
    //! expiry is exact at the boundary.

    use super::*;

    #[test]
    fn backward_time_jump_keeps_holder_live() {
        let mut table = LeaseTable::new();
        table
            .acquire("estate.yml", "session-a", 5000, 600)
            .expect("acquire");
        // NTP correction moves the clock backward; the original holder
        // must still be live (its expiry was stamped against the old now).
        assert!(table.held_by("estate.yml", "session-a", 4000));
        assert!(matches!(
            table.acquire("estate.yml", "session-b", 4000, 600),
            Err(LeaseError::Held { .. })
        ));
    }

    #[test]
    fn expiry_is_exact_at_the_boundary() {
        let mut table = LeaseTable::new();
        table
            .acquire("estate.yml", "session-a", 1000, 600)
            .expect("acquire");
        // now == expiry means the TTL is fully consumed: reclaim wins.
        assert!(table.held_by("estate.yml", "session-a", 1599));
        assert!(!table.held_by("estate.yml", "session-a", 1600));
        assert!(table.acquire("estate.yml", "session-b", 1600, 600).is_ok());
    }
}
