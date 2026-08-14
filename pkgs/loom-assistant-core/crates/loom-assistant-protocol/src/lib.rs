pub const PROTOCOL_VERSION: u16 = 1;
pub const MAX_EVENT_BYTES: usize = 16 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Started {
        turn_id: String,
    },
    TextDelta {
        text: String,
    },
    ToolRequest {
        call_id: String,
        capability: String,
        arguments: Arguments,
    },
    Completed,
    Cancelled,
    Failed {
        message: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Arguments {
    EmptyObject,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnState {
    Idle,
    Running,
    Completed,
    Cancelled,
    Failed,
}

impl TurnState {
    pub fn accept(&mut self, event: &Event) -> Result<(), &'static str> {
        if *self != TurnState::Running && !matches!(event, Event::Started { .. }) {
            return Err("event after terminal state");
        }
        match event {
            Event::Started { .. } if *self == TurnState::Idle => *self = TurnState::Running,
            Event::Completed => *self = TurnState::Completed,
            Event::Cancelled => *self = TurnState::Cancelled,
            Event::Failed { .. } => *self = TurnState::Failed,
            Event::Started { .. } => return Err("turn starts once"),
            Event::TextDelta { text } if text.len() > MAX_EVENT_BYTES => {
                return Err("text event exceeds bound")
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_events_reject_trailing_events() {
        let mut state = TurnState::Idle;
        state
            .accept(&Event::Started {
                turn_id: "t".into(),
            })
            .unwrap();
        state.accept(&Event::Completed).unwrap();
        assert!(state
            .accept(&Event::TextDelta {
                text: "late".into()
            })
            .is_err());
    }
    #[test]
    fn turn_starts_once() {
        let mut state = TurnState::Idle;
        state
            .accept(&Event::Started {
                turn_id: "t".into(),
            })
            .unwrap();
        assert!(state
            .accept(&Event::Started {
                turn_id: "again".into()
            })
            .is_err());
    }
    #[test]
    fn text_is_bounded() {
        let mut state = TurnState::Idle;
        state
            .accept(&Event::Started {
                turn_id: "t".into(),
            })
            .unwrap();
        assert!(state
            .accept(&Event::TextDelta {
                text: "x".repeat(MAX_EVENT_BYTES + 1)
            })
            .is_err());
    }
}
