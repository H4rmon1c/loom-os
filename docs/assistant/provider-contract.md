# Loom Assistant provider contract

Protocol version 1 is a provider-to-engine event stream. Providers emit `Started`, bounded `TextDelta`, `ToolRequest`, `Completed`, `Cancelled`, or `Failed`. The trusted engine owns the state machine and rejects unsupported versions, unknown fields, invalid ordering, terminal trailing events, duplicate call identifiers, non-object arguments, nonempty observation arguments, and requests outside the fixed read-only catalog.

A provider requests a capability by stable name; it never executes one. Capabilities accept no model-controlled arguments in this checkpoint. The engine applies event, text, evidence, and tool-call budgets before dispatch. Cancellation, failure, and completion are terminal.

Evidence is distinct from provider prose. It records capability, source, collection time, status, typed facts, bounded raw observation data, and truncation. Observation text is untrusted data and cannot create events or capabilities.

Future adapters, including Hunter's unpublished Colibri adapter, must convert their stream into this contract. They must not expose filesystem access, process execution, root authority, arbitrary tools, or model-selected network destinations.

## Deterministic replay (0.0.4-D)

`loom-provider-replay` consumes strict, versioned JSON fixtures and returns the
actual parsed `Envelope` sequence. A fixture is a single object with
`fixture_version` and a bounded `events` array; every envelope carries its own
`protocol_version`, `provider`, `event_id`, and a typed event. See
`pkgs/loom-assistant-core/fixtures/README.md` for the exact format.

Enforced replay bounds: a 64 KiB fixture byte limit before parsing, fixture
version `1`, protocol version `1` per envelope, a non-empty sequence, unique
event IDs, one consistent provider, exactly one `Started`, one consistent turn
ID, no event before `Started`, exactly one terminal event (`Completed`,
`Cancelled`, or `Failed`) that is last, a 32-event cap, a 16 KiB cumulative text
budget, a 4-tool-call cap, unique tool-call IDs, and empty typed arguments.
Unknown fields are rejected, and every deserialized identifier is validated.

Replay is deterministic: replaying the same fixture twice yields identical
results. Replay never executes or interprets provider text, never reads or
writes files, and has no mutation authority. Hostile strings such as
`/etc/shadow` inside provider text are inert data. Because capabilities accept
only `EmptyArguments`, arbitrary paths cannot be smuggled through a fixture.

Limitations: replay only validates and returns already-typed event streams; it
does not execute capabilities, does not produce live evidence, and does not
enforce that requested capabilities exist in the assistant-core registry (that
remains a dispatch-time check). The full typed-facts system and a complete
trusted diagnostic runtime are not yet built.
