//! The fleet daemon (ADR-0039): one instance per node, emitting
//! health-signal envelopes on a fixed cadence. The daemon owns the
//! clock and the IO; the contract crate stays pure.
//!
//! The daemon holds a fleet-kit lease on `node:<name>` for its whole
//! life: a second daemon on the same node refuses to start (the
//! incident-27 lease discipline applied to daemons). Loop mode
//! re-emits and renews each tick; loop termination is by signal (the
//! supervisor's kill is the stop mechanism, per the watchdog
//! doctrine).

use fleet_kit::{HealthSignal, LeaseError, LeaseTable};
use std::process::exit;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

struct Args {
    node: String,
    out: String,
    interval: Option<u64>,
}

fn parse_args(args: &[String]) -> Args {
    let mut parsed = Args {
        node: String::from("unknown"),
        out: String::from("-"),
        interval: None,
    };
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        match flag.as_str() {
            "--node" => {
                if let Some(value) = iter.next() {
                    parsed.node.clone_from(value);
                } else {
                    eprintln!("--node requires a value");
                    exit(2);
                }
            }
            "--out" => {
                if let Some(value) = iter.next() {
                    parsed.out.clone_from(value);
                } else {
                    eprintln!("--out requires a value");
                    exit(2);
                }
            }
            "--interval" => {
                if let Some(secs) = iter.next().and_then(|v| v.parse().ok()) {
                    parsed.interval = Some(secs);
                } else {
                    eprintln!("--interval requires a number");
                    exit(2);
                }
            }
            other => {
                eprintln!("unknown flag: {other}");
                exit(2);
            }
        }
    }
    parsed
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn emit(signal: &HealthSignal, out: &str) {
    let envelope = signal.envelope();
    match out {
        "-" => println!("{envelope}"),
        path => {
            if let Err(e) = std::fs::write(path, envelope + "\n") {
                eprintln!("write failed: {e}");
                exit(1);
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let parsed = parse_args(&args);
    if parsed.node == "unknown" {
        eprintln!("usage: fleet-daemon --node <name> [--out <path>] [--interval <secs>]");
        exit(2);
    }

    let now = now_unix();
    let mut leases = LeaseTable::new();
    let subject = format!("node:{}", parsed.node);
    if let Err(LeaseError::Held {
        holder,
        expires_at_unix,
    }) = leases.acquire(&subject, &parsed.node, now, 300)
    {
        eprintln!("node lease held by {holder} until {expires_at_unix}: duplicate daemon?");
        exit(3);
    }

    emit(&HealthSignal::new(&parsed.node, now), &parsed.out);
    let Some(interval) = parsed.interval else {
        return;
    };

    // Loop mode: re-emit and renew the node lease each tick. Stop is
    // by supervisor signal (the watchdog doctrine owns the lifecycle).
    loop {
        std::thread::sleep(Duration::from_secs(interval));
        let now = now_unix();
        let _ = leases.acquire(&subject, &parsed.node, now, 300);
        emit(&HealthSignal::new(&parsed.node, now), &parsed.out);
    }
}
