# Loom architecture

## Typed system boundary

Loom uses NixOS modules and typed `loom.*` options. Profiles remain `minimal`, `desktop`, and `gaming`; only desktop-enabled profiles select the consumer desktop experience. The future assistant remains outside this release and has no authority here.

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
