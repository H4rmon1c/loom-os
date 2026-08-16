{
  lib,
  rustPlatform,
  package ? "loom-assistant-core",
}:
rustPlatform.buildRustPackage {
  pname = "loom-assistant-core";
  version = lib.strings.trim (builtins.readFile ../../VERSION);
  src = ./.;
  cargoLock.lockFile = ./Cargo.lock;
  cargoBuildFlags = [
    "-p"
    package
  ];
  cargoTestFlags = [
    "-p"
    package
  ];
  meta = {
    description = "Read-only provider-independent Loom Assistant core";
    license = lib.licenses.mit;
  };
}
