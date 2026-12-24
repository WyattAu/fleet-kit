//! The daemon's bus integration (ADR-0039): health signals as eventbus
//! events on `fleet/health/<node>` topics. The envelope JSON is the
//! Display form, so the estate.data wire format rides the bus as-is.
//!
//! Landed: the `Event` impl + the in-process round-trip (the design
//! note's first step). Cross-host bridging arrives with the eventbusd
//! gateway (docs/transport-design.md).

use fleet_kit::HealthSignal;
use std::fmt;
use std::sync::Arc;

/// A health signal wrapped for the bus.
#[derive(Clone, Debug)]
pub struct HealthSignalEvent(pub HealthSignal);

/// The eventbus `Event` contract: Clone + Send + Sync + Display.
/// Display renders the estate.data envelope, which is the wire form.
impl fmt::Display for HealthSignalEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.envelope())
    }
}

impl typed_eventbus::event::Event for HealthSignalEvent {
    fn type_name(&self) -> &'static str {
        "fleet.health"
    }

    fn topic(&self) -> Arc<str> {
        health_topic(&self.0.node).into()
    }
}

/// Topic prefix for node health signals.
pub const HEALTH_TOPIC_PREFIX: &str = "fleet.health";

/// The health topic for one node.
#[must_use]
pub fn health_topic(node: &str) -> String {
    format!("{HEALTH_TOPIC_PREFIX}.{node}")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use std::sync::{Arc, Mutex};
    use typed_eventbus::bus::EventBus;

    /// REQ (transport design, step 1): a published health signal
    /// round-trips through the bus with its envelope intact.
    #[tokio::test]
    async fn health_signal_roundtrips_through_the_bus() {
        let bus = EventBus::<HealthSignalEvent>::new();
        let received: Arc<Mutex<Vec<HealthSignalEvent>>> = Arc::default();
        let sink = received.clone();
        bus.subscribe("fleet.health.*", move |envelope| {
            let sink = sink.clone();
            Box::pin(async move {
                sink.lock().unwrap().push(envelope.payload.clone());
            })
        })
        .await;

        let signal = HealthSignal::new("hosting01", 1000);
        bus.publish(health_topic("hosting01"), HealthSignalEvent(signal))
            .await
            .expect("in-process publish never fails");

        let got = received.lock().unwrap();
        assert_eq!(got.len(), 1, "exactly one delivery");
        let first = got.first().expect("exactly one delivery");
        assert_eq!(
            first.0.envelope(),
            HealthSignal::new("hosting01", 1000).envelope()
        );
    }

    /// Topics are per-node: a signal for one node never lands on
    /// another node's subscription.
    #[test]
    fn health_topics_are_per_node() {
        assert_eq!(health_topic("hosting01"), "fleet.health.hosting01");
        assert_ne!(health_topic("hosting01"), health_topic("services01"));
    }
}
