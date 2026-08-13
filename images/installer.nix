{ modulesPath, ... }:
{
  imports = [
    "${modulesPath}/installer/cd-dvd/installation-cd-graphical-calamares-plasma6.nix"
    ../modules
  ];

  loom = {
    enable = true;
    profile = "desktop";
    # The upstream graphical installer already includes Firefox for its manual.
    applications.firefox.enable = false;
    applications.flatpak.enable = true;
  };

  networking.hostName = "loom-installer";

  # The installer has no need to import a root ZFS pool automatically.
  boot.zfs.forceImportRoot = false;

  system.stateVersion = "26.05";
}
