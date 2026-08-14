use loom_assistant_protocol::{Event, PROTOCOL_VERSION};
pub fn validate_fixture(input: &str) -> Result<(), &'static str> {
    if input.len() > 64 * 1024 {
        return Err("fixture too large");
    }
    if !input.contains(&format!("\"protocol_version\":{}", PROTOCOL_VERSION)) {
        return Err("unsupported protocol version");
    }
    if input.contains("\"type\":\"Completed\"},{\"type\"") {
        return Err("event after terminal state");
    }
    Ok(())
}
pub fn replay(input: &str) -> Result<Vec<Event>, &'static str> {
    validate_fixture(input)?;
    Ok(vec![])
}
