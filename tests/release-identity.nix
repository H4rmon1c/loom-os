{ nixpkgs, self }:
let
  pkgs = import nixpkgs { system = "x86_64-linux"; };
  config = self.nixosConfigurations.loom-desktop.config;
in
assert config.system.nixos.distroName == "Loom";
assert config.system.nixos.distroId == "loom";
assert config.system.nixos.label == "loom-0.0.3-dev";
assert
  config.nix.settings.experimental-features == [
    "nix-command"
    "flakes"
  ];
assert
  config.environment.etc."loom-release".text
  == "NAME=Loom\nVERSION=0.0.3-dev\nNIXOS_ANCESTRY=NixOS\n";
assert config.loom.welcome.enable;
assert config.loom.desktop.experience.enable;
pkgs.runCommand "loom-release-identity" { } ''
  touch "$out"
''
