# Loom 0.0.1 threat model

Loom 0.0.1 establishes a future trust boundary but does not implement its privileged authorization broker.

## Trust boundary

Model output is untrusted. A future model must not gain authority by producing plausible text, arbitrary shell commands, or arbitrary Nix. Arbitrary Nix is privileged code: it can influence evaluation, dependency acquisition, package construction, and system activation. Only schema-validated, typed Loom options will eventually be accepted as candidate changes.

Flake inputs and binary caches are part of the supply chain. Inputs must be pinned, and binary caches and their signing keys must be explicitly trusted. This repository uses an official upstream Nixpkgs input and retains its resolved revision in `flake.lock`; it adds no third-party binary cache or trust key.

A malicious package or a compromise of a trusted upstream remains a separate supply-chain threat. Typed options reduce a model’s authority but do not prove that all trusted package sources are benign.

## Separate stages

Builds, evaluation, user approval, authorization, activation, and post-activation validation are separate stages. An evaluated configuration is not built. A built artifact is not approved. An approved candidate is not activated until a privileged component performs that action. An activated generation is not assumed healthy until validation completes.

The privileged authorization broker that will enforce this boundary is future work and is not implemented in 0.0.1.

## Recovery limits

NixOS generation rollback is useful for returning to an earlier declarative system state. It is not a substitute for authorization: an unauthorized activation remains harmful even if it can later be reversed. It is also not a data backup. Ordinary rollback does not restore mutable user data, user application state, databases, arbitrary disk contents, or firmware. User data remains outside ordinary system-generation rollback and needs a separate backup and recovery design.
