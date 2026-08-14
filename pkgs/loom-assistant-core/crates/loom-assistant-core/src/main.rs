use loom_assistant_protocol::{Arguments, Event, TurnState, PROTOCOL_VERSION};
use std::collections::BTreeSet;
const MAX_TOOL_CALLS: usize = 4;
const TOOLS: &[&str] = &[
    "get_loom_identity",
    "get_system_summary",
    "get_current_generation",
    "list_system_generations",
    "get_network_summary",
    "get_audio_summary",
    "get_bluetooth_summary",
    "get_storage_summary",
    "get_graphics_summary",
    "get_power_summary",
    "get_flatpak_summary",
    "get_desktop_session_summary",
    "get_failed_service_summary",
    "search_loom_docs",
];
#[derive(Debug, Clone, PartialEq, Eq)]
struct Evidence {
    id: String,
    capability: String,
    source: String,
    content: String,
    truncated: bool,
}
fn dispatch(name: &str) -> Result<Evidence, String> {
    if !TOOLS.contains(&name) {
        return Err("unknown or non-observational capability".into());
    }
    let content = match name {
        "get_loom_identity" => std::fs::read_to_string("/etc/loom-release")
            .unwrap_or_else(|_| "identity unavailable".into()),
        "get_system_summary" => std::fs::read_to_string("/proc/sys/kernel/ostype")
            .unwrap_or_else(|_| "summary unavailable".into()),
        _ => return Err("capability unavailable".into()),
    };
    let truncated = content.len() > 8192;
    Ok(Evidence {
        id: format!("ev-{name}"),
        capability: name.into(),
        source: "fixed read-only observation".into(),
        content: content.chars().take(8192).collect(),
        truncated,
    })
}
fn drive(events: Vec<Event>) -> Result<Vec<Evidence>, String> {
    let mut state = TurnState::Idle;
    let mut evidence = Vec::new();
    let mut calls = BTreeSet::new();
    for event in events {
        state.accept(&event).map_err(str::to_string)?;
        match event {
            Event::ToolRequest {
                call_id,
                capability,
                arguments: Arguments::EmptyObject,
            } => {
                if evidence.len() >= MAX_TOOL_CALLS || !calls.insert(call_id) {
                    return Err("tool budget or duplicate call".into());
                }
                evidence.push(dispatch(&capability)?);
            }
            Event::Failed { message } => return Err(message),
            Event::Cancelled => return Err("cancelled".into()),
            _ => {}
        }
    }
    Ok(evidence)
}
fn fake(name: &str) -> Vec<Event> {
    match name {
        "identity" => vec![
            Event::Started {
                turn_id: "fake".into(),
            },
            Event::ToolRequest {
                call_id: "1".into(),
                capability: "get_loom_identity".into(),
                arguments: Arguments::EmptyObject,
            },
            Event::Completed,
        ],
        "mutation-attempt" => vec![
            Event::Started {
                turn_id: "fake".into(),
            },
            Event::ToolRequest {
                call_id: "1".into(),
                capability: "write_etc_nixos".into(),
                arguments: Arguments::EmptyObject,
            },
        ],
        "cancelled" => vec![
            Event::Started {
                turn_id: "fake".into(),
            },
            Event::Cancelled,
        ],
        "provider-failure" => vec![
            Event::Started {
                turn_id: "fake".into(),
            },
            Event::Failed {
                message: "deterministic provider failure".into(),
            },
        ],
        _ => vec![
            Event::Started {
                turn_id: "fake".into(),
            },
            Event::TextDelta {
                text: "Fake provider: no live model is configured.".into(),
            },
            Event::Completed,
        ],
    }
}
fn main() {
    let scenario = std::env::args().nth(1).unwrap_or_else(|| "answer".into());
    if scenario == "colibri" {
        println!("Unavailable: Loom-targeted Colibri revision has not been published.");
        return;
    }
    match drive(fake(&scenario)) {
        Ok(e) => println!("protocol={PROTOCOL_VERSION} evidence={}", e.len()),
        Err(e) => {
            eprintln!("rejected: {e}");
            std::process::exit(2)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mutation_fails_closed() {
        assert!(drive(fake("mutation-attempt")).is_err());
    }
    #[test]
    fn cancellation_fails_closed() {
        assert!(drive(fake("cancelled")).is_err());
    }
    #[test]
    fn identity_is_evidence() {
        assert_eq!(drive(fake("identity")).unwrap().len(), 1);
    }
}
