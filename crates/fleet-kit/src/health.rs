//! Health-signal envelopes (ADR-0039): one node's liveness fact as an
//! estate.data v1 envelope, deterministic given the same inputs.

use alloc::string::{String, ToString};

/// The envelope kind for node health signals.
pub const NODE_KIND: &str = "fleet-kit.health.v1";

/// One node's health fact at one timestamp.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HealthSignal {
    /// The node's identity (hostname or fleet-assigned name).
    pub node: String,
    /// Emission time as a unix timestamp (the daemon owns the clock).
    pub at_unix: u64,
}

impl HealthSignal {
    /// Build a signal for `node` at `at_unix`.
    #[must_use]
    pub fn new(node: &str, at_unix: u64) -> Self {
        Self {
            node: node.to_string(),
            at_unix,
        }
    }

    /// Render the estate.data v1 envelope. Deterministic: the same
    /// signal renders byte-identically (fields in fixed order, no
    /// extraneous whitespace).
    #[must_use]
    pub fn envelope(&self) -> String {
        format!(
            concat!(
                r#"{{"fmt":"estate.data","ver":1,"kind":"{}","#,
                r#""updated_at":"{}","#,
                r#""data":{{"node":"{}"}}}}"#
            ),
            NODE_KIND, self.at_unix, self.node
        )
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    /// The envelope is estate.data v1, correctly kinded, deterministic.
    #[test]
    fn envelope_is_deterministic_estate_data() {
        let a = HealthSignal::new("hosting01", 1000).envelope();
        let b = HealthSignal::new("hosting01", 1000).envelope();
        assert_eq!(a, b, "same signal, byte-identical envelope");
        assert!(a.contains(r#""fmt":"estate.data""#));
        assert!(a.contains(r#""kind":"fleet-kit.health.v1""#));
        assert!(a.contains(r#""node":"hosting01""#));
    }

    /// Different nodes produce different envelopes.
    #[test]
    fn distinct_nodes_distinct_envelopes() {
        assert_ne!(
            HealthSignal::new("hosting01", 1000).envelope(),
            HealthSignal::new("workstation", 1000).envelope()
        );
    }
}
