use serde::{Deserialize, Serialize};
use std::fmt;
pub const PROTOCOL_VERSION: u16 = 1;
pub const MAX_IDENTIFIER_BYTES: usize = 128;
pub const MAX_EVENT_BYTES: usize = 16 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
        Identifier::new(value.provider.0.clone())?;
        Identifier::new(value.event_id.0.clone())?;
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
}
