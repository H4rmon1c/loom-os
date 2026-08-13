# Loom architecture

## NixOS modules and profiles

Loom is a set of NixOS modules with typed settings beneath `loom.*`. `modules/core.nix` supplies profile defaults; the desktop, applications, gaming, recovery, and release modules each own their small portion of the configuration. Profiles remain `minimal`, `desktop`, and `gaming`. A future assistant must translate approved typed actions into this trusted option surface; arbitrary Nix and root shell commands remain out of scope.

## Release identity

`VERSION` is the single authoritative Loom version. `modules/release.nix` reads it and configures the supported NixOS distribution-identity options: Loom has `NAME=Loom`, `ID=loom`, a Loom generation label, and `LOOM_VERSION` in `/etc/os-release`. It truthfully retains its upstream ancestry with `ID_LIKE=nixos` and `NIXOS_ANCESTRY=NixOS`. `/etc/loom-release` is a compact machine-readable identity file.

## Installer handoff

The Plasma 6 ISO imports NixOS’s supported Calamares graphical installer module. Upstream Calamares normally generates a generic `/etc/nixos/configuration.nix`, which would not retain Loom’s modules or flake. Loom therefore puts a pinned payload on the ISO and narrowly patches the Calamares NixOS extension immediately after it generates target hardware and user configuration, before `nixos-install` runs.

The payload replaces the generic entry point with an editable `/etc/nixos/configuration.nix`, copies `flake.nix`, the pinned `flake.lock`, `VERSION`, and Loom modules into `/etc/nixos`, and preserves Calamares’s generated selections in `installer-generated.nix`. `hardware-configuration.nix` remains the target-specific file produced by `nixos-generate-config`. The installed flake therefore uses only local editable files and a locked Nixpkgs input; it does not reference the original checkout, a developer home directory, or the detached ISO.

The installed entry point imports the generated hardware file, the preserved Calamares settings, and the trusted local Loom module. This is also the future location for deliberate typed Loom configuration actions.

## Privilege separation

The live graphical installer has automatic login and broad wheel authorization because it is privileged installation media. Those settings are not copied into the payload. The installed configuration uses ordinary Calamares-created users, password-required wheel sudo, no installer automatic login, no demo credential, and no SSH. The QEMU development host’s `loom/loom` account remains confined to `hosts/qemu`.

## Recovery

Loom uses normal NixOS generations and bootloader retention. An older generation can be selected at boot or made current with `nixos-rebuild switch --rollback`. This only rolls back declarative system state; it does not restore user data or other mutable state.
