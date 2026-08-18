use serde::{Deserialize, Serialize};
use std::fmt;
pub const PROTOCOL_VERSION: u16 = 1;
pub const MAX_IDENTIFIER_BYTES: usize = 128;
pub const MAX_EVENT_BYTES: usize = 16 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Identifier(String);
impl Identifier {
    pub fn new(value: String) -> Result<Self, ProtocolError> {
        if value.is_empty()
            || value.len() > MAX_IDENTIFIER_BYTES
            || !value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        {
            return Err(ProtocolError::InvalidIdentifier);
        }
        Ok(Self(value))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
// Custom deserialization ensures every identifier read from the wire is
// validated by `Identifier::new` (non-empty, bounded length, allowed charset)
// rather than being accepted verbatim by a derived transparent impl.
impl<'de> Deserialize<'de> for Identifier {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Identifier::new(value).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Envelope {
    pub protocol_version: u16,
    pub provider: Identifier,
    pub event_id: Identifier,
    #[serde(flatten)]
    pub event: Event,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum Event {
    Started {
        turn_id: Identifier,
    },
    TextDelta {
        text: String,
    },
    ToolRequest {
        turn_id: Identifier,
        tool_call_id: Identifier,
        capability: Identifier,
        arguments: EmptyArguments,
    },
    Completed {
        turn_id: Identifier,
    },
    Cancelled {
        turn_id: Identifier,
    },
    Failed {
        turn_id: Identifier,
        message: String,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmptyArguments {}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnState {
    Idle,
    Running,
    Completed,
    Cancelled,
    Failed,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocolError {
    InvalidIdentifier,
    UnsupportedVersion,
    OversizedEvent,
    InvalidTransition,
    DuplicateEvent,
}
impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for ProtocolError {}
impl Envelope {
    pub fn parse(input: &[u8]) -> Result<Self, ProtocolError> {
        if input.len() > MAX_EVENT_BYTES {
            return Err(ProtocolError::OversizedEvent);
        }
        let value: Self =
            serde_json::from_slice(input).map_err(|_| ProtocolError::InvalidTransition)?;
        if value.protocol_version != PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion);
        }
        Ok(value)
    }
}
impl TurnState {
    pub fn accept(&mut self, event: &Event) -> Result<(), ProtocolError> {
        match (*self, event) {
            (TurnState::Idle, Event::Started { .. }) => {
                *self = TurnState::Running;
                Ok(())
            }
            (TurnState::Running, Event::Completed { .. }) => {
                *self = TurnState::Completed;
                Ok(())
            }
            (TurnState::Running, Event::Cancelled { .. }) => {
                *self = TurnState::Cancelled;
                Ok(())
            }
            (TurnState::Running, Event::Failed { .. }) => {
                *self = TurnState::Failed;
                Ok(())
            }
            (TurnState::Running, _) => Ok(()),
            _ => Err(ProtocolError::InvalidTransition),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict_round_trip() {
        let raw = br#"{"protocol_version":1,"provider":"fake","event_id":"e1","type":"Started","turn_id":"t1"}"#;
        assert!(matches!(
            Envelope::parse(raw).unwrap().event,
            Event::Started { .. }
        ));
    }
    #[test]
    fn unknown_field_rejected() {
        assert!(Envelope::parse(br#"{"protocol_version":1,"provider":"fake","event_id":"e1","type":"Started","turn_id":"t1","extra":1}"#).is_err());
    }
    #[test]
    fn version_rejected() {
        assert_eq!(Envelope::parse(br#"{"protocol_version":2,"provider":"fake","event_id":"e1","type":"Started","turn_id":"t1"}"#), Err(ProtocolError::UnsupportedVersion));
    }
    #[test]
    fn deserialized_identifiers_are_validated() {
        // Every identifier read from the wire must pass `Identifier::new`.
        // The outer provider/event_id and the nested turn_id are all covered.
        assert!(Envelope::parse(br#"{"protocol_version":1,"provider":"","event_id":"e1","type":"Started","turn_id":"t1"}"#).is_err());
        assert!(Envelope::parse(br#"{"protocol_version":1,"provider":"fake","event_id":"e1","type":"Started","turn_id":""}"#).is_err());
        assert!(Envelope::parse(br#"{"protocol_version":1,"provider":"fake","event_id":"bad space","type":"Started","turn_id":"t1"}"#).is_err());
        assert!(Envelope::parse(br#"{"protocol_version":1,"provider":"fake","event_id":"e1","type":"Started","turn_id":"t1"}"#).is_ok());
    }

    #[test]
    fn oversized_envelope_rejected_before_parse() {
        // A single envelope larger than MAX_EVENT_BYTES must be rejected
        // without ever being deserialized.
        let mut big = String::from(
            r#"{"protocol_version":1,"provider":"fake","event_id":"e1","type":"TextDelta","text":""#,
        );
        big.push_str(&"x".repeat(MAX_EVENT_BYTES));
        big.push_str("\"}");
        assert_eq!(
            Envelope::parse(big.as_bytes()),
            Err(ProtocolError::OversizedEvent)
        );
    }

    #[test]
    fn turn_state_transitions() {
        let mut state = TurnState::Idle;
        // Terminal events before Started are invalid.
        assert_eq!(
            state.accept(&Event::Completed {
                turn_id: Identifier::new("t1".into()).unwrap()
            }),
            Err(ProtocolError::InvalidTransition)
        );
        // Started enters Running.
        state
            .accept(&Event::Started {
                turn_id: Identifier::new("t1".into()).unwrap(),
            })
            .unwrap();
        assert_eq!(state, TurnState::Running);
        // Non-terminal events are accepted while Running.
        state
            .accept(&Event::TextDelta {
                text: "hello".into(),
            })
            .unwrap();
        assert_eq!(state, TurnState::Running);
        // A single terminal event transitions out of Running.
        state
            .accept(&Event::Completed {
                turn_id: Identifier::new("t1".into()).unwrap(),
            })
            .unwrap();
        assert_eq!(state, TurnState::Completed);
        // Events after a terminal state are invalid.
        assert_eq!(
            state.accept(&Event::TextDelta {
                text: "late".into()
            }),
            Err(ProtocolError::InvalidTransition)
        );
        // A second Started after completion is invalid.
        assert_eq!(
            state.accept(&Event::Started {
                turn_id: Identifier::new("t1".into()).unwrap()
            }),
            Err(ProtocolError::InvalidTransition)
        );
    }
}
