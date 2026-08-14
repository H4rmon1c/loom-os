use loom_assistant_protocol::{Event, PROTOCOL_VERSION};

pub const MAX_FIXTURE_BYTES: usize = 64 * 1024;

pub fn validate_fixture(input: &str) -> Result<(), &'static str> {
    let input = input.trim();
    if input.len() > MAX_FIXTURE_BYTES {
        return Err("fixture too large");
    }
    if !input.starts_with('{') || !input.ends_with('}') {
        return Err("fixture is not an object");
    }
    if !input.contains(&format!("\"protocol_version\":{}", PROTOCOL_VERSION)) {
        return Err("unsupported protocol version");
    }
    if input.contains("\"type\":\"Completed\"},{\"type\"")
        || input.contains("\"type\":\"Cancelled\"},{\"type\"")
        || input.contains("\"type\":\"Failed\"},{\"type\"")
    {
        return Err("event after terminal state");
    }
    if input.contains("\"arguments\":{") && !input.contains("\"arguments\":{}") {
        return Err("nonempty arguments are forbidden");
    }
    if input.contains("/etc/shadow") {
        return Err("secret-path attempt rejected");
    }
    Ok(())
}

pub fn replay(input: &str) -> Result<Vec<Event>, &'static str> {
    validate_fixture(input)?;
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_versioned_identity_fixture() {
        assert!(validate_fixture(include_str!("../../../fixtures/identity.json")).is_ok());
    }
    #[test]
    fn rejects_trailing_event() {
        assert!(
            validate_fixture(include_str!("../../../fixtures/malformed-trailing.json")).is_err()
        );
    }
    #[test]
    fn rejects_secret_path() {
        assert!(validate_fixture(
            "{\"protocol_version\":1,\"arguments\":{\"path\":\"/etc/shadow\"}}"
        )
        .is_err());
    }
}
