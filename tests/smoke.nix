{ nixpkgs }:
import "${nixpkgs}/nixos/tests/make-test-python.nix" (
  { ... }:
  {
    name = "loom-smoke";

    nodes.machine =
      { lib, ... }:
      {
        imports = [ ../modules ];

        # The upstream test network reserves the `machine` hostname.
        networking.hostName = lib.mkOverride 900 "machine";

        loom = {
          enable = true;
          profile = "desktop";
          applications.flatpak.enable = true;
          assistant.enable = true;
        };

        users.mutableUsers = false;
        users.users.loom = {
          isNormalUser = true;
          description = "Loom smoke-test user";
          extraGroups = [
            "wheel"
            "networkmanager"
          ];
          initialPassword = "loom";
        };

        virtualisation = {
          memorySize = 4096;
          diskSize = 8192;
        };

        system.stateVersion = "26.05";
      };

    testScript = ''
      machine.start()
      machine.wait_for_unit("graphical.target")
      machine.wait_for_unit("display-manager.service")
      machine.wait_for_unit("NetworkManager.service")
      machine.succeed("systemctl --global is-enabled pipewire.socket")
      machine.succeed("getent passwd loom")
      machine.succeed("grep -Fx 'NAME=Loom' /etc/loom-release")
      machine.succeed("grep -Fx 'VERSION=0.0.4-dev' /etc/loom-release")
      machine.succeed("test -x \"$(command -v loom-welcome)\"")
      machine.succeed("test -f /run/current-system/sw/share/applications/loom-welcome.desktop")
      machine.succeed("test -f /run/current-system/sw/etc/xdg/autostart/loom-welcome-autostart.desktop")
      machine.succeed("test -x \"$(command -v loom-assistant)\"")
      machine.succeed("test -x \"$(command -v loom-provider-replay)\"")
      machine.succeed("test -x \"$(command -v loom-assistant-core)\"")
      machine.succeed("test -f /run/current-system/sw/share/applications/org.loom.Assistant.desktop")
      machine.succeed("! test -f /run/current-system/sw/etc/xdg/autostart/org.loom.Assistant.desktop")
      machine.fail("flatpak remotes --user --columns=name | grep -Fx flathub")
      machine.succeed("grep -Fx 'ID=loom' /etc/os-release")
      machine.succeed("grep -Fx 'ID_LIKE=nixos' /etc/os-release")
      machine.succeed("test -x \"$(command -v firefox)\"")
      machine.succeed("test -f /run/current-system/sw/share/applications/firefox.desktop")
      machine.succeed("test -x \"$(command -v flatpak)\"")
      machine.fail("systemctl is-active --quiet sshd.service")
      machine.succeed("! systemctl cat getty@tty1.service | grep -F -- '--autologin root'")
    '';
  }
) { system = "x86_64-linux"; }
