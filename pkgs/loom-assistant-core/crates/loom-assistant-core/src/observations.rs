//! The five fixed diagnostic observations.
//!
//! Each observation reads only fixed, allowlisted sources through the
//! [`ReadOnlySource`] abstraction. No observation accepts a path, command,
//! executable, environment variable, URL, or shell fragment. Outputs are
//! bounded and sanitized; absent sources yield an honest `unavailable` state.

use std::collections::BTreeMap;

use crate::capability::Capability;
use crate::result::{bounded, DiagnosticResult, FactName, Status};
use crate::source::{ReadOnlySource, StorageStats};

// Fixed release identity files.
const LOOM_RELEASE: &str = "/etc/loom-release";
const OS_RELEASE: &str = "/etc/os-release";
const MAX_RELEASE_BYTES: usize = 8192;

// Fixed kernel interfaces (no command execution).
const KERNEL_OSTYPE: &str = "/proc/sys/kernel/ostype";
const KERNEL_OSRELEASE: &str = "/proc/sys/kernel/osrelease";
const KERNEL_ARCH: &str = "/proc/sys/kernel/arch";

// Fixed NixOS generation links.
const GENERATION_LINKS: &[&str] = &["/run/current-system", "/nix/var/nix/profiles/system"];
const MAX_GENERATION_BYTES: usize = 256;

// Fixed root filesystem.
const ROOT_PATH: &str = "/";

// Fixed kernel-managed graphics directory.
const DRM_DIR: &str = "/sys/class/drm";
const MAX_DRM_CARDS: usize = 8;
const MAX_DRM_IDENTIFIER_BYTES: usize = 64;
const MAX_UDEVENT_BYTES: usize = 4096;

/// Keys that may be reported from release identity files. Unknown keys are
/// ignored.
const ALLOWED_RELEASE_KEYS: &[&str] = &[
    "NAME",
    "VERSION",
    "ID",
    "ID_LIKE",
    "LOOM_VERSION",
    "NIXOS_ANCESTRY",
];
const MAX_RELEASE_LINE_BYTES: usize = 256;

/// Read a fixed release file, bounding its size and reporting truncation.
fn read_release_bounded(
    source: &dyn ReadOnlySource,
    path: &str,
    truncated: &mut bool,
) -> Option<Vec<u8>> {
    let data = source.read_file(path).ok()?;
    if data.len() > MAX_RELEASE_BYTES {
        *truncated = true;
        return Some(data[..MAX_RELEASE_BYTES].to_vec());
    }
    Some(data)
}

/// Parse release file lines into a map of allowlisted keys. Malformed lines
/// (no `=`), empty lines, comments, and unknown keys are ignored.
fn parse_release(data: &[u8], truncated: &mut bool) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let text = String::from_utf8_lossy(data);
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if !ALLOWED_RELEASE_KEYS.contains(&key) {
            continue;
        }
        let value = value.trim().trim_matches('"');
        map.insert(
            key.to_string(),
            bounded(value, MAX_RELEASE_LINE_BYTES, truncated),
        );
    }
    map
}

fn lookup<'a>(map: &'a BTreeMap<String, String>, key: &str) -> Option<&'a str> {
    map.get(key).map(|s| s.as_str())
}

