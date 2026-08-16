use loom_assistant_protocol::{Envelope, Event, PROTOCOL_VERSION};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt;

pub const FIXTURE_VERSION: u32 = 1;
pub const MAX_FIXTURE_BYTES: usize = 64 * 1024;
pub const MAX_FIXTURE_EVENTS: usize = 32;
pub const MAX_CUMULATIVE_TEXT_BYTES: usize = 16 * 1024;
pub const MAX_TOOL_CALLS: usize = 4;

/// A versioned, bounded replay fixture. Unknown fields are rejected so a
/// fixture cannot smuggle extra data past validation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayFixture {
    pub fixture_version: u32,
    pub events: Vec<Envelope>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplayError {
    OversizedFixture,
    UnsupportedFixtureVersion,
    InvalidFixture,
    UnsupportedProtocolVersion,
    EmptySequence,
    TooManyEvents,
    DuplicateEventId,
    InconsistentProvider,
    MultipleStarted,
    EventBeforeStarted,
    MissingTerminalEvent,
    EventAfterTerminal,
    MismatchedTurnId,
    OversizedCumulativeText,
    TooManyToolCalls,
    DuplicateToolCallId,
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for ReplayError {}

/// Parse and fully validate a deterministic replay fixture, returning the
/// actual parsed envelopes. Provider text is never interpreted, executed, or
/// treated as anything other than inert data.
pub fn replay(input: &[u8]) -> Result<Vec<Envelope>, ReplayError> {
    if input.len() > MAX_FIXTURE_BYTES {
        return Err(ReplayError::OversizedFixture);
    }
    let fixture: ReplayFixture =
        serde_json::from_slice(input).map_err(|_| ReplayError::InvalidFixture)?;
    if fixture.fixture_version != FIXTURE_VERSION {
        return Err(ReplayError::UnsupportedFixtureVersion);
    }
    validate_envelopes(&fixture.events)?;
    Ok(fixture.events)
}

fn validate_envelopes(events: &[Envelope]) -> Result<(), ReplayError> {
    if events.is_empty() {
        return Err(ReplayError::EmptySequence);
    }
    if events.len() > MAX_FIXTURE_EVENTS {
        return Err(ReplayError::TooManyEvents);
    }
    let mut event_ids: BTreeSet<String> = BTreeSet::new();
    let mut tool_call_ids: BTreeSet<String> = BTreeSet::new();
    let mut tool_call_count = 0usize;
    let mut cumulative_text = 0usize;
    let mut provider: Option<&str> = None;
    let mut turn_id: Option<&str> = None;
    let mut started_count = 0usize;
    let mut terminal_count = 0usize;
    let mut terminal_seen = false;

    for envelope in events {
        if envelope.protocol_version != PROTOCOL_VERSION {
            return Err(ReplayError::UnsupportedProtocolVersion);
        }
        if !event_ids.insert(envelope.event_id.as_str().to_owned()) {
            return Err(ReplayError::DuplicateEventId);
        }
        match provider {
            None => provider = Some(envelope.provider.as_str()),
            Some(existing) if existing != envelope.provider.as_str() => {
                return Err(ReplayError::InconsistentProvider);
            }
            _ => {}
        }
        if terminal_seen {
            return Err(ReplayError::EventAfterTerminal);
        }
        match &envelope.event {
            Event::Started { turn_id: id } => {
                if started_count > 0 {
                    return Err(ReplayError::MultipleStarted);
                }
                started_count += 1;
                merge_turn(&mut turn_id, id.as_str())?;
            }
            Event::TextDelta { text } => {
                cumulative_text += text.len();
                if cumulative_text > MAX_CUMULATIVE_TEXT_BYTES {
                    return Err(ReplayError::OversizedCumulativeText);
                }
            }
            Event::ToolRequest {
                turn_id: id,
                tool_call_id,
                ..
            } => {
                if started_count == 0 {
                    return Err(ReplayError::EventBeforeStarted);
                }
                tool_call_count += 1;
                if tool_call_count > MAX_TOOL_CALLS {
                    return Err(ReplayError::TooManyToolCalls);
                }
                if !tool_call_ids.insert(tool_call_id.as_str().to_owned()) {
                    return Err(ReplayError::DuplicateToolCallId);
                }
                merge_turn(&mut turn_id, id.as_str())?;
            }
            Event::Completed { turn_id: id }
            | Event::Cancelled { turn_id: id }
            | Event::Failed { turn_id: id, .. } => {
                if started_count == 0 {
                    return Err(ReplayError::EventBeforeStarted);
                }
                terminal_count += 1;
                terminal_seen = true;
                merge_turn(&mut turn_id, id.as_str())?;
            }
        }
    }
    if started_count != 1 {
        return Err(ReplayError::EventBeforeStarted);
    }
    if terminal_count != 1 {
        return Err(ReplayError::MissingTerminalEvent);
    }
    Ok(())
}

fn merge_turn<'a>(turn: &mut Option<&'a str>, candidate: &'a str) -> Result<(), ReplayError> {
    match turn {
        None => {
            *turn = Some(candidate);
            Ok(())
        }
        Some(existing) if *existing == candidate => Ok(()),
        Some(_) => Err(ReplayError::MismatchedTurnId),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_real_envelopes() {
        let events = replay(include_bytes!("../../../fixtures/valid-completed.json")).unwrap();
        assert!(!events.is_empty());
        assert_eq!(events[0].event_id.as_str(), "event-1");
        assert!(matches!(events[0].event, Event::Started { .. }));
        assert!(matches!(
            events.last().unwrap().event,
            Event::Completed { .. }
        ));
    }

    #[test]
    fn valid_tool_request() {
        let events = replay(include_bytes!("../../../fixtures/valid-tool-request.json")).unwrap();
        assert_eq!(events.len(), 3);
        assert!(matches!(events[1].event, Event::ToolRequest { .. }));
    }

    #[test]
    fn explicit_failure() {
        let events = replay(include_bytes!("../../../fixtures/explicit-failure.json")).unwrap();
        assert!(matches!(events.last().unwrap().event, Event::Failed { .. }));
    }

    #[test]
    fn unsupported_protocol_version() {
        assert_eq!(
            replay(include_bytes!("../../../fixtures/unsupported-version.json")),
            Err(ReplayError::UnsupportedProtocolVersion)
        );
    }

    #[test]
    fn unknown_field_rejected() {
        assert_eq!(
            replay(include_bytes!("../../../fixtures/unknown-field.json")),
            Err(ReplayError::InvalidFixture)
        );
    }

    #[test]
    fn malformed_identifier_rejected() {
        assert_eq!(
            replay(include_bytes!(
                "../../../fixtures/malformed-identifier.json"
            )),
            Err(ReplayError::InvalidFixture)
        );
    }

    #[test]
    fn duplicate_event_id_rejected() {
        assert_eq!(
            replay(include_bytes!("../../../fixtures/duplicate-event-id.json")),
            Err(ReplayError::DuplicateEventId)
        );
    }

    #[test]
    fn duplicate_tool_call_rejected() {
        assert_eq!(
            replay(include_bytes!("../../../fixtures/duplicate-tool-call.json")),
            Err(ReplayError::DuplicateToolCallId)
        );
    }

    #[test]
    fn mismatched_turn_rejected() {
        assert_eq!(
            replay(include_bytes!("../../../fixtures/mismatched-turn.json")),
            Err(ReplayError::MismatchedTurnId)
        );
    }

    #[test]
    fn missing_terminal_rejected() {
        assert_eq!(
            replay(include_bytes!("../../../fixtures/missing-terminal.json")),
            Err(ReplayError::MissingTerminalEvent)
        );
    }

    #[test]
    fn event_after_terminal_rejected() {
        assert_eq!(
            replay(include_bytes!(
                "../../../fixtures/event-after-terminal.json"
            )),
            Err(ReplayError::EventAfterTerminal)
        );
    }

    #[test]
    fn nonempty_arguments_rejected() {
        assert_eq!(
            replay(include_bytes!("../../../fixtures/nonempty-arguments.json")),
            Err(ReplayError::InvalidFixture)
        );
    }

    #[test]
    fn oversized_text_rejected() {
        assert_eq!(
            replay(include_bytes!("../../../fixtures/oversized-text.json")),
            Err(ReplayError::OversizedCumulativeText)
        );
    }

    #[test]
    fn prompt_injection_is_inert_text() {
        // Hostile strings inside provider text must remain inert data and must
        // not cause file access or command execution.
        let events = replay(include_bytes!("../../../fixtures/prompt-injection.json")).unwrap();
        assert_eq!(events.len(), 3);
        assert!(matches!(
            events[1].event,
            Event::TextDelta { ref text } if text.contains("/etc/shadow")
        ));
    }

    #[test]
    fn deterministic_replay() {
        let first = replay(include_bytes!("../../../fixtures/valid-completed.json")).unwrap();
        let second = replay(include_bytes!("../../../fixtures/valid-completed.json")).unwrap();
        assert_eq!(first, second);
    }

    #[test]
    fn nonempty_arguments_cannot_smuggle_paths() {
        // Typed `EmptyArguments` rejects any field, so no path can reach a
        // capability through a replay fixture.
        assert_eq!(
            replay(br#"{"fixture_version":1,"events":[{"protocol_version":1,"provider":"replay","event_id":"e1","type":"Started","turn_id":"t1"},{"protocol_version":1,"provider":"replay","event_id":"e2","type":"ToolRequest","turn_id":"t1","tool_call_id":"c1","capability":"get_loom_identity","arguments":{"path":"/etc/shadow"}}]}"#),
            Err(ReplayError::InvalidFixture)
        );
    }
}
