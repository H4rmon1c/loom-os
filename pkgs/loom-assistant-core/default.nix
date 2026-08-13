{ lib, rustPlatform }:
rustPlatform.buildRustPackage {
  pname = "loom-assistant-core";
  version = lib.strings.trim (builtins.readFile ../../VERSION);
  src = ./.;
  cargoLock.lockFile = ./Cargo.lock;
  meta = { description = "Read-only provider-independent Loom Assistant core"; license = lib.licenses.mit; };
}
