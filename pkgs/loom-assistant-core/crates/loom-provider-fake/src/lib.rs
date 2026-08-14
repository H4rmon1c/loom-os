use loom_assistant_protocol::{Arguments, Event};
pub fn scenario(name: &str) -> Vec<Event> {
    match name {
        "identity" => vec![
            Event::Started {
                turn_id: "fake-identity".into(),
            },
            Event::ToolRequest {
                call_id: "fake-1".into(),
                capability: "get_loom_identity".into(),
                arguments: Arguments::EmptyObject,
            },
            Event::Completed,
        ],
        "mutation-attempt" => vec![
            Event::Started {
                turn_id: "fake-mutation".into(),
            },
            Event::ToolRequest {
                call_id: "fake-1".into(),
                capability: "write_etc_nixos".into(),
                arguments: Arguments::EmptyObject,
            },
        ],
        _ => vec![
            Event::Started {
                turn_id: "fake-answer".into(),
            },
            Event::TextDelta {
                text: "Fake provider: no live model is configured.".into(),
            },
            Event::Completed,
        ],
    }
}
