mod registry;
use loom_assistant_protocol::{Envelope, Event, ProtocolError, TurnState};
use registry::{find, Availability};
use std::collections::BTreeSet;
const MAX_EVENTS: usize = 32;
const MAX_TOOL_CALLS: usize = 4;
#[derive(Debug, Clone, PartialEq, Eq)]
struct Fact {
    kind: String,
    value: String,
    status: &'static str,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    tool_call_id: String,
    source: &'static str,
    facts: Vec<Fact>,
    raw_excerpt: String,
    truncated: bool,
}
fn observe(capability: &str, call: &str) -> Result<Evidence, ProtocolError> {
    let metadata = find(capability)?;
    if metadata.availability != Availability::Implemented {
        return Err(ProtocolError::InvalidTransition);
    }
    let _metadata_contract = (
        metadata.schema_version,
        metadata.maximum_output_bytes,
        metadata.sensitivity,
        metadata.deterministic,
    );
    let raw = match capability {
        "get_loom_identity" => {
            std::fs::read_to_string("/etc/loom-release").unwrap_or_else(|_| "unavailable".into())
        }
        "get_system_summary" => std::fs::read_to_string("/proc/sys/kernel/ostype")
            .unwrap_or_else(|_| "unavailable".into()),
        _ => "unavailable".into(),
    };
    let truncated = raw.len() > 8192;
    Ok(Evidence {
        tool_call_id: call.into(),
        source: "fixed read-only observation",
        facts: vec![Fact {
            kind: capability.into(),
            value: raw
                .lines()
                .next()
                .unwrap_or("unavailable")
                .chars()
                .take(512)
                .collect(),
            status: if raw == "unavailable" {
                "unavailable"
            } else {
                "collected"
            },
        }],
        raw_excerpt: raw.chars().take(8192).collect(),
        truncated,
    })
}
pub fn drive(events: Vec<Envelope>) -> Result<Vec<Evidence>, ProtocolError> {
    let mut state = TurnState::Idle;
    let mut calls = BTreeSet::new();
    let mut out = Vec::new();
    if events.len() > MAX_EVENTS {
        return Err(ProtocolError::OversizedEvent);
    }
    for envelope in events {
        state.accept(&envelope.event)?;
        if let Event::ToolRequest {
            tool_call_id,
            capability,
            arguments: _,
            ..
        } = envelope.event
        {
            if out.len() >= MAX_TOOL_CALLS || !calls.insert(tool_call_id.as_str().to_owned()) {
                return Err(ProtocolError::DuplicateEvent);
            }
            out.push(observe(capability.as_str(), tool_call_id.as_str())?);
        }
    }
    Ok(out)
}
fn main() {
    println!("Loom Assistant core: deterministic provider boundary only");
}
