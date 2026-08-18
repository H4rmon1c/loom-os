//! The `loom-assistant-core` command-line interface.
//!
//! This is a thin, fixed wrapper around the read-only diagnostic library. It
//! accepts exactly one capability argument (a closed enum) and emits a bounded
//! versioned JSON result. It never accepts a filesystem path, command string,
//! executable name, environment variable, URL, or shell fragment; it never
//! executes a shell; and it never mutates the system.

use std::process::ExitCode;

use loom_assistant_core::{observe, Capability, SystemSource};

fn usage(program: &str) -> String {
    format!("usage: {program} observe <capability> --json")
}

fn run(args: &[String]) -> Result<(), String> {
    if args.len() != 3 {
        return Err(usage(
            args.first()
                .map(String::as_str)
                .unwrap_or("loom-assistant-core"),
        ));
    }
    if args[0] != "observe" {
        return Err(usage(&args[0]));
    }
    if args[2] != "--json" {
        return Err(usage(&args[0]));
    }

    // Parse the capability into the closed enum before any observation. An
    // unknown value fails here, before anything is read.
    let capability: Capability = args[1].parse().map_err(|_| "invalid capability")?;

    let result = observe(&SystemSource, capability);
    let json = serde_json::to_string(&result).map_err(|_| "failed to serialize result")?;
    println!("{json}");
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("loom-assistant-core: {msg}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn wrong_argument_count_is_rejected() {
        assert!(run(&args(&[])).is_err());
        assert!(run(&args(&["observe"])).is_err());
        assert!(run(&args(&["observe", "system-summary"])).is_err());
        assert!(run(&args(&["observe", "system-summary", "--json", "extra"])).is_err());
    }

    #[test]
    fn wrong_subcommand_is_rejected() {
        assert!(run(&args(&["list", "system-summary", "--json"])).is_err());
        assert!(run(&args(&["execute", "system-summary", "--json"])).is_err());
    }

    #[test]
    fn missing_json_flag_is_rejected() {
        assert!(run(&args(&["observe", "system-summary"])).is_err());
        assert!(run(&args(&["observe", "system-summary", "--text"])).is_err());
    }

    #[test]
    fn hostile_capability_names_are_rejected() {
        for bad in [
            "../../etc/shadow",
            "/etc/shadow",
            "loom-identity;id",
            "$(id)",
            "`id`",
            "system-summary --json",
            "https://example.invalid",
            "LOOM_PATH",
            "loom_identity",
            "get_loom_identity",
        ] {
            let r = run(&args(&["observe", bad, "--json"]));
            assert!(r.is_err(), "capability {bad:?} must be rejected: {r:?}");
        }
    }

    #[test]
    fn valid_capability_returns_ok() {
        // The valid path must succeed; on a non-Loom host the observation may
        // be honestly `unavailable`, but the CLI still returns Ok.
        for cap in [
            "loom-identity",
            "system-summary",
            "current-generation",
            "storage-summary",
            "graphics-summary",
        ] {
            assert!(
                run(&args(&["observe", cap, "--json"])).is_ok(),
                "capability {cap} must be accepted"
            );
        }
    }
}
