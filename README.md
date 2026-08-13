# Loom 0.0.2-dev

Loom is a NixOS-based desktop operating system for safe, AI-manageable workstations. **0.0.2 is still under development.** This checkpoint establishes release identity and an installer path that carries a pinned, editable Loom configuration onto the installed disk. The verified 0.0.1 baseline remains available as the annotated [`v0.0.1`](https://github.com/H4rmon1c/loom-os/releases/tag/v0.0.1) tag.

Loom currently provides Plasma 6, Firefox, Flatpak support without automatically adding a remote, minimal/desktop/gaming profiles, a narrow Steam unfree allowlist, a QEMU desktop VM, and a Plasma Calamares installer. It does not yet provide an AI assistant, privileged broker, Carbonado, smart-card support, hardware autodetection, Windows-like Plasma customization, or a Welcome application.

## Prerequisites

Loom supports `x86_64-linux`. Install Nix with flakes and `nix-command`, Git, and QEMU. Prefer KVM when `/dev/kvm` is available.

```console
export NIX_CONFIG="experimental-features = nix-command flakes"
```

## Build and test

```console
nix flake check -L
nix build -L .#packages.x86_64-linux.loom-qemu-vm
nix build -L .#nixosConfigurations.loom-installer.config.system.build.isoImage
nix build -L .#nixosConfigurations.loom-gaming.config.system.build.toplevel
```

The installer ISO appears through `./result/iso/` after the ISO build. Use `nix flake show` to inspect all outputs.

## Manual graphical installation test

The VM harness keeps mutable state outside the source tree, at `${XDG_STATE_HOME:-$HOME/.local/state}/loom`. The disk is a sparse QCOW2 image and defaults to `loom-installer.qcow2` there. Set `LOOM_VM_DISK` to select a different **regular file**. Both runners reject `/dev` paths and never overwrite an existing disk.

> **Warning:** Calamares partitioning erases the selected disposable VM disk. Verify the path printed by the runner before continuing.

1. Build the installer ISO:

   ```console
   nix build -L .#nixosConfigurations.loom-installer.config.system.build.isoImage
   ```

2. Launch it with a named disposable disk:

   ```console
   LOOM_VM_DISK="$HOME/.local/state/loom/manual-0.0.2.qcow2" nix run .#loom-installer-vm
   ```

   The runner creates that disk only if it does not exist and boots the ISO under UEFI when OVMF is available. Its normal GTK window is local to the host running QEMU.

   When working through a remote terminal without usable X11 forwarding, use loopback-only VNC instead:

   ```console
   LOOM_VM_DISPLAY=vnc LOOM_VM_VNC_DISPLAY=1 \
     LOOM_VM_DISK="$HOME/.local/state/loom/manual-0.0.2.qcow2" \
     nix run .#loom-installer-vm
   ```

   On the remote desktop client, create a separate SSH tunnel and connect a VNC viewer only to the local endpoint:

   ```console
   ssh -N -L 5901:127.0.0.1:5901 owo@192.168.0.8
   ```

   Then open `127.0.0.1:5901` in the VNC viewer. The QEMU VNC server listens only on `owo`'s loopback address and is not exposed to the LAN.

3. In Calamares, select language, timezone, keyboard, partitioning/encryption, and a new user/password. Leave the desktop selection at Plasma. Complete installation and shut down the VM.
4. Boot the same disk **without an ISO**:

   ```console
   LOOM_VM_DISK="$HOME/.local/state/loom/manual-0.0.2.qcow2" nix run .#loom-installed-vm
   ```

5. Log in using the account created in Calamares and verify the installed configuration:

   ```console
   cat /etc/loom-release
   grep -E '^(NAME|ID|ID_LIKE|LOOM_VERSION|NIXOS_ANCESTRY)=' /etc/os-release
   ls /etc/nixos/{flake.nix,flake.lock,configuration.nix,hardware-configuration.nix}
   sudo nixos-rebuild build --flake /etc/nixos#loom
   ```

   Expected identity includes `NAME=Loom`, `ID=loom`, `ID_LIKE=nixos`, and `VERSION=0.0.2-dev`. The rebuild is no-activation. Reboot once, boot the installed disk again, and confirm the identity remains. Also confirm that the live `nixos` account, the QEMU-only `loom/loom` credential, installer automatic login, and live installer passwordless access are absent.

## Release identity and installed configuration

`VERSION` is the sole Loom-version source; it currently contains `0.0.2-dev`. The reusable release module derives `/etc/loom-release`, the NixOS distribution identity, `/etc/os-release`, and the system generation label from it. Loom intentionally retains NixOS provenance through `ID_LIKE=nixos` and `NIXOS_ANCESTRY=NixOS`; it does not claim a different upstream NixOS release.

Calamares first generates target-specific `hardware-configuration.nix` and its selected-user settings. Before `nixos-install`, the installer’s narrowly patched NixOS Calamares extension replaces the generic configuration with an ISO-contained payload under `/etc/nixos`. That payload contains `flake.nix`, the pinned `flake.lock`, `configuration.nix`, copied Loom modules, the generated hardware file, and the Calamares-generated user settings as `installer-generated.nix`. It contains no Git checkout or developer-home path and does not require cloning a remote during installation.

## Recovery

NixOS generations support declarative rollback. Build without activation with `sudo nixos-rebuild build --flake /etc/nixos#loom`, use `switch` only after review, and select older boot-menu generations or use `sudo nixos-rebuild switch --rollback` to return to one. A system rollback does not restore user data.

## Known limitations

* The installer has static payload checks and a normal graphical Calamares path; the graphical UI itself requires human interaction and is documented above.
* QEMU with TCG fallback is substantially slower than KVM.
* No Flatpak remote is enrolled automatically.
* No SSH or remote access service is enabled.
* This is not a physical-hardware support promise.
