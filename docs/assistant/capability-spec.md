# Candidate assistant capability invariants

This is a candidate specification for later Systems Lean work, not a machine-checked proof.

## Live read-only diagnostics (0.0.4-F)

`loom-assistant-core` implements a closed typed capability set for live
read-only diagnostics. The five capabilities are:

* `loom-identity` — Loom identity from `/etc/loom-release` and `/etc/os-release`
  (allowlisted keys only).
* `system-summary` — operating-system identity, kernel name, kernel release, and
  architecture from `/proc/sys/kernel/*`.
* `current-generation` — the current NixOS generation from fixed symlinks
  `/run/current-system` and `/nix/var/nix/profiles/system`.
* `storage-summary` — root filesystem total, available, and used percentage via
  `statvfs` on `/`.
* `graphics-summary` — a basic DRM adapter/driver summary from `/sys/class/drm`
  with strict entry, byte, and identifier limits.

Every observation reads only fixed, allowlisted sources; no shell, no
`system()`, no `popen`, and no constructed command is used. Capability names
parse into a closed `Capability` enum; unknown names fail before any
observation. The CLI accepts only `observe <capability> --json` and rejects
filesystem paths, command strings, executable names, environment-variable
names, URLs, shell fragments, and arbitrary observation arguments.

1. A provider cannot execute a capability.
2. Unknown capabilities are rejected.
3. Current capabilities accept no model-controlled arguments.
4. No registered capability mutates system state.
5. No capability executes after completion, cancellation, or failure.
6. Tool-call, event, text, evidence, and raw-observation sizes are bounded by trusted limits.
7. Evidence is distinct from model prose.
8. Untrusted observation text cannot create provider events.
9. Unsupported protocol versions are rejected.
10. Provider failure cannot become success.
11. The assistant has no privileged channel.
12. The assistant remains useful with deterministic fake and replay providers when live inference is unavailable.
