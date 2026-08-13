{ lib, ... }:
let
  version = lib.strings.trim (builtins.readFile ../VERSION);
in
{
  config = {
    system.nixos = {
      distroName = "Loom";
      distroId = "loom";
      variantName = "NixOS-based desktop";
      variant_id = "nixos";
      label = "loom-${version}";
      extraOSReleaseArgs = {
        LOOM_VERSION = version;
        NIXOS_ANCESTRY = "NixOS";
      };
    };

    environment.etc."loom-release".text = ''
      NAME=Loom
      VERSION=${version}
      NIXOS_ANCESTRY=NixOS
    '';
  };
}
