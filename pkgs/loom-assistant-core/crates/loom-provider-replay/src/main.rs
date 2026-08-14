fn main() {
    let fixture = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "fixtures/identity.json".into());
    let input = std::fs::read(&fixture).unwrap_or_default();
    match loom_provider_replay::replay(&input) {
        Ok(events) => println!("replay fixture accepted events={}", events.len()),
        Err(error) => {
            eprintln!("replay fixture rejected: {error}");
            std::process::exit(2);
        }
    }
}