/// Loom identity: read the fixed `/etc/loom-release` and `/etc/os-release`
/// files and report only allowlisted keys.
pub fn observe_loom_identity(source: &dyn ReadOnlySource) -> DiagnosticResult {
    let mut result = DiagnosticResult::new(Capability::LoomIdentity);

    let loom = match read_release_bounded(source, LOOM_RELEASE, &mut result.truncated) {
        Some(data) => data,
        None => {
            result.status = Status::Unavailable;
            result.set_summary("Loom release identity is not present.");
            return result;
        }
    };
    let loom_keys = parse_release(&loom, &mut result.truncated);
    let os_keys = read_release_bounded(source, OS_RELEASE, &mut result.truncated)
        .map(|data| parse_release(&data, &mut result.truncated));

    if let Some(v) = lookup(&loom_keys, "VERSION")
        .or_else(|| os_keys.as_ref().and_then(|os| lookup(os, "VERSION")))
    {
        result.push_fact(FactName::Version, v);
    }
    if let Some(v) = lookup(&loom_keys, "NAME") {
        result.push_fact(FactName::Name, v);
    }
    if let Some(v) = lookup(&loom_keys, "NIXOS_ANCESTRY") {
        result.push_fact(FactName::NixosAncestry, v);
    }
    if let Some(os) = &os_keys {
        if let Some(v) = lookup(os, "ID") {
            result.push_fact(FactName::Id, v);
        }
        if let Some(v) = lookup(os, "ID_LIKE") {
            result.push_fact(FactName::IdLike, v);
        }
        if let Some(v) = lookup(os, "LOOM_VERSION") {
            result.push_fact(FactName::LoomVersion, v);
        }
        if let Some(v) = lookup(os, "VERSION") {
            result.push_fact(FactName::OsVersion, v);
        }
    }

    let version = result
        .facts
        .iter()
        .find(|f| f.name == FactName::Version)
        .map(|f| f.value.clone())
        .unwrap_or_else(|| "identity".to_string());
    result.set_summary(&format!("Loom {version}"));
    result
}

/// Read a single bounded line from a fixed interface file.
fn read_single_line(
    source: &dyn ReadOnlySource,
    path: &str,
    truncated: &mut bool,
) -> Option<String> {
    let data = source.read_file(path).ok()?;
    if data.len() > 4096 {
        *truncated = true;
    }
    let text = String::from_utf8_lossy(&data);
    let line = text.lines().next().unwrap_or("").trim();
    if line.is_empty() {
        None
    } else {
        Some(bounded(line, MAX_RELEASE_LINE_BYTES, truncated))
    }
}

/// System summary: fixed kernel interfaces and the OS release identity.
pub fn observe_system_summary(source: &dyn ReadOnlySource) -> DiagnosticResult {
    let mut result = DiagnosticResult::new(Capability::SystemSummary);
    let mut collected_any = false;

    if let Some(data) = read_release_bounded(source, OS_RELEASE, &mut result.truncated) {
        let os = parse_release(&data, &mut result.truncated);
        if let Some(v) = lookup(&os, "NAME") {
            result.push_fact(FactName::OsName, v);
            collected_any = true;
        }
        if let Some(v) = lookup(&os, "VERSION") {
            result.push_fact(FactName::OsVersion, v);
            collected_any = true;
        }
    }

    let kernel_name = read_single_line(source, KERNEL_OSTYPE, &mut result.truncated);
    let kernel_release = read_single_line(source, KERNEL_OSRELEASE, &mut result.truncated);
    let arch = read_single_line(source, KERNEL_ARCH, &mut result.truncated)
        .or_else(|| Some(std::env::consts::ARCH.to_string()));

    if let Some(v) = &kernel_name {
        result.push_fact(FactName::KernelName, v);
        collected_any = true;
    }
    if let Some(v) = &kernel_release {
        result.push_fact(FactName::KernelRelease, v);
        collected_any = true;
    }
    if let Some(v) = &arch {
        result.push_fact(FactName::Architecture, v);
    }

    if !collected_any {
        result.status = Status::Unavailable;
        result.set_summary("System summary could not be collected.");
        return result;
    }

    let name = kernel_name.unwrap_or_else(|| "Linux".to_string());
    let release = kernel_release.unwrap_or_else(|| "unknown".to_string());
    result.set_summary(&format!("{name} {release}"));
    result
}

/// Extract a sanitized store or generation name from a symlink target: the
/// final path component, bounded in length. The Nix store is not traversed.
fn sanitize_store_name(target: &str, truncated: &mut bool) -> String {
    let name = target.rsplit('/').next().unwrap_or(target).to_string();
    bounded(&name, MAX_GENERATION_BYTES, truncated)
}

/// Current generation: read the fixed NixOS generation links.
pub fn observe_current_generation(source: &dyn ReadOnlySource) -> DiagnosticResult {
    let mut result = DiagnosticResult::new(Capability::CurrentGeneration);

    for link in GENERATION_LINKS {
        if let Ok(target) = source.read_link(link) {
            let name = sanitize_store_name(&target, &mut result.truncated);
            result.push_fact(FactName::Generation, &name);
            result.set_summary(&format!("NixOS generation: {name}"));
            return result;
        }
    }

    result.status = Status::Unavailable;
    result.set_summary("No current NixOS generation link is present.");
    result
}

