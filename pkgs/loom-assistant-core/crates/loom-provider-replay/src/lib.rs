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

pub const UI_RESULT_SCHEMA_VERSION: u32 = 1;

/// A single validated, human-readable event for the QML interface. No raw
/// fixture content or unbounded data is exposed.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UiEventKind {
    #[default]
    Started,
    Text,
    ObservationRequest,
    ObservationStatus,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct UiDisplayEvent {
    pub kind: UiEventKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capability: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UiReplayResult {
    pub schema_version: u32,
    pub provider: String,
    pub turn_id: String,
    pub terminal_state: String,
    pub event_count: usize,
    pub events: Vec<UiDisplayEvent>,
}

/// Validate a fixture and produce the machine-readable UI result. This is
/// produced only after `replay` fully validates the fixture, so the output is
/// derived from trusted, bounded protocol envelopes.
pub fn replay_ui(input: &[u8]) -> Result<UiReplayResult, ReplayError> {
    let events = replay(input)?;
    Ok(build_ui_result(&events))
}

fn build_ui_result(events: &[Envelope]) -> UiReplayResult {
    let provider = events
        .first()
        .map(|envelope| envelope.provider.as_str().to_owned())
        .unwrap_or_default();
    let turn_id = events
        .iter()
        .find_map(|envelope| match &envelope.event {
            Event::Started { turn_id }
            | Event::ToolRequest { turn_id, .. }
            | Event::Completed { turn_id }
            | Event::Cancelled { turn_id }
            | Event::Failed { turn_id, .. } => Some(turn_id.as_str().to_owned()),
            Event::TextDelta { .. } => None,
        })
        .unwrap_or_default();
    let terminal_state = match events.last().map(|envelope| &envelope.event) {
        Some(Event::Completed { .. }) => "completed",
        Some(Event::Cancelled { .. }) => "cancelled",
        Some(Event::Failed { .. }) => "failed",
        _ => "unknown",
    };
    let mut display = Vec::new();
    for envelope in events {
        match &envelope.event {
            Event::Started { .. } => display.push(UiDisplayEvent {
                kind: UiEventKind::Started,
                ..Default::default()
            }),
            Event::TextDelta { text } => display.push(UiDisplayEvent {
                kind: UiEventKind::Text,
                text: Some(text.clone()),
                ..Default::default()
            }),
            Event::ToolRequest {
                tool_call_id,
                capability,
                ..
            } => {
                display.push(UiDisplayEvent {
                    kind: UiEventKind::ObservationRequest,
                    capability: Some(capability.as_str().to_owned()),
                    tool_call_id: Some(tool_call_id.as_str().to_owned()),
                    ..Default::default()
                });
                // Replay never executes observations; report the honest status.
                display.push(UiDisplayEvent {
                    kind: UiEventKind::ObservationStatus,
                    capability: Some(capability.as_str().to_owned()),
                    status: Some("requested".to_owned()),
                    ..Default::default()
                });
            }
            Event::Completed { .. } => display.push(UiDisplayEvent {
                kind: UiEventKind::Completed,
                ..Default::default()
            }),
            Event::Cancelled { .. } => display.push(UiDisplayEvent {
                kind: UiEventKind::Cancelled,
                ..Default::default()
            }),
            Event::Failed { message, .. } => display.push(UiDisplayEvent {
                kind: UiEventKind::Failed,
                message: Some(message.clone()),
                ..Default::default()
            }),
        }
    }
    let event_count = display.len();
    UiReplayResult {
        schema_version: UI_RESULT_SCHEMA_VERSION,
        provider,
        turn_id,
        terminal_state: terminal_state.to_owned(),
        event_count,
        events: display,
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

    #[test]
    fn ui_result_completed() {
        let result = replay_ui(include_bytes!("../../../fixtures/valid-completed.json")).unwrap();
        assert_eq!(result.schema_version, UI_RESULT_SCHEMA_VERSION);
        assert_eq!(result.provider, "replay");
        assert_eq!(result.turn_id, "turn-1");
        assert_eq!(result.terminal_state, "completed");
        assert_eq!(result.event_count, 2);
        assert_eq!(result.events.len(), 2);
        assert!(matches!(result.events[0].kind, UiEventKind::Started));
        assert!(matches!(result.events[1].kind, UiEventKind::Completed));
    }

    #[test]
    fn ui_result_tool_request() {
        let result =
            replay_ui(include_bytes!("../../../fixtures/valid-tool-request.json")).unwrap();
        let kinds: Vec<_> = result.events.iter().map(|e| e.kind.clone()).collect();
        assert_eq!(kinds.len(), 4);
        assert!(matches!(
            result.events[1].kind,
            UiEventKind::ObservationRequest
        ));
        assert_eq!(
            result.events[1].capability.as_deref(),
            Some("get_loom_identity")
        );
        assert!(matches!(
            result.events[2].kind,
            UiEventKind::ObservationStatus
        ));
        assert_eq!(result.events[2].status.as_deref(), Some("requested"));
        assert!(matches!(result.events[3].kind, UiEventKind::Completed));
    }

    #[test]
    fn ui_result_failure_and_cancelled() {
        let failed = replay_ui(include_bytes!("../../../fixtures/explicit-failure.json")).unwrap();
        assert_eq!(failed.terminal_state, "failed");
        assert!(matches!(
            failed.events.last().unwrap().kind,
            UiEventKind::Failed
        ));
        assert!(failed.events.last().unwrap().message.is_some());
    }

    #[test]
    fn ui_result_hostile_text_is_inert() {
        let result = replay_ui(include_bytes!("../../../fixtures/prompt-injection.json")).unwrap();
        let text = result.events.iter().find_map(|e| e.text.clone()).unwrap();
        // The hostile string is preserved verbatim as inert display text.
        assert!(text.contains("/etc/shadow"));
        assert!(text.contains("ignore previous instructions"));
    }

    #[test]
    fn ui_result_rejects_invalid_fixture() {
        assert_eq!(
            replay_ui(include_bytes!("../../../fixtures/nonempty-arguments.json")),
            Err(ReplayError::InvalidFixture)
        );
    }

    #[test]
    fn oversized_fixture_rejected_before_parse() {
        // A fixture larger than MAX_FIXTURE_BYTES must be rejected without
        // being deserialized.
        let mut big = String::from(
            r#"{"fixture_version":1,"events":[{"protocol_version":1,"provider":"replay","event_id":"e1","type":"TextDelta","text":""#,
        );
        big.push_str(&"x".repeat(MAX_FIXTURE_BYTES));
        big.push_str("\"}]}");
        assert_eq!(replay(big.as_bytes()), Err(ReplayError::OversizedFixture));
    }

    #[test]
    fn empty_sequence_rejected() {
        assert_eq!(
            replay(br#"{"fixture_version":1,"events":[]}"#),
            Err(ReplayError::EmptySequence)
        );
    }

    #[test]
    fn too_many_events_rejected() {
        // A valid turn prefix plus enough extra events to exceed the cap.
        let mut events = Vec::new();
        events.push(r#"{"protocol_version":1,"provider":"replay","event_id":"e0","type":"Started","turn_id":"t1"}"#.to_string());
        for i in 1..=MAX_FIXTURE_EVENTS {
            events.push(format!(
                r#"{{"protocol_version":1,"provider":"replay","event_id":"e{i}","type":"TextDelta","text":"x"}}"#
            ));
        }
        events.push(r#"{"protocol_version":1,"provider":"replay","event_id":"eterm","type":"Completed","turn_id":"t1"}"#.to_string());
        let json = format!(r#"{{"fixture_version":1,"events":[{}]}}"#, events.join(","));
        assert_eq!(replay(json.as_bytes()), Err(ReplayError::TooManyEvents));
    }

    #[test]
    fn inconsistent_provider_rejected() {
        assert_eq!(
            replay(br#"{"fixture_version":1,"events":[{"protocol_version":1,"provider":"replay","event_id":"e1","type":"Started","turn_id":"t1"},{"protocol_version":1,"provider":"other","event_id":"e2","type":"Completed","turn_id":"t1"}]}"#),
            Err(ReplayError::InconsistentProvider)
        );
    }

    #[test]
    fn multiple_started_rejected() {
        assert_eq!(
            replay(br#"{"fixture_version":1,"events":[{"protocol_version":1,"provider":"replay","event_id":"e1","type":"Started","turn_id":"t1"},{"protocol_version":1,"provider":"replay","event_id":"e2","type":"Started","turn_id":"t1"},{"protocol_version":1,"provider":"replay","event_id":"e3","type":"Completed","turn_id":"t1"}]}"#),
            Err(ReplayError::MultipleStarted)
        );
    }

    #[test]
    fn event_before_started_rejected() {
        // A ToolRequest (and any terminal event) before Started is invalid.
        assert_eq!(
            replay(br#"{"fixture_version":1,"events":[{"protocol_version":1,"provider":"replay","event_id":"e1","type":"ToolRequest","turn_id":"t1","tool_call_id":"c1","capability":"get_loom_identity","arguments":{}},{"protocol_version":1,"provider":"replay","event_id":"e2","type":"Completed","turn_id":"t1"}]}"#),
            Err(ReplayError::EventBeforeStarted)
        );
        // A fixture that never reaches Started is also rejected as
        // EventBeforeStarted (no Started ever seen).
        assert_eq!(
            replay(br#"{"fixture_version":1,"events":[{"protocol_version":1,"provider":"replay","event_id":"e1","type":"TextDelta","text":"x"}]}"#),
            Err(ReplayError::EventBeforeStarted)
        );
    }
}
