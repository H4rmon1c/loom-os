# Loom threat model

Model output is untrusted. Loom 0.0.3 has no assistant, inference, broker, arbitrary command interface, or arbitrary Nix editor. Flake inputs remain pinned and the installed flake does not depend on an unauthenticated mutable remote.

## Desktop and onboarding

Branding assets are unprivileged local data. Plasma user configuration is mutable user state and is intentionally outside system rollback; system defaults are copied only for new users and are not reapplied.

Loom Welcome runs as the signed-in user without root, Polkit, telemetry, a network client, shell invocation, or arbitrary process execution. Its fixed process allowlist is System Settings, Discover, and Flatpak with a reviewed user-level remote-add argument array.

External Flatpak repositories are a trust decision. Flathub is never enabled automatically: the user must review and confirm the explicit action. Adding a remote does not install an application. Flatpak sandboxing reduces some risk but does not remove the need to trust applications and their sources.

## Installation and recovery

Installer media is privileged and target disk selection is destructive. Installer-only automatic login and broad administrative access must not survive installation. NixOS rollback changes system configuration but does not restore personal data, application data, secrets, firmware, or other mutable state.
