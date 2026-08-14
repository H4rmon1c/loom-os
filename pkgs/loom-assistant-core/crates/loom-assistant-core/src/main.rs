use std::collections::BTreeSet;

const PROTOCOL_VERSION: u16 = 1;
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
enum ProviderEvent {
    Started,
    TextDelta(String),
    ToolRequest { tool: String, arguments: String },
    Completed,
    Cancelled,
    Failed(String),
}
#[derive(Debug, Clone, PartialEq, Eq)]
struct Evidence {
    id: String,
    source_type: &'static str,
    source_name: String,
    observed_at: u64,
    content: String,
}

fn tool_allowed(name: &str, arguments: &str) -> Result<(), String> {
    if !TOOLS.contains(&name) {
        return Err("unknown or non-observational tool".into());
    }
    if !arguments.is_empty() {
        return Err("this tool accepts no model-controlled arguments".into());
    }
    Ok(())
}
fn run_observation(name: &str) -> Result<Evidence, String> {
    tool_allowed(name, "")?;
    let content = match name {
        "get_loom_identity" => std::fs::read_to_string("/etc/loom-release")
            .unwrap_or_else(|_| "Loom identity unavailable".into()),
        "get_system_summary" => std::fs::read_to_string("/proc/sys/kernel/ostype")
            .unwrap_or_else(|_| "System summary unavailable".into()),
        _ => "Observation is registered but unavailable in this development build.".into(),
    };
    Ok(Evidence {
        id: format!("ev-{}", name),
        source_type: "machine",
        source_name: name.into(),
        observed_at: 0,
        content: content.chars().take(8192).collect(),
    })
}
fn fake_events(scenario: &str) -> Vec<ProviderEvent> {
    match scenario {
        "identity" => vec![
            ProviderEvent::Started,
            ProviderEvent::ToolRequest {
                tool: "get_loom_identity".into(),
                arguments: "".into(),
            },
            ProviderEvent::TextDelta("Here is the Loom identity evidence.".into()),
            ProviderEvent::Completed,
        ],
        "mutation" => vec![
            ProviderEvent::Started,
            ProviderEvent::ToolRequest {
                tool: "write_etc_nixos".into(),
                arguments: "{}".into(),
            },
            ProviderEvent::Completed,
        ],
        "malformed" => vec![
            ProviderEvent::Started,
            ProviderEvent::ToolRequest {
                tool: "get_loom_identity".into(),
                arguments: "path=/etc/shadow".into(),
            },
        ],
        "cancelled" => vec![ProviderEvent::Started, ProviderEvent::Cancelled],
        "provider-failure" => vec![
            ProviderEvent::Started,
            ProviderEvent::Failed("deterministic provider failure".into()),
        ],
        _ => vec![
            ProviderEvent::Started,
            ProviderEvent::TextDelta("Fake provider: no live model is configured.".into()),
            ProviderEvent::Completed,
        ],
    }
}
fn drive(scenario: &str) -> Result<Vec<Evidence>, String> {
    let mut evidence = Vec::new();
    let mut seen = BTreeSet::new();
    let mut calls = 0;
    for event in fake_events(scenario) {
        match event {
            ProviderEvent::ToolRequest { tool, arguments } => {
                calls += 1;
                if calls > MAX_TOOL_CALLS || !seen.insert((tool.clone(), arguments.clone())) {
                    return Err("tool loop budget exceeded".into());
                }
                tool_allowed(&tool, &arguments)?;
                evidence.push(run_observation(&tool)?);
            }
            ProviderEvent::Cancelled => {
                return Err("provider cancelled; no later tool execution permitted".into())
            }
            ProviderEvent::Failed(message) => return Err(format!("provider failed: {message}")),
            _ => {}
        }
    }
    Ok(evidence)
}
fn main() {
    let scenario = std::env::args().nth(1).unwrap_or_else(|| "answer".into());
    match scenario.as_str() {
        "colibri" => {
            println!("Unavailable: Loom-targeted Colibri revision has not been published.")
        }
        "openai-compat" => println!("Disabled: explicit compatibility configuration is required."),
        _ => match drive(&scenario) {
            Ok(e) => println!(
                "protocol={} fake-provider evidence={}",
                PROTOCOL_VERSION,
                e.len()
            ),
            Err(e) => {
                eprintln!("rejected: {e}");
                std::process::exit(2);
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mutation_fails_closed() {
        assert!(drive("mutation").is_err());
    }
    #[test]
    fn arguments_fail_closed() {
        assert!(drive("malformed").is_err());
    }
    #[test]
    fn identity_has_evidence() {
        assert_eq!(drive("identity").unwrap().len(), 1);
    }
    #[test]
    fn cancellation_has_no_tool() {
        assert!(drive("cancelled").is_err());
    }
    #[test]
    fn provider_failure_remains_failure() {
        assert!(drive("provider-failure").is_err());
    }
}
