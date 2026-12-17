//! The job contract (ADR-0039): submission is argv + env + artifact
//! addresses + timeout; results are addresses, not attachments (the
//! offload.log/SCP semantics carried over, REQ-FLEET-003).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

/// A job to run on a fleet node.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct JobSpec {
    /// argv[0] plus fixed args (no shell interpolation).
    pub argv: Vec<String>,
    /// Environment overrides; `BTreeMap` keeps the spec byte-stable.
    pub env: BTreeMap<String, String>,
    /// Artifact paths the job is expected to produce (addresses the
    /// farm must expose after the run).
    pub artifacts: Vec<String>,
    /// Wall-clock timeout for the whole job.
    pub timeout_secs: u64,
}

/// The address-based result of one job.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct JobResult {
    /// The process exit code, if the job exited (absent on timeout).
    pub exit_code: Option<i32>,
    /// Where the log lives (a node-local path or served URL).
    pub log_address: String,
    /// Where each declared artifact landed.
    pub artifact_addresses: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// REQ-FLEET-003: the spec is deterministic (`BTreeMap` ordering):
    /// the same job always serializes identically.
    #[test]
    fn job_spec_is_deterministic() {
        let mut env = BTreeMap::new();
        env.insert("B".into(), "2".into());
        env.insert("A".into(), "1".into());
        let spec = JobSpec {
            argv: vec!["cargo".into(), "build".into()],
            env,
            artifacts: vec!["target/release/out".into()],
            timeout_secs: 600,
        };
        let rendered: Vec<String> = spec.env.iter().map(|(k, v)| format!("{k}={v}")).collect();
        assert_eq!(rendered, ["A=1", "B=2"]);
        assert_eq!(spec.timeout_secs, 600);
    }

    /// REQ-FLEET-003: results carry addresses, never payloads.
    #[test]
    fn job_result_is_addresses() {
        let result = JobResult {
            exit_code: Some(0),
            log_address: "hosting01:/root/src/llm-kit/offload.log".into(),
            artifact_addresses: vec!["hosting01:/fast/artifacts/a".into()],
        };
        assert_eq!(result.exit_code, Some(0));
        assert!(result.log_address.contains("offload.log"));
    }
}
