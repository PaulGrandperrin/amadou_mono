{
  description = "Amadou server";

  nixConfig = {
    extra-trusted-public-keys = "devenv.cachix.org-1:w1cLUi8dv3hnoSPGAuibQv+f9TZLr6cv/Hm9XgU50cw=";
    extra-substituters = "https://devenv.cachix.org";
  };

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    devenv = {
      url = "github:cachix/devenv";
      # don't override deps to be able to use the cache
    };
    flake-parts = {
      url = "github:hercules-ci/flake-parts";
      inputs.nixpkgs-lib.follows = "nixpkgs";
    };
    paulg.url = "github:PaulGrandperrin/nix-systems";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = inputs @ {nixpkgs, flake-parts, devenv, ...}: flake-parts.lib.mkFlake { inherit inputs; } {
    imports = [
      devenv.flakeModule
    ];
    systems = nixpkgs.lib.systems.flakeExposed;

    perSystem = {pkgs, system, ...}: {

      devenv.shells.default = {
        packages = with pkgs; [
          #fdbPackages.foundationdb73
          inputs.paulg.legacyPackages.${system}.foundationdb-bin
        ];

        languages = {
          rust = {
            enable = true;
            channel = "nightly";
            mold.enable = true;
            components = [ "rustc" "cargo" "clippy" "rustfmt" "rust-analyzer" "rust-src" "rustc-codegen-cranelift-preview"];
          };
        };

        #enterShell = ''
        #'';

        env = {
          LIBCLANG_PATH="${pkgs.libclang.lib}/lib/"; # for foundationdb-sys crate
          #LD_LIBRARY_PATH="${inputs.paulg.legacyPackages.${system}.foundationdb-bin.lib}/lib/";
        };
      };
    };
  };
}
