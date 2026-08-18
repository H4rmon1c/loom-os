# Loom 0.0.5-dev

Loom is a NixOS-based desktop for safe, AI-manageable workstations. 0.0.4
shipped the read-only Loom Assistant through the 0.0.4-C (protocol-envelope
hardening), 0.0.4-D (deterministic replay), 0.0.4-E (native QML replay
interface), and 0.0.4-F (live read-only diagnostics) checkpoints, and closed
with a release-candidate audit (0.0.4-G). See `docs/releases/0.0.4.md` for the
release notes and `docs/releases/0.0.4-audit.md` for the audit. Loom 0.0.4 has
no live inference, network provider, or system mutation capability. The 0.0.5
development cycle adds a reproducible CI foundation and an authoritative pinned
Nix development shell; see `docs/ci.md`.

## Build and validation

```console
export NIX_CONFIG="experimental-features = nix-command flakes"
nix flake check -L
nix build -L .#packages.x86_64-linux.loom-welcome
nix build -L .#packages.x86_64-linux.loom-branding
nix build -L .#packages.x86_64-linux.loom-provider-replay
nix build -L .#packages.x86_64-linux.loom-assistant
nix build -L .#packages.x86_64-linux.loom-qemu-vm
nix build -L .#nixosConfigurations.loom-installer.config.system.build.isoImage
```

## Assistant (0.0.4-F)

`loom-assistant` is a native Qt 6/QML shell with two modes. **System** (the
default) collects real local read-only diagnostics through the
`loom-assistant-core` binary. **Replay Lab** runs fixed demonstration scenarios
through the deterministic `loom-provider-replay` validator. It is a safe,
honest graphical shell only:

* **no live language model** — no model is connected;
* **no network provider** — fully offline;
* **no arbitrary prompt execution** — System actions are a fixed
  compile-time whitelist of five read-only capabilities, and Replay scenarios
  come from a fixed whitelist of packaged fixtures;
* **no mutation authority** — diagnostics and replay are read-only;
* **no privileged broker, automatic system repair, or formal verification claim.**

The five System capabilities are `loom-identity`, `system-summary`,
`current-generation`, `storage-summary`, and `graphics-summary`. Every
observation reads only fixed, allowlisted sources; no shell, `system()`, or
`popen` is used. Results use a bounded, versioned JSON schema, and the window
shows `Local diagnostics`, `Read-only`, and `No model connected`. A disabled
prompt field reads `Live inference is not connected in Loom 0.0.4.`

All backend-controlled text is rendered as inert plain text
(`textFormat: Text.PlainText`).

Build and run it:

```console
nix build -L .#packages.x86_64-linux.loom-assistant
nix run .#loom-assistant
```

Headless self-test (loads the QML module, verifies both System and Replay modes
render at several sizes and scale factors, runs a fixed scenario, verifies a
non-empty validated event model and a terminal state, then exits):

```console
QT_QPA_PLATFORM=offscreen nix run .#loom-assistant -- --self-test
```

The QEMU development VM enables `loom.assistant.enable`, so the assistant is
available from the Plasma application launcher inside `loom-qemu`:

```console
nix run .#loom-qemu-vm
```

## Desktop VM

The disposable QEMU development VM has the development-only `loom` / `loom` credential:

```console
nix run .#loom-qemu-vm
```

## Installer and installed-disk VMs

Mutable VM state is stored outside the repository, under `${XDG_STATE_HOME:-$HOME/.local/state}/loom`. The selected QCOW2 disk is the only disk Calamares may erase.

```console
LOOM_VM_DISPLAY=vnc LOOM_VM_VNC_DISPLAY=1 \
  LOOM_VM_DISK="$HOME/.local/state/loom/loom-0.0.3.qcow2" \
  nix run .#loom-installer-vm
```

The VNC server listens only on `127.0.0.1:5901`. From a remote desktop client, forward it before opening a VNC viewer at `127.0.0.1:5901`:

```console
ssh -N -L 5901:127.0.0.1:5901 owo@192.168.0.8
```

After installation, shut down the installer VM and boot only the disk:

```console
LOOM_VM_DISPLAY=vnc LOOM_VM_VNC_DISPLAY=1 \
  LOOM_VM_DISK="$HOME/.local/state/loom/loom-0.0.3.qcow2" \
  nix run .#loom-installed-vm
```

## Welcome and applications

Loom Welcome starts for a new desktop user until they select **Finish**. It can always be reopened from the application launcher. Its state is per user at:

```text
$XDG_CONFIG_HOME/loom-welcome/state.ini
```

Welcome contains no telemetry, account, advertising, remote content, root access, or arbitrary command field. Flathub is absent by default. The user must review and confirm its addition for their own account; this installs no application and leaves the Loom system configuration unchanged. After confirmation, Discover can manage user-level Flatpak applications.

Plasma defaults are copied once for new users. Users may freely change panels, pinned applications, wallpaper, themes, shortcuts, widgets, mouse behavior, and notifications; Loom does not reapply these defaults after login or reboot.

## Installed-system checks

```console
cat /etc/loom-release
grep -E '^(NAME|ID|ID_LIKE|LOOM_VERSION|NIXOS_ANCESTRY)=' /etc/os-release
ls /etc/nixos/{flake.nix,flake.lock,configuration.nix,hardware-configuration.nix}
sudo nixos-rebuild build --flake /etc/nixos#loom
```

## Known limitations

- The 0.0.3 first-login panel and installer UX still require manual release-gate verification.
- Flatpak application trust remains a user decision even when sandboxing is available.
- QEMU without KVM is functional but slow.
- Loom has no SSH service, automatic updates, live assistant, privileged broker, or hardware support promise. The assistant is a read-only diagnostics and replay shell with no live inference.
