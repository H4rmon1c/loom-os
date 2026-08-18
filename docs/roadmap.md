# Loom roadmap

## Completed

* **0.0.1:** pinned declarative NixOS reference system, Plasma 6, QEMU target, installer ISO, profiles, and smoke test.
* **0.0.2:** verified installable system with a pinned editable installed flake and release identity.
* **0.0.3:** consumer desktop and onboarding — familiar Plasma defaults, restrained
  Loom branding, Loom Welcome, and explicit Flatpak onboarding.
* **0.0.4:** delivered as narrow checkpoints:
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
  * **0.0.4-E — graphical replay interface.** `loom-assistant` is a native Qt 6/QML
    shell (package `pkgs/loom-assistant-ui`) that runs fixed demonstration
    scenarios through `loom-provider-replay --ui-json`. It has no live language
    model, no network provider, no arbitrary prompt execution, no mutation
    authority, no privileged broker, no automatic system repair, and makes no
    formal verification claim. All provider text is rendered as inert plain text.
  * **Timeline-layout repair.** The replay timeline layout was corrected so that
    conversation turns render without overlapping.
  * **0.0.4-F — live read-only diagnostics.** The graphical assistant gains a
    `System` mode (the default) that collects real local read-only diagnostics
    through the `loom-assistant-core` binary and renders them as a compact
    inspection layout. The five capabilities are a closed typed set
    (`loom-identity`, `system-summary`, `current-generation`, `storage-summary`,
    `graphics-summary`); every observation uses fixed, allowlisted sources; and
    results use a bounded, versioned JSON schema. The deterministic replay
    interface is preserved under a separate `Replay Lab` mode. There is still no
    live language model, no network provider, no arbitrary prompt execution, no
    mutation authority, and no privileged broker.
  * **0.0.4-G — release audit and freeze.** 0.0.4 was closed with a release audit
    (see `docs/releases/0.0.4-audit.md`) and released as tag `v0.0.4`,
    corresponding to commit `85e55d8`. Live inference remains deferred.

## 0.0.5 — CI foundation and typed action planning

* **0.0.5-A — continuous integration foundation.** This checkpoint turns the
  existing local validation discipline into automated, reproducible GitHub
  checks without adding assistant capabilities or changing runtime behavior: a
  read-only GitHub Actions workflow, an authoritative pinned Nix development
  shell, and this cycle's CI documentation. See `docs/ci.md`.
* **0.0.5-B — typed action planner.** The next functional checkpoint: a typed
  action-plan schema and validator with no execution authority.

## Later work

1. Candidate-generation diff and validation
2. Privileged authorization broker
3. Local and remote inference
4. Carbonado backup and recovery integration
5. Smart-card authorization
6. Physical hardware qualification
