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
remains a dispatch-time check). Live read-only diagnostics are handled by the
separate System mode (0.0.4-F) below, not by replay.

## Live read-only diagnostics (0.0.4-F)

The `System` mode of `loom-assistant` runs `loom-assistant-core observe
<capability> --json`. The result is a bounded, versioned Serde schema:

```json
{
  "schema_version": 1,
  "capability": "loom-identity",
  "status": "collected",
  "summary": "Loom 0.0.5-dev",
  "facts": [ { "name": "version", "value": "0.0.5-dev" } ],
  "truncated": false
}
```

`status` is one of `collected`, `unavailable`, or `failed`. `facts` are bounded
in count (16) and per-value length (256 bytes), `summary` is bounded (256
bytes), and `truncated` reports whether any bound was hit. `name` is a closed
`FactName` enum, never an arbitrary string.

Fields returned per observation:

* `loom-identity`: `version`, `name`, `nixos_ancestry`, `id`, `id_like`,
  `loom_version`, `os_version` — only allowlisted keys from `/etc/loom-release`
  and `/etc/os-release`; unknown keys are ignored. Missing release files yield
  `unavailable` or only the keys that exist.
* `system-summary`: `os_name`, `os_version`, `kernel_name`, `kernel_release`,
  `architecture` from `/proc/sys/kernel/*`; `unavailable` if the OS/kernel
  identity cannot be read.
* `current-generation`: `generation` — a sanitized store or generation name from
  the `/run/current-system` and `/nix/var/nix/profiles/system` symlinks. The
  Nix store is not recursively inspected.
* `storage-summary`: `total_bytes`, `available_bytes`, `used_percent`,
  `filesystem_status` from `statvfs("/")`; `failed` if `statvfs` fails.
* `graphics-summary`: `adapter_count`, `driver_count`, `adapter`, `driver`
  (bounded, sanitized) from `/sys/class/drm`; `unavailable` when no DRM
  information is present.

Diagnostic actions are user-selected from the UI; no model chooses capabilities.
There is no model connected and no network provider. Observations use only fixed
sources, the assistant cannot modify the system, and failures and unavailable
data are expected states that the UI renders honestly.
