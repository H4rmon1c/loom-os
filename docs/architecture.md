# Loom architecture

## Typed system boundary

Loom uses NixOS modules and typed `loom.*` options. Profiles remain `minimal`, `desktop`, and `gaming`; only desktop-enabled profiles select the consumer desktop experience. The assistant is a read-only replay shell with no authority here.

## Assistant: deterministic replay shell

`loom-assistant` (`pkgs/loom-assistant-ui`) is a native Qt 6/QML desktop
application. It presents a conversation timeline and an activity panel, runs
fixed demonstration scenarios, and shows the replay provider's terminal state.
It is a graphical shell over `loom-provider-replay`, which remains the
authoritative protocol validator.

The Qt backend launches the replay provider through `QProcess` with the exact
Nix store executable path supplied at build time, a fixed argument array
(`--ui-json <fixture>`), no shell, no command-string construction, a short
timeout, bounded stdout and stderr, and typed failure handling. A scenario index
maps to a fixed packaged fixture path; user or provider text never becomes a
filesystem path or process argument. The provider emits machine-readable JSON
only after full replay validation succeeds, using a versioned schema
(`schema_version`, `provider`, `turn_id`, `terminal_state`, `event_count`,
validated display events) with no unbounded raw fixture content.

The QML surface renders every provider-controlled string with
`textFormat: Text.PlainText`, so provider text is inert data and is never
interpreted as HTML, Markdown, links, or executable rich text. The window shows
`Replay mode` and `Read-only` badges and a permanent notice that no model is
connected and no system changes can be made.

On NixOS, `loom.assistant.enable` (default off) installs `loom-assistant` and
the replay provider into the desktop profile. It requires `loom.desktop.enable`,
does not autostart, and adds no system service, socket, root helper, polkit
rule, or network listener. The QEMU development host enables it so the interface
is available from the Plasma application launcher.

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
