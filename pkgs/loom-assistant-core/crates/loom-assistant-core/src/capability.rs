//! The closed set of diagnostic capabilities.
//!
//! Capabilities are a typed closed enum, never arbitrary strings. The CLI
//! argument parser maps a fixed string to this enum and rejects unknown values
//! before any observation occurs.

use std::fmt;
use std::str::FromStr;

/// The five fixed, read-only diagnostic capabilities Loom can observe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Capability {
    LoomIdentity,
    SystemSummary,
    CurrentGeneration,
    StorageSummary,
    GraphicsSummary,
}

impl Capability {
    /// All supported capabilities, in a stable order.
    pub const ALL: [Capability; 5] = [
        Capability::LoomIdentity,
        Capability::SystemSummary,
        Capability::CurrentGeneration,
        Capability::StorageSummary,
        Capability::GraphicsSummary,
    ];

    /// The fixed machine-readable name for this capability.
    pub fn as_str(self) -> &'static str {
        match self {
            Capability::LoomIdentity => "loom-identity",
            Capability::SystemSummary => "system-summary",
            Capability::CurrentGeneration => "current-generation",
            Capability::StorageSummary => "storage-summary",
            Capability::GraphicsSummary => "graphics-summary",
        }
    }
}

impl FromStr for Capability {
    type Err = UnknownCapability;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "loom-identity" => Ok(Capability::LoomIdentity),
            "system-summary" => Ok(Capability::SystemSummary),
            "current-generation" => Ok(Capability::CurrentGeneration),
            "storage-summary" => Ok(Capability::StorageSummary),
            "graphics-summary" => Ok(Capability::GraphicsSummary),
            _ => Err(UnknownCapability),
        }
    }
}

/// Returned when a capability string is not one of the five fixed values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownCapability;

impl fmt::Display for UnknownCapability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown capability")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_five_capabilities_are_accepted() {
        let accepted: Vec<String> = Capability::ALL
            .iter()
            .map(|c| c.as_str().to_string())
            .collect();
        assert_eq!(accepted.len(), 5);
        for name in accepted.iter() {
            assert!(Capability::from_str(name).is_ok());
        }
    }

    #[test]
    fn unknown_capabilities_are_rejected() {
        for bad in [
            "loom_identity",
            "system",
            "../../etc/shadow",
            "/etc/shadow",
            "get_loom_identity",
            "echo",
            "$(reboot)",
            "; reboot",
            "loom-identity --json; reboot",
            "",
        ] {
            assert!(
                Capability::from_str(bad).is_err(),
                "capability {:?} must be rejected",
                bad
            );
        }
    }

    #[test]
    fn round_trip_names() {
        for capability in Capability::ALL {
            assert_eq!(
                Capability::from_str(capability.as_str()).unwrap(),
                capability
            );
        }
    }
}
