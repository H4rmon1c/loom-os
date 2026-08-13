{
  config,
  lib,
  ...
}:
let
  inherit (lib) mkEnableOption mkIf;
  cfg = config.loom.desktop;
in
{
  options.loom.desktop.enable = mkEnableOption "the Loom KDE Plasma desktop";

  config = mkIf cfg.enable {
    services.desktopManager.plasma6.enable = true;

    # Plasma Login Manager is the NixOS 26.05 Plasma display manager and uses Wayland.
    services.displayManager.plasma-login-manager.enable = true;

    security.rtkit.enable = true;
    services.pipewire = {
      enable = true;
      alsa.enable = true;
      alsa.support32Bit = true;
      pulse.enable = true;
    };

    hardware.bluetooth = {
      enable = true;
      powerOnBoot = false;
    };

    services.fwupd.enable = true;
  };
}
