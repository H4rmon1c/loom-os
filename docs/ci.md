# Loom continuous integration

Loom 0.0.5-A introduces a GitHub Actions workflow that turns the project's local
validation discipline into automated, reproducible checks. CI **validates**
commits; it never publishes releases. This document explains which events run
CI, what each job checks, how to reproduce every check locally, and the trust
boundaries the workflow deliberately observes.

## Which events run CI

The `.github/workflows/ci.yml` workflow runs on:

* **Pull requests** — every check runs against the proposed branch before it is
  merged.
* **Pushes to `main`** — every check runs against the merged `main` branch.
* **`workflow_dispatch`** — the workflow can be triggered manually from the
  Actions tab.

All jobs run on GitHub-hosted Ubuntu Linux runners. The workflow uses a
`concurrency` group keyed by workflow and ref, so a newer run for the same
branch or pull request cancels an older in-progress run rather than queueing
redundant work. Each job sets an explicit `timeout-minutes` so a hung job cannot
consume a runner indefinitely.

## Every check performed

### `workflow-lint` — Workflow lint

* **actionlint** — validates the GitHub Actions workflow syntax.
* **shellcheck** — lints the VM runner shell scripts
  (`scripts/loom-installer-vm`, `scripts/loom-installed-vm`).
* **nixfmt** — checks that every tracked `*.nix` file matches the pinned Nix
  formatter. The job runs `nixfmt --check` (via a null-delimited `git ls-files`
  feed) and fails on any formatting difference; it never rewrites files in CI.
* **rustfmt** — checks that the Rust workspace matches `cargo fmt` and fails on
  any formatting difference; it never rewrites files in CI.

### `rust` — Rust validation

* `cargo test --workspace --locked`
* `cargo clippy --workspace --all-targets --locked -- -D warnings`

`--locked` enforces the committed `Cargo.lock`; the build fails rather than
silently resolving new or changed dependency versions.

### `nix` — Nix validation

* `nix flake check -L`

with `experimental-features = nix-command flakes`. The flake checks validate:

* profile evaluation (minimal, desktop, gaming, installer)
* release identity
* installer payload
* NixOS smoke test
* assistant offscreen self-test and desktop entry
* ordinary-user assistant execution and the absence of assistant services and
  autostart entries

No check is weakened to make CI faster.

## How to reproduce each job locally

Every CI job runs through the pinned Nix development shell, so the same tools
and versions are used locally and in CI. From the repository root:

```bash
# workflow-lint
nix develop -c actionlint
nix develop -c shellcheck scripts/loom-installer-vm scripts/loom-installed-vm
nix develop -c nixfmt --check $(git ls-files '*.nix')
nix develop -c cargo fmt --manifest-path pkgs/loom-assistant-core/Cargo.toml --all -- --check

# rust
nix develop -c cargo test --manifest-path pkgs/loom-assistant-core/Cargo.toml --workspace --locked
nix develop -c cargo clippy --manifest-path pkgs/loom-assistant-core/Cargo.toml --workspace --all-targets --locked -- -D warnings

# nix
nix flake check -L
```

## Why dependencies come from the pinned Nix development shell

The flake pins `nixpkgs` (NixOS 26.05). The development shell
(`devShells.x86_64-linux.default`) provides Rust (`rustc`, `cargo`, `rustfmt`,
`clippy`) and the lint/format tools (`nixfmt`, `actionlint`, `shellcheck`) from
that pinned input. Because CI runs every check through `nix develop -c`, both
developers and CI resolve identical tool versions from the same pinned source.
There is no `rustup` in CI and no separately installed Rust toolchain, so tool
versions cannot drift between a developer machine and GitHub.

## Why actions are pinned to immutable SHAs

Every `uses:` entry references a full 40-character commit SHA from the
maintained upstream action repository, with the corresponding stable tag noted
in a comment. A SHA pin means the checkout cannot be silently repointed by a
later tag or branch update; the exact action code that CI runs is fixed. The
only actions used are the official GitHub `actions/checkout` and the
`DeterminateSystems/nix-installer-action` Nix installer.

## Why checkout credentials are disabled

`actions/checkout` runs with `persist-credentials: false`, so the automatic
GitHub token is not left in the checkout's git config. CI does not push,
merge, or tag anything, and no commit is made from CI.

## Why no secrets are available

The workflow requires no repository secrets. Its `permissions` block grants
`contents: read` only — the least privilege needed to check out the code and run
the validation jobs. There are no write, `packages`, or `id-token` permissions,
and nothing in the workflow references `secrets.*`.

## Why `pull_request_target` is prohibited

`pull_request_target` runs the workflow's code from the default branch but
evaluates the pull request's metadata and exposes repository secrets to the
pull-request context. Untrusted pull-request code would run with the workflow's
privileges. Loom instead runs on plain `pull_request`, where the checked-out
code is the pull request's own (still untrusted) content, running with
read-only permissions and no secrets.

## Why untrusted PRs must not run on self-hosted machines

GitHub-hosted runners are disposable and isolated. Self-hosted runners run
inside the maintainer's own machines, servers, or GPU cluster; a malicious pull
request checked out and executed there could reach the surrounding environment.
Loom therefore uses GitHub-hosted Linux runners only and never configures a
self-hosted runner.

## What remains part of the trusted local release gate

CI does **not** build or retain the ~3.3 GB installer ISO or large VM disks as
uploaded artifacts on every pull request. Producing those release artifacts is
the trusted local release gate, run by a maintainer:

```bash
nix build -L .#nixosConfigurations.loom-installer.config.system.build.isoImage
nix build -L .#packages.x86_64-linux.loom-installer-vm .#packages.x86_64-linux.loom-installed-vm
nix build -L .#packages.x86_64-linux.loom-qemu-vm
```

These produce and retain the installer ISO and VM images; they are deliberate,
local, trusted operations and are not automated uploads.

## Release publishing

CI validates commits only. Publishing releases (creating tags, building and
uploading release assets) is a separate, trusted, human-driven step and is not
part of this workflow.

## Expected branch-protection check names

If the repository enables branch protection on `main`, the required checks would
be the three job names, which GitHub reports by their `name:` values:

* `Workflow lint`
* `Rust validation`
* `Nix validation`

This document does not claim branch protection is configured; repository
settings are outside this patch. The names above are what to require if you
enable it.
