{ ... }:
{
  imports = [
    ./hardware-configuration.nix
    ./installer-generated.nix
    ./modules
  ];

  loom = {
    enable = true;
    profile = "desktop";
  };
}
