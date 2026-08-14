use loom_assistant_protocol::{EmptyArguments, Envelope, Event, Identifier, PROTOCOL_VERSION};
fn id(value: &str) -> Identifier {
    Identifier::new(value.into()).unwrap()
}
pub fn scenario(name: &str) -> Vec<Envelope> {
    let provider = id("fake");
    match name {
        "identity" => vec![
            Envelope {
                protocol_version: PROTOCOL_VERSION,
                provider: provider.clone(),
                event_id: id("e1"),
                event: Event::Started { turn_id: id("t1") },
            },
            Envelope {
                protocol_version: PROTOCOL_VERSION,
                provider,
                event_id: id("e2"),
                event: Event::ToolRequest {
                    turn_id: id("t1"),
                    tool_call_id: id("c1"),
                    capability: id("get_loom_identity"),
                    arguments: EmptyArguments {},
                },
            },
        ],
        _ => vec![Envelope {
            protocol_version: PROTOCOL_VERSION,
            provider,
            event_id: id("e1"),
            event: Event::Started { turn_id: id("t1") },
        }],
    }
}
