fn terminal_state(events: &[loom_assistant_protocol::Envelope]) -> &'static str {
    match events.last().map(|envelope| &envelope.event) {
        Some(loom_assistant_protocol::Event::Completed { .. }) => "completed",
        Some(loom_assistant_protocol::Event::Cancelled { .. }) => "cancelled",
        Some(loom_assistant_protocol::Event::Failed { .. }) => "failed",
        _ => "unknown",
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let ui_json = args.iter().any(|arg| arg == "--ui-json");
    let fixture = args
        .iter()
        .find(|arg| !arg.starts_with("--"))
        .cloned()
        .unwrap_or_else(|| "fixtures/valid-completed.json".into());
    let input = std::fs::read(&fixture).unwrap_or_default();

    let result = if ui_json {
        loom_provider_replay::replay_ui(&input).map(|result| {
            serde_json::to_string(&result)
                .map_err(|_| loom_provider_replay::ReplayError::InvalidFixture)
        })
    } else {
        loom_provider_replay::replay(&input).map(|events| {
            Ok(format!(
                "replay fixture accepted events={} terminal={}",
                events.len(),
                terminal_state(&events)
            ))
        })
    };

    match result {
        Ok(Ok(output)) => println!("{output}"),
        Ok(Err(_)) => {
            eprintln!("replay fixture rejected: InvalidFixture");
            std::process::exit(2);
        }
        Err(error) => {
            eprintln!("replay fixture rejected: {error}");
            std::process::exit(2);
        }
    }
}
