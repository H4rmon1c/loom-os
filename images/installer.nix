{
  lib,
  modulesPath,
  pkgs,
  ...
}:
let
  loomPayload = pkgs.runCommand "loom-installer-payload" { } ''
    mkdir -p "$out/modules" "$out/pkgs" "$out/assets"
    cp -R ${../pkgs}/. "$out/pkgs/"
    cp -R ${../assets}/. "$out/assets/"
    cp ${../installer-payload/configuration.nix} "$out/configuration.nix"
    cp ${../installer-payload/flake.nix} "$out/flake.nix"
    cp ${../flake.lock} "$out/flake.lock"
    cp ${../VERSION} "$out/VERSION"
    cp ${../modules/default.nix} ${../modules/core.nix} ${../modules/desktop.nix} \
      ${../modules/applications.nix} ${../modules/gaming.nix} ${../modules/recovery.nix} \
      ${../modules/release.nix} ${../modules/experience.nix} "$out/modules/"
  '';

  installLoomConfiguration = pkgs.writeShellApplication {
    name = "loom-installer-copy-configuration";
    runtimeInputs = [ pkgs.coreutils ];
    text = ''
      target="$1"
      test -d "$target/etc/nixos"
      test -f "$target/etc/nixos/configuration.nix"
      cp "$target/etc/nixos/configuration.nix" "$target/etc/nixos/installer-generated.nix"
      cp -R ${loomPayload}/. "$target/etc/nixos/"
      chmod 0755 "$target/etc/nixos"
    '';
  };

  calamaresPatch = pkgs.writeText "loom-calamares-payload.patch" ''
    --- a/modules/nixos/main.py
    +++ b/modules/nixos/main.py
    @@ -1011,2 +1011,5 @@ def run():
    +    # Replace the generic configuration with Loom's pinned, editable payload.
    +    subprocess.check_output(["${installLoomConfiguration}/bin/loom-installer-copy-configuration", root_mount_point], stderr=subprocess.STDOUT)
    +
         status = _("Installing NixOS")
         libcalamares.job.setprogress(INSTALL_PROGRESS_START)
  '';

  calamaresExtensions = pkgs.calamares-nixos-extensions.overrideAttrs (old: {
    patches = (old.patches or [ ]) ++ [ calamaresPatch ];
  });
in
{
  imports = [
    "${modulesPath}/installer/cd-dvd/installation-cd-graphical-calamares-plasma6.nix"
    ../modules
  ];

  loom = {
    enable = true;
    profile = "desktop";
    applications.firefox.enable = false;
    applications.flatpak.enable = true;
  };

  networking.hostName = "loom-installer";
  boot.zfs.forceImportRoot = false;

  # Calamares imports this patched extension before it invokes nixos-install.
  environment.systemPackages = lib.mkBefore [ calamaresExtensions ];
  environment.pathsToLink = [ "/lib/calamares" ];

  assertions = [
    {
      assertion = builtins.pathExists ../flake.lock;
      message = "The installer payload requires the repository flake.lock.";
    }
  ];

  system.stateVersion = "26.05";
}
