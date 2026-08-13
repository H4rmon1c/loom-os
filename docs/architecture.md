# Loom 0.0.1 architecture

## NixOS modules as the system boundary

Loom is represented as NixOS modules because a NixOS module gives typed options, composable defaults, assertions, and a standard path from evaluation to a bootable system. `modules/core.nix` defines the root `loom` namespace and profile defaults. The desktop, applications, gaming, and recovery modules each declare the options they implement. `modules/default.nix` is the reusable module entry point.

The profile boundary is intentionally small:

* `minimal` keeps the declarative core and recovery defaults without a graphical desktop.
* `desktop` defaults to Plasma, Firefox, Flatpak support, and ordinary desktop services.
* `gaming` adds the desktop defaults plus opt-in Steam-related facilities.

A profile supplies defaults with normal module priority; a host can explicitly override a feature where NixOS module semantics permit it. The design does not use broad `mkForce` settings.

## Host-specific configuration

Reusable modules never embed a machine bootloader device, a hardware driver choice, or a demo password. Those choices stay in `hosts/` and `images/`:

* `hosts/qemu` sets the QEMU disk bootloader and the disposable development-only `loom` credential.
* `hosts/reference-hardware.nix` provides a non-device-specific `loom-root` filesystem-label example for the generic hosts; an installation replaces it with generated hardware configuration.
* `hosts/desktop` is an EFI-oriented generic reference configuration.
* `hosts/gaming` selects the gaming profile.
* `images/installer.nix` composes the reusable module with the supported upstream Plasma 6 Calamares installation image.

This separation keeps the module suitable for future installation targets while making local QEMU verification reproducible.

## Flake outputs

The flake exposes NixOS configurations for each profile, the reusable module, a QEMU runner package and app, the ISO configuration, a formatter, and checks. The lock file resolves the official NixOS 26.05 `nixpkgs` source to one exact revision. The source tree contains no binary image output.

## Future assistant boundary

A future Loom assistant must translate an approved typed action into a constrained set of trusted `loom.*` options. It must not emit arbitrary root shell commands: a command can perform unreviewed immediate side effects outside the system’s declared state. It must not emit unrestricted Nix either. Arbitrary Nix can evaluate code, fetch dependencies, and construct privileged system activation behavior, so it must be treated as privileged code.

The intended future workflow has separate stages:

1. A model proposes a typed action, which is untrusted input.
2. A schema validator checks the action against the public Loom option model.
3. Evaluation produces a candidate system description.
4. A build constructs artifacts without activation.
5. An authorization mechanism and user approval decide whether activation may occur.
6. Activation changes the next or current system generation.
7. Validation checks the result after activation.

Keeping these stages separate makes a successful evaluation neither an authorization decision nor evidence that a system booted correctly.
