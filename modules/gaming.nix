{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (lib) getName mkEnableOption mkIf;
  cfg = config.loom.gaming;
  steamPackageNames = [
    "steam"
    "steam-original"
    "steam-unwrapped"
    "steam-run"
    "steamcmd"
  ];
in
{
  options.loom.gaming.enable = mkEnableOption "Loom's opt-in Steam gaming support";

  config = mkIf cfg.enable {
    # Steam requires unfree redistributable components. Keep permission limited to it.
    nixpkgs.config.allowUnfreePredicate = pkg: builtins.elem (getName pkg) steamPackageNames;

    programs = {
      steam = {
        enable = true;
        gamescopeSession.enable = true;
      };
      gamemode.enable = true;
      gamescope.enable = true;
    };

    hardware = {
      graphics = {
        enable = true;
        enable32Bit = true;
      };
      steam-hardware.enable = true;
    };

    assertions = [
      {
        assertion = pkgs.stdenv.hostPlatform.isx86_64;
        message = "Steam and 32-bit graphics support require x86_64 in Loom 0.0.1.";
      }
    ];
  };
}
