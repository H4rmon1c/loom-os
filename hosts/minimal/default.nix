{ lib, ... }:
{
  imports = [ ../reference-hardware.nix ];

  loom = {
    enable = true;
    profile = lib.mkDefault "minimal";
  };
}
