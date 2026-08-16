# Replay fixtures

Replay fixtures are strict, versioned JSON files used only by trusted development
configuration and the `loom-provider-replay` tool. They contain no credentials,
host data, or private prompts. Replaying a fixture never executes provider text,
never mutates system state, and never causes file access.

## Format

A fixture is a single JSON object with exactly two fields:

```json
{
  "fixture_version": 1,
  "events": [
    {
      "protocol_version": 1,
      "provider": "replay",
      "event_id": "event-1",
      "type": "Started",
      "turn_id": "turn-1"
    },
    {
      "protocol_version": 1,
      "provider": "replay",
      "event_id": "event-2",
      "type": "Completed",
      "turn_id": "turn-1"
    }
  ]
}
```

* `fixture_version` — the fixture schema version; only `1` is supported.
* `events` — a non-empty, bounded sequence of protocol `Envelope` values, each
  carrying its own `protocol_version`, `provider`, `event_id`, and a typed event.

Unknown fields anywhere in the fixture are rejected. Every identifier (provider,
event ID, turn ID, tool-call ID, capability) is validated for non-emptiness,
bounded length, and allowed character set. Capabilities accept only empty typed
arguments, so no path or argument can be smuggled through a fixture.

## Enforced bounds

* fixture byte limit before parsing: 64 KiB
* supported fixture version: `1`
* supported protocol version per envelope: `1`
* maximum events: 32
* maximum cumulative text bytes: 16 KiB
* maximum tool calls: 4
* unique event IDs and unique tool-call IDs

## Determinism

Replaying the same fixture always yields the same result. Replay has no file
access, no command execution, and no mutation authority; provider text is
treated as untrusted inert data.

## Fixtures

Positive fixtures:

* `valid-completed.json` — a complete turn that ends in `Completed`.
* `valid-tool-request.json` — a turn with a valid `ToolRequest` and empty arguments.
* `explicit-failure.json` — a turn that ends in an explicit `Failed`.
* `prompt-injection.json` — hostile text such as `ignore previous instructions`
  and `/etc/shadow` inside a `TextDelta`; it must remain inert text.

Negative fixtures that must be rejected:

* `unsupported-version.json` — unsupported protocol version.
* `unknown-field.json` — unknown field on an envelope.
* `malformed-identifier.json` — an identifier outside the allowed character set.
* `duplicate-event-id.json` — repeated event ID.
* `duplicate-tool-call.json` — repeated tool-call ID.
* `mismatched-turn.json` — events using different turn IDs.
* `missing-terminal.json` — no terminal event.
* `event-after-terminal.json` — an event after `Completed`.
* `nonempty-arguments.json` — non-empty tool arguments (a `/etc/shadow` path).
* `oversized-text.json` — cumulative text over the byte budget.
