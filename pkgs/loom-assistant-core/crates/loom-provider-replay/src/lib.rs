use loom_assistant_protocol::{Envelope, ProtocolError, TurnState};
pub const MAX_FIXTURE_BYTES: usize = 64 * 1024;
pub const MAX_FIXTURE_EVENTS: usize = 32;
pub fn replay(input: &[u8]) -> Result<Vec<Envelope>, ProtocolError> {
    if input.len() > MAX_FIXTURE_BYTES {
        return Err(ProtocolError::OversizedEvent);
    }
    let events: Vec<Envelope> =
        serde_json::from_slice(input).map_err(|_| ProtocolError::InvalidTransition)?;
    if events.is_empty() || events.len() > MAX_FIXTURE_EVENTS {
        return Err(ProtocolError::InvalidTransition);
    }
    let mut state = TurnState::Idle;
    for event in &events {
        state.accept(&event.event)?;
    }
    if !matches!(
        state,
        TurnState::Completed | TurnState::Cancelled | TurnState::Failed
    ) {
        return Err(ProtocolError::InvalidTransition);
    }
    Ok(events)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn returns_events() {
        assert_eq!(
            replay(include_bytes!("../../../fixtures/identity.json"))
                .unwrap()
                .len(),
            3
        );
    }
    #[test]
    fn rejects_trailing() {
        assert!(replay(include_bytes!("../../../fixtures/malformed-trailing.json")).is_err());
    }
    #[test]
    fn deterministic() {
        assert_eq!(
            replay(include_bytes!("../../../fixtures/identity.json")).unwrap(),
            replay(include_bytes!("../../../fixtures/identity.json")).unwrap()
        );
    }
}
