# Changelog

## 0.0.5-dev

* Continuous integration and release discipline (0.0.5-A): a reproducible,
  read-only GitHub Actions workflow and an authoritative pinned Nix development
  shell. No assistant capability or runtime behavior changes.

## 0.0.4

* Added a tested read-only assistant core: protocol-envelope hardening (0.0.4-C).
* Added deterministic replay of strict, versioned fixtures (0.0.4-D).
* Added the native Qt 6/QML graphical replay shell (0.0.4-E).
* Added live read-only diagnostics (0.0.4-F): a `System` mode (default) that
  collects real local read-only diagnostics through `loom-assistant-core`, and a
  `Replay Lab` mode that preserves deterministic replay. No live model, network
  provider, arbitrary prompt, system mutation, or privileged broker.

## 0.0.3-dev

* Added original Loom SVG branding assets and a dark desktop-default palette.
* Added Loom Welcome, a local Qt/QML first-run guide with per-user completion state.
* Added explicit, user-level Flathub onboarding; Flathub remains disabled by default.

## 0.0.2

* Added a single Loom version source and machine-readable Loom release identity.
* Added an ISO-contained, pinned Loom configuration payload for the Calamares installation path.
* Added disposable installer and installed-disk QEMU runners.

## 0.0.1

* Released the verified declarative NixOS reference system with Plasma 6, profiles, QEMU VM, installer ISO, and smoke test.
