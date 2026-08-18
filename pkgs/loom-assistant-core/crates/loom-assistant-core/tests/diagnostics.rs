//! Integration tests for the read-only diagnostic observations.
//!
//! These use a [`FixtureSource`] rooted at a controlled temporary directory so
//! no test depends on the build host's actual `/etc`, `/run`, or `/sys`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use loom_assistant_core::source::{FixtureSource, StorageStats};
use loom_assistant_core::{observe, Capability, Status};

/// A minimal self-cleaning temporary directory (avoids a tempfile dependency).
struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> TempDir {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!(
            "loom-assistant-core-test-{}-{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        TempDir { path }
    }

    fn root(&self) -> &Path {
        &self.path
    }

    fn write(&self, rel: &str, contents: &str) {
        let full = self.path.join(rel);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(full, contents).unwrap();
    }

    fn symlink(&self, rel: &str, target: &str) {
        let full = self.path.join(rel);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        std::os::unix::fs::symlink(target, full).unwrap();
    }

    fn mkdir(&self, rel: &str) {
        fs::create_dir_all(self.path.join(rel)).unwrap();
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn default_storage() -> StorageStats {
    StorageStats {
        total_bytes: 100_000_000_000,
        available_bytes: 40_000_000_000,
    }
}

fn loom_release() -> &'static str {
    "NAME=Loom\nVERSION=0.0.4-dev\nNIXOS_ANCESTRY=NixOS\n"
}

fn os_release() -> &'static str {
    "NAME=\"NixOS\"\nVERSION=\"25.05 (Sakura)\"\nID=nixos\nID_LIKE=\"\"\nPRETTY_NAME=\"NixOS 25.05\"\nLOOM_VERSION=0.0.4-dev\nNIXOS_ANCESTRY=NixOS\n"
}

#[test]
fn valid_loom_identity() {
    let dir = TempDir::new();
    dir.write("etc/loom-release", loom_release());
    dir.write("etc/os-release", os_release());
    let source = FixtureSource::new(dir.root(), default_storage());

    let result = observe(&source, Capability::LoomIdentity);
    assert_eq!(result.status, Status::Collected);
    assert_eq!(result.capability, "loom-identity");
    assert_eq!(result.schema_version, 1);
    assert_eq!(result.summary, "Loom 0.0.4-dev");
    assert!(!result.truncated);
    let facts = fact_map(&result);
    assert_eq!(facts.get("version").map(String::as_str), Some("0.0.4-dev"));
    assert_eq!(facts.get("name").map(String::as_str), Some("Loom"));
    assert_eq!(facts.get("id").map(String::as_str), Some("nixos"));
    assert_eq!(
        facts.get("nixos_ancestry").map(String::as_str),
        Some("NixOS")
    );
}

#[test]
fn missing_loom_release_is_unavailable() {
    let dir = TempDir::new();
    // No /etc/loom-release is created.
    let source = FixtureSource::new(dir.root(), default_storage());
    let result = observe(&source, Capability::LoomIdentity);
    assert_eq!(result.status, Status::Unavailable);
    assert!(result.facts.is_empty());
}

#[test]
fn malformed_release_lines_are_ignored() {
    let dir = TempDir::new();
    dir.write(
        "etc/loom-release",
        "NAME=Loom\nthis line has no equals\n# comment\n=novalue\nVERSION=0.0.4-dev\n",
    );
    let source = FixtureSource::new(dir.root(), default_storage());
    let result = observe(&source, Capability::LoomIdentity);
    assert_eq!(result.status, Status::Collected);
    let facts = fact_map(&result);
    assert_eq!(facts.get("name").map(String::as_str), Some("Loom"));
    assert_eq!(facts.get("version").map(String::as_str), Some("0.0.4-dev"));
}

#[test]
fn unknown_keys_are_ignored() {
    let dir = TempDir::new();
    dir.write(
        "etc/loom-release",
        "NAME=Loom\nVERSION=0.0.4-dev\nSECRET_TOKEN=hunter2\nPASSWORD=supersecret\nNIXOS_ANCESTRY=NixOS\n",
    );
    let source = FixtureSource::new(dir.root(), default_storage());
    let result = observe(&source, Capability::LoomIdentity);
    let facts = fact_map(&result);
    assert!(!facts.contains_key("secret_token"));
    assert!(!facts.contains_key("password"));
    // All facts must be from the closed FactName set with allowlisted keys.
    for (name, value) in &facts {
        assert!(!value.contains("hunter2"));
        assert!(!value.contains("supersecret"));
        assert!(name != "secret_token" && name != "password");
    }
}

#[test]
fn oversized_release_is_truncated() {
    let dir = TempDir::new();
    // A release file much larger than the read bound must be truncated and
    // reported via the truncation flag rather than exposing unbounded content.
    let mut big = String::from("NAME=Loom\nVERSION=0.0.4-dev\n");
    big.push_str(&"x".repeat(20_000));
    dir.write("etc/loom-release", &big);
    let source = FixtureSource::new(dir.root(), default_storage());
    let result = observe(&source, Capability::LoomIdentity);
    assert_eq!(result.status, Status::Collected);
    assert!(result.truncated);
    assert_eq!(result.summary, "Loom 0.0.4-dev");
}

