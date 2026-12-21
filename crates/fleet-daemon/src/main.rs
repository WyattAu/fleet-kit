//! The fleet daemon (ADR-0039): one instance per node, emitting
//! health-signal envelopes on a fixed cadence. The daemon owns the
//! clock and the IO; the contract crate stays pure.
//!
//! MVP increment: single-shot health-signal emission as estate.data v1
//! envelopes (`fleet-kit.health.v1`) to a file or stdout. eventbusd
//! transport and job dispatch arrive next; the envelope shape is the
//! stable part.

use fleet_kit::HealthSignal;
use std::process::exit;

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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let parsed = parse_args(&args);
    if parsed.node == "unknown" {
        eprintln!("usage: fleet-daemon --node <name> [--out <path>] [--interval <secs>]");
        exit(2);
    }

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let signal = HealthSignal::new(&parsed.node, now);
    let envelope = signal.envelope();
    match parsed.out.as_str() {
        "-" => println!("{envelope}"),
        path => {
            if let Err(e) = std::fs::write(path, envelope + "\n") {
                eprintln!("write failed: {e}");
                exit(1);
            }
        }
    }
    if let Some(secs) = parsed.interval {
        eprintln!("loop mode ({secs}s cadence) lands with eventbusd transport");
        exit(0);
    }
}
