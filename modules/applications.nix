{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (lib) mkEnableOption mkIf;
  firefoxCfg = config.loom.applications.firefox;
  flatpakCfg = config.loom.applications.flatpak;
in
{
  options.loom.applications = {
    firefox.enable = mkEnableOption "Firefox";
    flatpak.enable = mkEnableOption "Flatpak support without a preconfigured remote";
  };

  config = {
    programs.firefox.enable = mkIf firefoxCfg.enable true;

    environment.systemPackages = mkIf config.loom.desktop.enable (
      with pkgs;
      [
        kdePackages.dolphin
        kdePackages.systemsettings
        kdePackages.discover
        kdePackages.konsole
        kdePackages.kate
        kdePackages.ark
        zip
        unzip
      ]
    );

    services.flatpak.enable = mkIf flatpakCfg.enable true;
  };
}
