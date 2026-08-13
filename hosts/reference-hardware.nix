{ ... }:
{
  # A label is portable across disk names. Installations replace this with generated hardware config.
  fileSystems."/" = {
    device = "/dev/disk/by-label/loom-root";
    fsType = "ext4";
  };

  boot.loader.systemd-boot.enable = true;
  boot.loader.efi.canTouchEfiVariables = false;

  system.stateVersion = "26.05";
}
