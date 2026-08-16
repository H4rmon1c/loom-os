{ modulesPath, ... }:
{
  imports = [ "${modulesPath}/profiles/qemu-guest.nix" ];

  loom = {
    enable = true;
    profile = "desktop";
    applications.flatpak.enable = true;
    assistant.enable = true;
  };

  networking.hostName = "loom-qemu";

  # The generated VM runner creates its disposable ext4 image with this label.
  fileSystems."/" = {
    device = "/dev/disk/by-label/nixos";
    fsType = "ext4";
  };

  boot.loader = {
    grub = {
      enable = true;
      device = "/dev/vda";
      useOSProber = false;
    };
    timeout = 5;
  };

  users.mutableUsers = false;
  users.users.loom = {
    isNormalUser = true;
    description = "Loom QEMU demonstration user";
    extraGroups = [
      "wheel"
      "networkmanager"
    ];
    initialPassword = "loom";
  };

  # The known credential exists only in this disposable development VM.
  virtualisation.vmVariant = {
    virtualisation = {
      memorySize = 4096;
      cores = 2;
      graphics = true;
    };
  };

  system.stateVersion = "26.05";
}