#[test]
fn generation_symlink_parsing() {
    let dir = TempDir::new();
    dir.symlink(
        "run/current-system",
        "/nix/store/abcdef-nixos-system-loom-0.0.4-dev",
    );
    let source = FixtureSource::new(dir.root(), default_storage());
    let result = observe(&source, Capability::CurrentGeneration);
    assert_eq!(result.status, Status::Collected);
    let facts = fact_map(&result);
    assert_eq!(
        facts.get("generation").map(String::as_str),
        Some("abcdef-nixos-system-loom-0.0.4-dev")
    );
}

#[test]
fn missing_generation_is_unavailable() {
    let dir = TempDir::new();
    let source = FixtureSource::new(dir.root(), default_storage());
    let result = observe(&source, Capability::CurrentGeneration);
    assert_eq!(result.status, Status::Unavailable);
    assert!(result.facts.is_empty());
}

#[test]
fn storage_success() {
    let dir = TempDir::new();
    let source = FixtureSource::new(dir.root(), default_storage());
    let result = observe(&source, Capability::StorageSummary);
    assert_eq!(result.status, Status::Collected);
    let facts = fact_map(&result);
    assert!(facts.contains_key("total_bytes"));
    assert!(facts.contains_key("available_bytes"));
    assert!(facts.contains_key("used_percent"));
    assert_eq!(facts.get("used_percent").map(String::as_str), Some("60%"));
    assert!(result.summary.contains("60%"));
}

#[test]
fn storage_failure() {
    // A source whose storage() returns an error must yield a failed result.
    struct FailingSource;
    impl loom_assistant_core::ReadOnlySource for FailingSource {
        fn read_file(&self, _p: &str) -> Result<Vec<u8>, loom_assistant_core::SourceError> {
            Err(loom_assistant_core::SourceError::Unavailable)
        }
        fn read_link(&self, _p: &str) -> Result<String, loom_assistant_core::SourceError> {
            Err(loom_assistant_core::SourceError::Unavailable)
        }
        fn read_dir(&self, _p: &str) -> Result<Vec<String>, loom_assistant_core::SourceError> {
            Err(loom_assistant_core::SourceError::Unavailable)
        }
        fn storage(&self, _r: &str) -> Result<StorageStats, loom_assistant_core::SourceError> {
            Err(loom_assistant_core::SourceError::Unavailable)
        }
    }
    let result = observe(&FailingSource, Capability::StorageSummary);
    assert_eq!(result.status, Status::Failed);
    assert!(result.facts.is_empty());
}

#[test]
fn graphics_absent_is_unavailable() {
    let dir = TempDir::new();
    // No /sys/class/drm directory is created.
    let source = FixtureSource::new(dir.root(), default_storage());
    let result = observe(&source, Capability::GraphicsSummary);
    assert_eq!(result.status, Status::Unavailable);
    assert!(result.facts.is_empty());
}

fn drm_entry(path: &str, name: &str) -> String {
    let mut s = String::new();
    s.push_str("DRIVER=");
    s.push_str(name);
    s.push_str("\nPCI_CLASS=030000\nPCI_ID=10DE:1C82\nMODALIAS=pci:v000010DEd00001C82\n");
    let _ = path;
    s
}

#[test]
fn graphics_summary_collected() {
    let dir = TempDir::new();
    dir.mkdir("sys/class/drm/card0/device");
    dir.mkdir("sys/class/drm/card1/device");
    dir.write(
        "sys/class/drm/card0/device/uevent",
        &drm_entry("c0", "nvidia"),
    );
    dir.write(
        "sys/class/drm/card1/device/uevent",
        &drm_entry("c1", "amdgpu"),
    );
    let source = FixtureSource::new(dir.root(), default_storage());
    let result = observe(&source, Capability::GraphicsSummary);
    assert_eq!(result.status, Status::Collected);
    let facts = fact_map(&result);
    assert_eq!(facts.get("adapter_count").map(String::as_str), Some("2"));
    assert_eq!(facts.get("driver_count").map(String::as_str), Some("2"));
    assert!(result.summary.contains("2 graphics adapter(s)"));
}

#[test]
fn graphics_card_connector_entries_ignored() {
    let dir = TempDir::new();
    dir.mkdir("sys/class/drm/card0/device");
    dir.write(
        "sys/class/drm/card0/device/uevent",
        &drm_entry("c0", "i915"),
    );
    // Connector entries (card0-DP-1, renderD128) must not be counted as cards.
    dir.mkdir("sys/class/drm/card0-DP-1");
    dir.mkdir("sys/class/drm/renderD128");
    let source = FixtureSource::new(dir.root(), default_storage());
    let result = observe(&source, Capability::GraphicsSummary);
    assert_eq!(result.status, Status::Collected);
    let facts = fact_map(&result);
    assert_eq!(facts.get("adapter_count").map(String::as_str), Some("1"));
    assert_eq!(facts.get("driver").map(String::as_str), Some("i915"));
}

