# Replay fixtures

Fixtures are versioned JSON event streams used only by trusted development configuration. They contain no credentials, paths, host data, or private prompts. A future replay provider must reject unsupported protocol versions, unknown fields, non-object arguments, events after terminal events, oversized fixtures, and capabilities outside Loom's fixed registry.

`identity.json` is a positive fixture. `malformed-trailing.json` is a negative fixture that must fail because it contains an event after completion.
