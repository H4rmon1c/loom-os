//! The bounded, versioned machine-readable diagnostic result schema.
//!
//! A [`DiagnosticResult`] carries a schema version, the observed capability,
//! a collection/unavailable/failed status, a bounded summary, bounded facts,
//! and an explicit truncation flag. Facts use a closed [`FactName`] enum where
//! practical. All string fields are bounded, so no unbounded raw output or
//! arbitrary file content can reach the UI.

use serde::Serialize;

use crate::capability::Capability;

pub const SCHEMA_VERSION: u32 = 1;
pub const MAX_SUMMARY_BYTES: usize = 256;
pub const MAX_FACT_VALUE_BYTES: usize = 256;
pub const MAX_FACTS: usize = 16;

/// The outcome of an observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// The observation completed and produced facts.
    Collected,
    /// The data source was absent; this is a normal, honest state.
    Unavailable,
    /// The observation could not be completed.
    Failed,
}

/// A closed set of fact names emitted by the fixed observations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FactName {
    Version,
    Name,
    Id,
    IdLike,
    LoomVersion,
    NixosAncestry,
    OsName,
    OsVersion,
    KernelName,
    KernelRelease,
    Architecture,
    Generation,
    TotalBytes,
    AvailableBytes,
    UsedPercent,
    FilesystemStatus,
    Driver,
    Adapter,
    AdapterCount,
    DriverCount,
}

impl FactName {
    /// The stable machine-readable name for a fact.
    pub fn as_str(self) -> &'static str {
        match self {
            FactName::Version => "version",
            FactName::Name => "name",
            FactName::Id => "id",
            FactName::IdLike => "id_like",
            FactName::LoomVersion => "loom_version",
            FactName::NixosAncestry => "nixos_ancestry",
            FactName::OsName => "os_name",
            FactName::OsVersion => "os_version",
            FactName::KernelName => "kernel_name",
            FactName::KernelRelease => "kernel_release",
            FactName::Architecture => "architecture",
            FactName::Generation => "generation",
            FactName::TotalBytes => "total_bytes",
            FactName::AvailableBytes => "available_bytes",
            FactName::UsedPercent => "used_percent",
            FactName::FilesystemStatus => "filesystem_status",
            FactName::Driver => "driver",
            FactName::Adapter => "adapter",
            FactName::AdapterCount => "adapter_count",
            FactName::DriverCount => "driver_count",
        }
    }
}

/// A single bounded fact: a closed name and a sanitized, bounded value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Fact {
    pub name: FactName,
    pub value: String,
}

/// A bounded, versioned diagnostic result for the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiagnosticResult {
    pub schema_version: u32,
    pub capability: String,
    pub status: Status,
    pub summary: String,
    pub facts: Vec<Fact>,
    pub truncated: bool,
}

/// Truncate `s` to at most `limit` characters, setting `truncated` if anything
/// was dropped.
pub fn bounded(s: &str, limit: usize, truncated: &mut bool) -> String {
    if s.chars().count() <= limit {
        return s.to_string();
    }
    *truncated = true;
    s.chars().take(limit).collect()
}

impl DiagnosticResult {
    pub fn new(capability: Capability) -> Self {
        DiagnosticResult {
            schema_version: SCHEMA_VERSION,
            capability: capability.as_str().to_string(),
            status: Status::Collected,
            summary: String::new(),
            facts: Vec::new(),
            truncated: false,
        }
    }

    /// Set the summary, bounding its length.
    pub fn set_summary(&mut self, summary: &str) {
        self.summary = bounded(summary, MAX_SUMMARY_BYTES, &mut self.truncated);
    }

    /// Append a fact with a bounded value. Facts beyond [`MAX_FACTS`] are
    /// dropped and reported via the truncation flag.
    pub fn push_fact(&mut self, name: FactName, value: &str) {
        if self.facts.len() >= MAX_FACTS {
            self.truncated = true;
            return;
        }
        self.facts.push(Fact {
            name,
            value: bounded(value, MAX_FACT_VALUE_BYTES, &mut self.truncated),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_is_bounded() {
        let mut r = DiagnosticResult::new(Capability::LoomIdentity);
        r.set_summary(&"x".repeat(MAX_SUMMARY_BYTES * 2));
        assert_eq!(r.summary.chars().count(), MAX_SUMMARY_BYTES);
        assert!(r.truncated);
    }

    #[test]
    fn facts_are_bounded_and_count_limited() {
        let mut r = DiagnosticResult::new(Capability::LoomIdentity);
        for i in 0..(MAX_FACTS + 5) {
            r.push_fact(FactName::Version, &format!("v-{i}"));
        }
        assert_eq!(r.facts.len(), MAX_FACTS);
        assert!(r.truncated);
    }

    #[test]
    fn fact_value_is_bounded() {
        let mut r = DiagnosticResult::new(Capability::LoomIdentity);
        r.push_fact(FactName::Version, &"v".repeat(MAX_FACT_VALUE_BYTES * 2));
        assert_eq!(r.facts[0].value.chars().count(), MAX_FACT_VALUE_BYTES);
        assert!(r.truncated);
    }

    #[test]
    fn serializes_to_expected_shape() {
        let mut r = DiagnosticResult::new(Capability::LoomIdentity);
        r.set_summary("Loom 0.0.4-dev");
        r.push_fact(FactName::Version, "0.0.4-dev");
        let json = serde_json::to_value(&r).unwrap();
        assert_eq!(json["schema_version"], 1);
        assert_eq!(json["capability"], "loom-identity");
        assert_eq!(json["status"], "collected");
        assert_eq!(json["summary"], "Loom 0.0.4-dev");
        assert_eq!(json["facts"][0]["name"], "version");
        assert_eq!(json["facts"][0]["value"], "0.0.4-dev");
        assert_eq!(json["truncated"], false);
    }
}
