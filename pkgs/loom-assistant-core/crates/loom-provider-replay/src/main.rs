use loom_assistant_protocol::{Envelope, Event};

fn terminal_state(events: &[Envelope]) -> &'static str {
    match events.last().map(|envelope| &envelope.event) {
        Some(Event::Completed { .. }) => "completed",
        Some(Event::Cancelled { .. }) => "cancelled",
        Some(Event::Failed { .. }) => "failed",
        _ => "unknown",
    }
}

fn main() {
    let fixture = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "fixtures/valid-completed.json".into());
    let input = std::fs::read(&fixture).unwrap_or_default();
    match loom_provider_replay::replay(&input) {
        Ok(events) => {
            println!(
                "replay fixture accepted events={} terminal={}",
                events.len(),
                terminal_state(&events)
            );
        }
        Err(error) => {
            eprintln!("replay fixture rejected: {error}");
            std::process::exit(2);
        }
    }
}
