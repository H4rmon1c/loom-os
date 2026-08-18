{
  description = "Loom: a declarative NixOS desktop system";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

  outputs =
    inputs@{ self, nixpkgs, ... }:
    let
      system = "x86_64-linux";
      lib = nixpkgs.lib;
      pkgs = import nixpkgs { inherit system; };
      loomWelcome = pkgs.callPackage ./pkgs/loom-welcome { };
      loomBranding = pkgs.callPackage ./pkgs/loom-branding { };
      loomAssistantCore = pkgs.callPackage ./pkgs/loom-assistant-core { };
      loomProviderFake = pkgs.callPackage ./pkgs/loom-assistant-core { package = "loom-provider-fake"; };
      loomProviderReplay = pkgs.callPackage ./pkgs/loom-assistant-core {
        package = "loom-provider-replay";
      };
      loomAssistant = pkgs.callPackage ./pkgs/loom-assistant-ui {
        inherit loomProviderReplay loomAssistantCore;
      };
      mkLoomSystem =
        module:
        lib.nixosSystem {
          inherit system;
          specialArgs = { inherit inputs; };
          modules = [
            self.nixosModules.loom
            module
          ];
        };
      installerIso = self.nixosConfigurations.loom-installer.config.system.build.isoImage;
      ovmfCode = "${pkgs.OVMF.fd}/FV/OVMF_CODE.fd";
      ovmfVars = "${pkgs.OVMF.fd}/FV/OVMF_VARS.fd";
      mkVmRunner =
        name: source: replacements:
        pkgs.runCommand name { nativeBuildInputs = [ pkgs.gnused ]; } ''
          mkdir -p "$out/bin"
          cp ${source} "$out/bin/${name}"
          chmod +x "$out/bin/${name}"
          ${lib.concatStringsSep "\n" (
            lib.mapAttrsToList (
              from: to: "substituteInPlace $out/bin/${name} --replace-fail '${from}' '${to}'"
            ) replacements
          )}
        '';
      installerVm = mkVmRunner "loom-installer-vm" ./scripts/loom-installer-vm {
        "@LOOM_ISO@" =
          "${installerIso}/iso/${self.nixosConfigurations.loom-installer.config.image.fileName}";
        "@OVMF_CODE@" = ovmfCode;
        "@OVMF_VARS@" = ovmfVars;
      };
      installedVm = mkVmRunner "loom-installed-vm" ./scripts/loom-installed-vm {
        "@OVMF_CODE@" = ovmfCode;
      };
    in
    {
      nixosModules = {
        loom = import ./modules;
        default = self.nixosModules.loom;
      };

      nixosConfigurations = {
        loom-minimal = mkLoomSystem ./hosts/minimal;
        loom-desktop = mkLoomSystem ./hosts/desktop;
        loom-gaming = mkLoomSystem ./hosts/gaming;
        loom-qemu = mkLoomSystem ./hosts/qemu;
        loom-installer = mkLoomSystem ./images/installer.nix;
      };

      packages.${system} = {
        loom-welcome = loomWelcome;
        loom-branding = loomBranding;
        loom-assistant-core = loomAssistantCore;
        loom-provider-fake = loomProviderFake;
        loom-provider-replay = loomProviderReplay;
        loom-assistant = loomAssistant;
        loom-qemu-vm = self.nixosConfigurations.loom-qemu.config.system.build.vm;
        loom-installer-vm = installerVm;
        loom-installed-vm = installedVm;
      };

      apps.${system} = {
        loom-qemu-vm = {
          type = "app";
          program = "${self.packages.${system}.loom-qemu-vm}/bin/run-loom-qemu-vm";
          meta.description = "Launch the Loom QEMU desktop VM";
        };
        loom-installer-vm = {
          type = "app";
          program = "${installerVm}/bin/loom-installer-vm";
          meta.description = "Launch the Loom Plasma installer with a disposable disk";
        };
        loom-installed-vm = {
          type = "app";
          program = "${installedVm}/bin/loom-installed-vm";
          meta.description = "Boot a previously installed Loom VM disk without the ISO";
        };
        loom-assistant = {
          type = "app";
          program = "${loomAssistant}/bin/loom-assistant";
          meta.description = "Launch the Loom Assistant graphical shell";
        };
      };

      checks.${system} = {
        minimal-evaluation =
          assert self.nixosConfigurations.loom-minimal.config.loom.profile == "minimal";
          pkgs.runCommand "loom-minimal-evaluation" { } "touch $out";
        desktop-evaluation =
          assert self.nixosConfigurations.loom-desktop.config.loom.desktop.enable;
          pkgs.runCommand "loom-desktop-evaluation" { } "touch $out";
        gaming-evaluation =
          assert self.nixosConfigurations.loom-gaming.config.loom.gaming.enable;
          pkgs.runCommand "loom-gaming-evaluation" { } "touch $out";
        installer-evaluation =
          assert self.nixosConfigurations.loom-installer.config.system.build.isoImage != null;
          pkgs.runCommand "loom-installer-evaluation" { } "touch $out";
        release-identity = import ./tests/release-identity.nix { inherit nixpkgs self; };
        installer-payload = import ./tests/installer-payload.nix { inherit pkgs; };
        smoke = import ./tests/smoke.nix { inherit nixpkgs; };
        loom-assistant = pkgs.runCommand "loom-assistant-check" { } ''
          QT_QPA_PLATFORM=offscreen ${loomAssistant}/bin/loom-assistant --self-test
          test -f ${loomAssistant}/share/applications/org.loom.Assistant.desktop
          touch $out
        '';
      };

      formatter.${system} = pkgs.nixfmt;

      # Authoritative development shell: CI and local developers get their
      # tooling from the pinned nixpkgs input so that checks are reproducible.
      devShells.${system}.default = pkgs.mkShell {
        packages = [
          pkgs.rustc
          pkgs.cargo
          pkgs.rustfmt
          pkgs.clippy
          pkgs.nixfmt
          pkgs.actionlint
          pkgs.shellcheck
        ];
      };
    };
}
