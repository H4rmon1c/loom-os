# Loom threat model

Model output is untrusted. Loom 0.0.3 has no assistant, inference, broker, arbitrary command interface, or arbitrary Nix editor. Flake inputs remain pinned and the installed flake does not depend on an unauthenticated mutable remote.

## Desktop and onboarding

Branding assets are unprivileged local data. Plasma user configuration is mutable user state and is intentionally outside system rollback; system defaults are copied only for new users and are not reapplied.

Loom Welcome runs as the signed-in user without root, Polkit, telemetry, a network client, shell invocation, or arbitrary process execution. Its fixed process allowlist is System Settings, Discover, and Flatpak with a reviewed user-level remote-add argument array.

External Flatpak repositories are a trust decision. Flathub is never enabled automatically: the user must review and confirm the explicit action. Adding a remote does not install an application. Flatpak sandboxing reduces some risk but does not remove the need to trust applications and their sources.

## Assistant (0.0.4-E)

The assistant is a read-only replay shell, not a live assistant. It has no live
language model, no network provider, no arbitrary prompt execution, no mutation
authority, no privileged broker, no automatic system repair, and makes no formal
verification claim. Provider text is untrusted inert data rendered with
`Text.PlainText`; it is never interpreted as HTML, Markdown, links, or executable
rich text.

The Qt bridge launches the replay provider with a fixed Nix store path and a
fixed argument array through `QProcess` — no shell, no command strings, bounded
stdout/stderr, and a short timeout. Scenario selection maps a fixed index to a
fixed packaged fixture path; user or provider text can never become a filesystem
path or process argument. The provider emits machine-readable JSON only after
full validation succeeds, and the backend validates the versioned schema before
exposing it to QML. Malformed, oversized, or timed-out output is rejected.

When enabled via `loom.assistant.enable`, the assistant installs as an ordinary
unprivileged desktop application available from the Plasma launcher. It does not
autostart and adds no system service, socket, root helper, polkit rule, sudo
rule, or network listener. The replay fixtures are static, offline, and
deterministic.

## Installation and recovery

Installer media is privileged and target disk selection is destructive. Installer-only automatic login and broad administrative access must not survive installation. NixOS rollback changes system configuration but does not restore personal data, application data, secrets, firmware, or other mutable state.
