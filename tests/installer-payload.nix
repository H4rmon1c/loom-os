{ pkgs }:
pkgs.runCommand "loom-installer-payload-check" { } ''
  test -f ${../installer-payload}/configuration.nix
  test -f ${../installer-payload}/flake.nix
  test -f ${../flake.lock}
  grep -F './hardware-configuration.nix' ${../installer-payload}/configuration.nix
  grep -F './modules' ${../installer-payload}/configuration.nix
  grep -F 'profile = "desktop"' ${../installer-payload}/configuration.nix
  grep -F 'nixos-26.05' ${../installer-payload}/flake.nix
  touch "$out"
''
