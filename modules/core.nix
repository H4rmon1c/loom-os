{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (lib)
    mkDefault
    mkEnableOption
    mkIf
    mkOption
    types
    ;
  cfg = config.loom;
in
{
  options.loom = {
    enable = mkEnableOption "the Loom declarative desktop foundation";

    profile = mkOption {
      type = types.enum [
        "minimal"
        "desktop"
        "gaming"
      ];
      default = "minimal";
      description = "The Loom profile from which feature defaults are derived.";
    };

    assistant.enable = mkEnableOption "the future Loom assistant";
  };

  config = mkIf cfg.enable {
    loom = {
      desktop.enable = mkDefault (cfg.profile != "minimal");
      applications.firefox.enable = mkDefault (cfg.profile != "minimal");
      applications.flatpak.enable = mkDefault (cfg.profile != "minimal");
      gaming.enable = mkDefault (cfg.profile == "gaming");
      recovery.enable = mkDefault true;
    };

    assertions = [
      {
        assertion = cfg.profile != "gaming" || cfg.desktop.enable;
        message = "The Loom gaming profile requires loom.desktop.enable.";
      }
      {
        assertion = !cfg.gaming.enable || pkgs.stdenv.hostPlatform.isx86_64;
        message = "Loom gaming support is limited to x86_64 systems.";
      }
      {
        assertion = !config.services.openssh.enable;
        message = "Loom 0.0.1 does not enable SSH; remote access is outside this milestone.";
      }
    ];

    networking = {
      hostName = mkDefault "loom";
      networkmanager.enable = mkDefault (cfg.profile != "minimal");
    };

    time.timeZone = mkDefault "Etc/UTC";
    i18n.defaultLocale = mkDefault "en_US.UTF-8";
    console.keyMap = mkDefault "us";
    services.xserver.xkb.layout = mkDefault "us";

    security.sudo.wheelNeedsPassword = mkDefault true;
    services.openssh.enable = false;

    # The installed configuration is a pinned flake and must remain rebuildable.
    nix.settings.experimental-features = [
      "nix-command"
      "flakes"
    ];
  };
}
