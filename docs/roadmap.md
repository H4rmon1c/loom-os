# Loom roadmap

## Completed

* **0.0.1:** pinned declarative NixOS reference system, Plasma 6, QEMU target, installer ISO, profiles, and smoke test.
* **0.0.2:** verified installable system with a pinned editable installed flake and release identity.

## 0.0.3 — consumer desktop and onboarding

In progress: familiar Plasma defaults, restrained Loom branding, Loom Welcome, and explicit Flatpak onboarding.

## 0.0.4

0.0.4 is delivered as narrow checkpoints.

* **0.0.4-C — protocol-envelope hardening.** The provider-to-engine event stream
  is versioned and strict: `Envelope` with `protocol_version`, Serde
  serialization and deserialization, `deny_unknown_fields` on events and
  arguments, bounded identifiers, rejection of unsupported protocol versions,
  a maximum event count in the assistant core, and the five fixed read-only
  capability names.
* **0.0.4-D — deterministic replay.** The `loom-provider-replay` provider parses
  real typed fixtures with Serde, validates complete turn ordering and identity,
  returns actual parsed envelopes, rejects invalid arguments structurally, and
  treats provider text as untrusted inert data. Replay is deterministic and has
  no mutation authority.
* **0.0.4-E — QML interface (next).** The first graphical assistant surface,
  built on the deterministic replay core.

## Later work

1. Typed action planner
2. Candidate-generation diff and validation
3. Privileged authorization broker
4. Local and remote inference
5. Carbonado backup and recovery integration
6. Smart-card authorization
7. Physical hardware qualification
