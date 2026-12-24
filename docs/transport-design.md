# Transport design: fleet-daemon ↔ eventbusd (Round 48, next increment)

> Status: DRAFT design. The implementer reads `WyattAu/eventbus`
> (src/event.rs, src/envelope.rs, src/persistent_bus.rs) and the
> deployed eventbusd stack on services01 (`/opt/stacks/eventbusd`)
> before coding; this note is the contract, not the proof.

## The seam

fleet-daemon implements eventbus's `Event` trait for its types:

- `HealthSignal` — `Display` renders the estate.data envelope
  (`fleet-kit.health.v1`) already produced by `HealthSignal::envelope()`.
- `JobSpec` / `JobResult` — same treatment when dispatch lands
  (`fleet-kit.job.v1` / `fleet-kit.job-result.v1`).

Topic naming: `fleet/health/<node>`, `fleet/jobs/<node>`,
`fleet/jobs/<node>/results`. Topics are `Arc<str>` in the bus — cheap
clones, deterministic ordering.

## The transport, in two halves

1. **In-process now**: the daemon publishes into an
   `EventBus<EventEnvelope<...>>` owned by the daemon process;
   subscribers in the same process (the report surface, tests) consume
   without any network. This half is testable offline and lands first.
2. **Cross-host next**: the deployed eventbusd stack on services01 is
   the network bridge; the daemon's bus bridges to it via the
   stack's gateway protocol (to be read from the deployed stack's
   config at implementation time — the contract above does not
   change).

## Rules carried

- The envelope JSON is the payload — estate.data v1 is the wire format
  (fleet-kit stays zero-dep; serde for the eventbus payloads enters
  fleet-daemon only, behind the transport feature).
- Leases still guard registry writes; the bus carries signals and
  jobs, never direct registry mutations.
- Backpressure: eventbus's subscriber stats (per-subscription
  counters) are the queue-depth telemetry for item 70's alerts.

## First implementation step

`Event` impl for `HealthSignal` + one in-process bus test: publish,
subscribe, receive, assert the envelope round-trips. Then the loop
cadence publishes instead of writing files.

## Discovered facts (2026-12-23, services01 probe)

- The deployed eventbusd serves **HTTP on services01:8080**; `/health`
  returns `{"status":"pass"}` (HTTP 200). `/topics` is not a route —
  the publish/query routes are read from the eventbusd source at
  implementation time (first step of the increment).
- Persistence: **SQLite** at `/opt/stacks/eventbusd/events.db`
  (matching eventbus's `persistent_bus.rs`) — the durable store, 128KB
  as of 2026-12-17.
- fleet-daemon's transport feature targets
  `http://services01.wyattau.internal:8080` (name resolution per the
  access table); the daemon publishes health envelopes to the bus,
  eventbusd persists them.
