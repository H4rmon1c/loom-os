# Loom architecture

## Typed system boundary

Loom uses NixOS modules and typed `loom.*` options. Profiles remain `minimal`, `desktop`, and `gaming`; only desktop-enabled profiles select the consumer desktop experience. The assistant is a read-only diagnostics and replay shell with no authority here.

## Assistant: live read-only diagnostics and replay lab

`loom-assistant` (`pkgs/loom-assistant-ui`) is a native Qt 6/QML desktop
application with two modes. **System** (the default) collects real local
read-only diagnostics through the `loom-assistant-core` binary and renders them
in a compact inspection layout. **Replay Lab** preserves the deterministic
demonstration interface: a conversation timeline and activity panel running
fixed scenarios through `loom-provider-replay`, the authoritative protocol
validator. Both modes are safe and honest; neither has any live language model,
network provider, arbitrary prompt execution, mutation authority, privileged
broker, or formal verification claim. The window shows `Local diagnostics`,
`Read-only`, and `No model connected`.

The `System` view presents five fixed user-selected actions — Loom identity,
System summary, Current generation, Storage, and Graphics. Selecting an action
runs exactly one capability and renders its status, concise summary, fact rows,
and truncation notice. The diagnostics are never presented as an AI-generated
conversation.

The `loom-assistant-core` library owns the diagnostics. The five capabilities
are a closed typed Rust enum (`loom-identity`, `system-summary`,
`current-generation`, `storage-summary`, `graphics-summary`); unknown names fail
before any observation. Each observation reads only fixed, allowlisted sources
(`/etc/loom-release`, `/etc/os-release`, `/proc/sys/kernel/*`,
`/run/current-system`, `/nix/var/nix/profiles/system`, `/`, and
`/sys/class/drm`). No shell, no `system()`, no `popen`, and no constructed
command is used. Results use a bounded, versioned Serde schema
(`schema_version`, `capability`, `status` of `collected`/`unavailable`/`failed`,
a bounded `summary`, bounded typed `facts`, and `truncated`) with closed fact
names. Unavailable or failed data is represented honestly.

The Qt backend launches `loom-assistant-core` through `QProcess` with the exact
Nix store executable path supplied at build time, a fixed argument array
(`observe <capability> --json`), no shell, no command-string construction, a
short timeout, bounded stdout and stderr, and strict JSON schema validation. A
UI action index maps to a compile-time allowlisted capability; unknown indexes
are rejected locally without starting a process. Diagnostic results are cleared
before a new result is displayed. The replay provider is launched the same way
with a fixed argument array (`--ui-json <fixture>`); a scenario index maps to a
fixed packaged fixture path. User or provider text never becomes a filesystem
path, capability, or process argument.

The QML surface renders every backend-controlled string with
`textFormat: Text.PlainText`, so backend text is inert data and is never
interpreted as HTML, Markdown, links, or executable rich text. A disabled prompt
field shows `Live inference is not connected in Loom 0.0.4.` Switching modes
does not duplicate the model.

On NixOS, `loom.assistant.enable` (default off) installs `loom-assistant`, the
assistant core, the replay provider, and the fixed replay fixtures into the
desktop profile. It requires `loom.desktop.enable`, does not autostart, and adds
no system service, socket, root helper, polkit rule, or network listener. The
QEMU development host enables it so the interface is available from the Plasma
application launcher.

## Desktop defaults without user-policy enforcement

`modules/experience.nix` packages a small set of Plasma defaults. `/etc/xdg/kdeglobals` provides system KConfig defaults, while `/etc/skel/.config/` provides the initial panel, pinned applications, double-click behavior, dark color scheme, and wallpaper for accounts created by Calamares. This is copied once at account creation. Loom never reapplies it at login or activation, so user changes to panels, themes, wallpapers, shortcuts, widgets, and notifications persist independently of system generations.

## Branding and Welcome packages

`pkgs/loom-branding` packages original editable SVG branding assets. `pkgs/loom-welcome` is a local Qt 6/QML application with normal desktop and AppStream metadata. Neither package downloads content during its build.

Welcome has a deliberately small process allowlist: KDE System Settings, Discover, and the Flatpak executable. Their paths are substituted from the Nix store at build time. The Flatpak action has a fixed user-level remote name and URL; no shell, root access, arbitrary executable, URL, or command input is present.

## First-run and Flatpak state

The system installs an XDG autostart entry. On autostart, Welcome reads its own per-user INI file beneath the XDG configuration location. It shows again until Finish writes completion. A user may request another automatic presentation or open it manually from the launcher. One user’s state cannot affect another’s.

Flathub is absent by default. After explicit confirmation, Welcome runs only `flatpak remote-add --user --if-not-exists` for the reviewed official Flathub URL. This changes no Loom system configuration and installs no application.

## Installer handoff and identity

The ISO carries a pinned editable Loom flake, copied modules, and generated target hardware configuration into `/etc/nixos`. The release module derives Loom identity from `VERSION`, retaining NixOS provenance with `ID_LIKE=nixos` and `NIXOS_ANCESTRY=NixOS`. Installer privileges remain confined to installer media; installed systems have ordinary password-required administration and no SSH.
