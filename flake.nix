{
  description = "Loom 0.0.1: a declarative NixOS desktop reference system";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

  outputs =
    inputs@{ self, nixpkgs, ... }:
    let
      system = "x86_64-linux";
      lib = nixpkgs.lib;
      pkgs = import nixpkgs { inherit system; };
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

      packages.${system}.loom-qemu-vm = self.nixosConfigurations.loom-qemu.config.system.build.vm;

      apps.${system}.loom-qemu-vm = {
        type = "app";
        program = "${self.packages.${system}.loom-qemu-vm}/bin/run-loom-qemu-vm";
        meta.description = "Launch the Loom QEMU desktop VM";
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
        smoke = import ./tests/smoke.nix { inherit nixpkgs; };
      };

      formatter.${system} = pkgs.nixfmt;

      devShells.${system}.default = pkgs.mkShell {
        packages = [ pkgs.nixfmt ];
      };
    };
}
