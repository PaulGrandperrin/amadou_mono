{
  description = "Amadou common lib";

  nixConfig = {
    extra-trusted-public-keys = "devenv.cachix.org-1:w1cLUi8dv3hnoSPGAuibQv+f9TZLr6cv/Hm9XgU50cw=";
    extra-substituters = "https://devenv.cachix.org";
  };

  inputs = {
    nixpkgs = {
      type = "indirect"; # take it from the registry
      id   = "nixpkgs";
    };
    nixos-unstable.url = "github:NixOS/nixpkgs/nixos-unstable";
    devenv = {
      url = "github:cachix/devenv";
      # don't override deps to be able to use the cache
    };
    flake-parts = {
      url = "github:hercules-ci/flake-parts";
      inputs.nixpkgs-lib.follows = "nixos-unstable";
    };
    paulg.url = "github:PaulGrandperrin/nix-systems";
    #fenix = {
    #  url = "github:nix-community/fenix";
    #  inputs.nixpkgs.follows = "nixos-unstable";
    #};
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixos-unstable";
    };
  };

  outputs = inputs @ {nixpkgs, nixos-unstable, flake-parts, devenv, ...}: flake-parts.lib.mkFlake { inherit inputs; } {
    imports = [
      devenv.flakeModule
    ];
    systems = nixos-unstable.lib.systems.flakeExposed;

    perSystem = {pkgs, ...}: {

      devenv.shells.default = {
        packages = with pkgs; [
        ];

        languages = {
          rust = {
            enable = true;
            channel = "nightly";
            mold.enable = true;
            components = [ "rustc" "cargo" "clippy" "rustfmt" "rust-analyzer" "rust-src" "rustc-codegen-cranelift-preview"];
          };
        };

        enterShell = ''
          export RUSTFLAGS="$RUSTFLAGS -Z threads=8 --cfg tokio_unstable" # not in env option to not replace existing flags
        '';
      };
    };
  };
}
