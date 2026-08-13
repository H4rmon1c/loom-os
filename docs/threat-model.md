# Loom threat model

Model output is untrusted. A future model must not gain authority by producing plausible text, arbitrary shell commands, or arbitrary Nix. Only schema-validated, typed Loom options may eventually become candidate changes. Evaluation, building, approval, activation, and post-activation validation are separate stages.

Flake inputs and binary caches are supply-chain inputs. Loom pins its official Nixpkgs input in `flake.lock` and adds no third-party binary cache or signing key. The installed flake retains that lock and must not depend on an unauthenticated mutable remote at installation time.

## Installation boundary

Installer media is privileged: a booted ISO can partition disks and write a system. Target disk selection is destructive and must be explicit. The QEMU harness rejects host block-device paths and creates a disposable virtual disk only when the selected path does not already exist; Calamares remains responsible for user-confirmed partitioning.

The live installer’s automatic login and passwordless administrative access are useful only while installing. They must not survive into the installed system. The installed payload excludes installer users and privileges, uses a Calamares-created user, and keeps SSH disabled.

The ISO carries a local pinned Loom configuration rather than cloning from a mutable remote. This reduces installation-time network trust, but it does not make compromised installer media safe: users must still obtain and verify trusted installation media.

## Recovery limits

NixOS generation rollback can return to an earlier declarative system generation. It is not an authorization mechanism, does not undo all harmful side effects, and does not restore user files, application state, databases, arbitrary disk contents, secrets, or firmware. A successful system rollback does not restore user data.
