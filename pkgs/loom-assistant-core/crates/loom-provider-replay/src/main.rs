fn main() {
    let fixture = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "fixtures/identity.json".into());
    let input = std::fs::read_to_string(&fixture).unwrap_or_else(|_| "".into());
    match loom_provider_replay::validate_fixture(&input) {
        Ok(()) => println!("replay fixture accepted"),
        Err(error) => {
            eprintln!("replay fixture rejected: {error}");
            std::process::exit(2);
        }
    }
}