fn format_bytes(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = KIB * 1024;
    const GIB: u64 = MIB * 1024;
    if bytes >= GIB {
        format!("{:.1} GiB", bytes as f64 / GIB as f64)
    } else if bytes >= MIB {
        format!("{:.1} MiB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{:.1} KiB", bytes as f64 / KIB as f64)
    } else {
        format!("{bytes} B")
    }
}

/// Storage summary: `statvfs` on the fixed root path `/`.
pub fn observe_storage_summary(source: &dyn ReadOnlySource) -> DiagnosticResult {
    let mut result = DiagnosticResult::new(Capability::StorageSummary);

    let stats: StorageStats = match source.storage(ROOT_PATH) {
        Ok(stats) => stats,
        Err(_) => {
            result.status = Status::Failed;
            result.set_summary("Storage summary could not be collected.");
            return result;
        }
    };

    let total = stats.total_bytes;
    let available = stats.available_bytes;
    let used = total.saturating_sub(available);
    let used_percent = if total == 0 {
        0u64
    } else {
        (used as u128 * 100 / total as u128) as u64
    };

    result.push_fact(FactName::TotalBytes, &format_bytes(total));
    result.push_fact(FactName::AvailableBytes, &format_bytes(available));
    result.push_fact(FactName::UsedPercent, &format!("{used_percent}%"));
    result.push_fact(FactName::FilesystemStatus, "readable");
    result.set_summary(&format!(
        "Root filesystem: {used_percent}% used, {} available",
        format_bytes(available)
    ));
    result
}

fn is_card_name(name: &str) -> bool {
    let rest = name.strip_prefix("card").unwrap_or(name);
    !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit())
}

/// Read the DRM driver name for a card from its fixed `uevent` file.
fn read_driver(source: &dyn ReadOnlySource, card: &str, truncated: &mut bool) -> Option<String> {
    let path = format!("{DRM_DIR}/{card}/device/uevent");
    let data = source.read_file(&path).ok()?;
    if data.len() > MAX_UDEVENT_BYTES {
        *truncated = true;
    }
    let text = String::from_utf8_lossy(&data);
    for line in text.lines() {
        if let Some(driver) = line.strip_prefix("DRIVER=") {
            let driver = driver.trim();
            if driver.is_empty() {
                return None;
            }
            return Some(bounded(driver, MAX_RELEASE_LINE_BYTES, truncated));
        }
    }
    None
}

/// Graphics summary: a sanitized view of the fixed `/sys/class/drm` entries.
pub fn observe_graphics_summary(source: &dyn ReadOnlySource) -> DiagnosticResult {
    let mut result = DiagnosticResult::new(Capability::GraphicsSummary);

    let entries = match source.read_dir(DRM_DIR) {
        Ok(entries) => entries,
        Err(_) => {
            result.status = Status::Unavailable;
            result.set_summary("No graphics information is available.");
            return result;
        }
    };

    let mut cards: Vec<String> = entries
        .into_iter()
        .filter(|name| is_card_name(name))
        .take(MAX_DRM_CARDS + 1)
        .collect();

    if cards.len() > MAX_DRM_CARDS {
        cards.truncate(MAX_DRM_CARDS);
        result.truncated = true;
    }

    if cards.is_empty() {
        result.status = Status::Unavailable;
        result.set_summary("No graphics adapters are available.");
        return result;
    }

    let mut drivers = std::collections::BTreeSet::new();
    for card in &cards {
        if let Some(driver) = read_driver(source, card, &mut result.truncated) {
            drivers.insert(driver);
        }
    }

    // Counts are pushed first so they are never dropped by the fact limit even
    // when many per-card facts are present.
    result.push_fact(FactName::AdapterCount, &cards.len().to_string());
    result.push_fact(FactName::DriverCount, &drivers.len().to_string());

    for card in &cards {
        let name = bounded(card, MAX_DRM_IDENTIFIER_BYTES, &mut result.truncated);
        result.push_fact(FactName::Adapter, &name);
    }
    for driver in drivers {
        result.push_fact(FactName::Driver, &driver);
    }
    result.set_summary(&format!("{} graphics adapter(s) detected", cards.len()));
    result
}
