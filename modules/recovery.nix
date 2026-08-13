{
  config,
  lib,
  ...
}:
let
  inherit (lib) mkDefault mkEnableOption mkIf;
  cfg = config.loom.recovery;
in
{
  options.loom.recovery.enable = mkEnableOption "standard NixOS generation retention and rollback";

  config = mkIf cfg.enable {
    boot.loader.grub.configurationLimit = mkDefault 10;
    boot.loader.systemd-boot.configurationLimit = mkDefault 10;
  };
}
