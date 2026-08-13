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
  cfg = config.loom.desktop;
  welcome = pkgs.callPackage ../pkgs/loom-welcome { };
  branding = pkgs.callPackage ../pkgs/loom-branding { };
in
{
  options.loom = {
    desktop.experience = {
      enable = mkEnableOption "mutable Windows-familiar Plasma defaults for new Loom users";
      layout = mkOption {
        type = types.enum [ "familiar" ];
        default = "familiar";
        description = "The first-user Plasma layout preset.";
      };
      branding.enable = mkEnableOption "Loom desktop branding";
      branding.wallpaper = mkOption {
        type = types.path;
        default = "${branding}/share/loom/wallpaper.svg";
        description = "The read-only Loom wallpaper asset available to desktop users.";
      };
    };
    welcome = {
      enable = mkEnableOption "the Loom Welcome application";
      autostart = mkEnableOption "per-user Loom Welcome autostart";
    };
    applications.flatpak.onboarding.enable = mkEnableOption "explicit user-level Flathub onboarding in Loom Welcome";
  };

  config = mkIf cfg.enable {
    loom = {
      desktop.experience.enable = mkDefault true;
      desktop.experience.branding.enable = mkDefault true;
      welcome.enable = mkDefault true;
      welcome.autostart = mkDefault true;
      applications.flatpak.onboarding.enable = mkDefault true;
    };

    assertions = [
      {
        assertion = !config.loom.welcome.enable || config.loom.desktop.experience.enable;
        message = "Loom Welcome requires the desktop experience.";
      }
      {
        assertion =
          !config.loom.applications.flatpak.onboarding.enable || config.loom.applications.flatpak.enable;
        message = "Flatpak onboarding requires Flatpak support.";
      }
    ];

    environment.systemPackages = lib.optionals config.loom.welcome.enable [
      welcome
      branding
    ];
    environment.pathsToLink = [ "/etc/xdg/autostart" ];

    # KConfig files under /etc/xdg are defaults: user files take precedence.
    environment.etc."xdg/kdeglobals" = mkIf config.loom.desktop.experience.enable {
      text = ''
        [KDE]
        SingleClick=false

        [General]
        ColorScheme=BreezeDark
      '';
    };
    # /etc/skel is copied once when Calamares creates an account. Plasma then owns the files.
    environment.etc."skel/.config/kdeglobals" = mkIf config.loom.desktop.experience.enable {
      text = ''
        [KDE]
        SingleClick=false

        [General]
        ColorScheme=BreezeDark
      '';
    };
    environment.etc."skel/.config/plasma-org.kde.plasma.desktop-appletsrc" =
      mkIf config.loom.desktop.experience.enable
        {
          text = ''
            [Containments][2][Wallpaper][org.kde.image][General]
            Image=file:///etc/xdg/loom-wallpaper.svg

            [Containments][1]
            formfactor=2
            location=4
            plugin=org.kde.panel

            [Containments][1][Applets][2]
            plugin=org.kde.plasma.kickoff

            [Containments][1][Applets][3]
            plugin=org.kde.plasma.icontasks

            [Containments][1][Applets][3][Configuration][General]
            launchers=applications:firefox.desktop,applications:org.kde.dolphin.desktop,applications:org.kde.discover.desktop

            [Containments][1][Applets][4]
            plugin=org.kde.plasma.systemtray

            [Containments][1][Applets][5]
            plugin=org.kde.plasma.digitalclock
          '';
        };
    environment.etc."xdg/loom-wallpaper.svg" = mkIf config.loom.desktop.experience.branding.enable {
      source = config.loom.desktop.experience.branding.wallpaper;
    };
  };
}
