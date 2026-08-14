fn main() {
    let scenario = std::env::args().nth(1).unwrap_or_else(|| "answer".into());
    println!(
        "fake-provider scenario={scenario} events={}",
        loom_provider_fake::scenario(&scenario).len()
    );
}
