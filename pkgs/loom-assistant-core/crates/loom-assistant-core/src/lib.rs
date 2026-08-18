//! Read-only Loom Assistant diagnostic core.
//!
//! This library exposes a small, closed set of fixed local observations. Each
//! observation reads only fixed, allowlisted system sources through the
//! [`ReadOnlySource`] abstraction (production uses the real fixed paths; tests
//! inject a controlled fixture root). Results are emitted as a bounded,
//! versioned machine-readable schema. Nothing here executes a shell, accepts an
//! arbitrary path or command, or mutates the system.

pub mod capability;
pub mod observations;
pub mod result;
pub mod source;

pub use capability::Capability;
pub use result::{DiagnosticResult, Fact, FactName, Status};
pub use source::{FixtureSource, ReadOnlySource, SourceError, StorageStats, SystemSource};

/// Observe a single capability through the given read-only source and return a
/// bounded, versioned diagnostic result. The capability is a closed enum, so
/// only the five fixed capabilities can ever be observed.
pub fn observe(source: &dyn ReadOnlySource, capability: Capability) -> DiagnosticResult {
    match capability {
        Capability::LoomIdentity => observations::observe_loom_identity(source),
        Capability::SystemSummary => observations::observe_system_summary(source),
        Capability::CurrentGeneration => observations::observe_current_generation(source),
        Capability::StorageSummary => observations::observe_storage_summary(source),
        Capability::GraphicsSummary => observations::observe_graphics_summary(source),
    }
}