#[test]
fn excessive_drm_entries_are_truncated() {
    let dir = TempDir::new();
    // Create more cards than the limit; the result must be bounded + truncated.
    for i in 0..(8 + 4) {
        let card = format!("sys/class/drm/card{i}/device");
        dir.mkdir(&card);
        dir.write(
            &format!("{card}/uevent"),
            &drm_entry(&format!("c{i}"), "i915"),
        );
    }
    let source = FixtureSource::new(dir.root(), default_storage());
    let result = observe(&source, Capability::GraphicsSummary);
    assert_eq!(result.status, Status::Collected);
    assert!(result.truncated);
    let facts = fact_map(&result);
    assert_eq!(facts.get("adapter_count").map(String::as_str), Some("8"));
}

#[test]
fn invalid_capability_name() {
    use std::str::FromStr;
    // Already covered in capability.rs, but assert the public API surface.
    assert!(Capability::from_str("../../etc/shadow").is_err());
    assert!(Capability::from_str("/etc/shadow").is_err());
    assert!(Capability::from_str("echo").is_err());
    assert!(Capability::from_str("$(reboot)").is_err());
}

#[test]
fn output_fact_and_byte_limits() {
    let dir = TempDir::new();
    // Very long allowlisted values must be bounded, not exposed unbounded.
    let long = format!(
        "VERSION={}\nNAME=Loom\n",
        "0.0.4-dev".to_string().repeat(200)
    );
    dir.write("etc/loom-release", &long);
    let source = FixtureSource::new(dir.root(), default_storage());
    let result = observe(&source, Capability::LoomIdentity);
    assert!(result.truncated);
    for fact in &result.facts {
        assert!(fact.value.chars().count() <= 256);
    }
    assert!(result.summary.chars().count() <= 256);
}

#[test]
fn sanitized_errors() {
    // Failing observations must carry concise, fixed summaries with no raw
    // system detail (paths, errno strings, usernames).
    struct OddSource;
    impl loom_assistant_core::ReadOnlySource for OddSource {
        fn read_file(&self, _p: &str) -> Result<Vec<u8>, loom_assistant_core::SourceError> {
            Err(loom_assistant_core::SourceError::Invalid)
        }
        fn read_link(&self, _p: &str) -> Result<String, loom_assistant_core::SourceError> {
            Err(loom_assistant_core::SourceError::Unavailable)
        }
        fn read_dir(&self, _p: &str) -> Result<Vec<String>, loom_assistant_core::SourceError> {
            Err(loom_assistant_core::SourceError::Unavailable)
        }
        fn storage(&self, _r: &str) -> Result<StorageStats, loom_assistant_core::SourceError> {
            Err(loom_assistant_core::SourceError::Unavailable)
        }
    }
    for capability in Capability::ALL {
        let result = observe(&OddSource, capability);
        assert!(
            result.status == Status::Unavailable || result.status == Status::Failed,
            "{capability:?} should be unavailable/failed"
        );
        assert!(!result.summary.contains('/'));
        assert!(!result.summary.contains("etc"));
        // No fact may carry a raw path or system detail; the architecture fact
        // is a compile-time constant and is the only fact that may appear.
        for fact in &result.facts {
            assert!(!fact.value.contains('/'));
            assert!(!fact.value.contains("etc"));
            assert!(fact.name.as_str() == "architecture");
        }
    }
}

#[test]
fn deterministic_results_for_identical_inputs() {
    let dir_a = TempDir::new();
    dir_a.write("etc/loom-release", loom_release());
    dir_a.write("etc/os-release", os_release());
    dir_a.symlink(
        "run/current-system",
        "/nix/store/abc-nixos-system-loom-0.0.4-dev",
    );
    dir_a.mkdir("sys/class/drm/card0/device");
    dir_a.write(
        "sys/class/drm/card0/device/uevent",
        &drm_entry("c0", "i915"),
    );

    let dir_b = TempDir::new();
    dir_b.write("etc/loom-release", loom_release());
    dir_b.write("etc/os-release", os_release());
    dir_b.symlink(
        "run/current-system",
        "/nix/store/abc-nixos-system-loom-0.0.4-dev",
    );
    dir_b.mkdir("sys/class/drm/card0/device");
    dir_b.write(
        "sys/class/drm/card0/device/uevent",
        &drm_entry("c0", "i915"),
    );

    let source_a = FixtureSource::new(dir_a.root(), default_storage());
    let source_b = FixtureSource::new(dir_b.root(), default_storage());
    for capability in Capability::ALL {
        let a = observe(&source_a, capability);
        let b = observe(&source_b, capability);
        assert_eq!(a, b, "observation {capability:?} must be deterministic");
    }
}

/// Build a lookup map from a result's facts.
fn fact_map(
    result: &loom_assistant_core::DiagnosticResult,
) -> std::collections::BTreeMap<String, String> {
    result
        .facts
        .iter()
        .map(|f| (f.name.as_str().to_string(), f.value.clone()))
        .collect()
}
