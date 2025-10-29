{
  description = "Amadou server";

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
    crane = { # eventually, use dream2nix when it's more stable
      url = "github:ipetkov/crane";
      inputs.nixpkgs.follows = "nixos-unstable";
    };
  };

  outputs = inputs @ {nixpkgs, nixos-unstable, flake-parts, devenv, fenix, ...}: flake-parts.lib.mkFlake { inherit inputs; } {
    imports = [
      devenv.flakeModule
    ];
    systems = nixos-unstable.lib.systems.flakeExposed;

    flake = {
      nixosModules = {
        amadouServer = { config, lib, pkgs, ... }: with lib; let
          cfg = config.services.amadouServer;
        in {
          options = {
            services.amadouServer = {
              enable = mkEnableOption "amadou server";
              port = mkOption {
                type = types.int;
                default = 8080;
                description = "port to listen on";
              };
            };
          };
          config = mkIf cfg.enable {
            users.users.amadou-server = {
              isSystemUser = true;
              group = "amadou-server";
              createHome = true;
              home = "/var/lib/amadou-server";
              #shell = pkgs.bashInteractive;
            };
            users.groups.amadou-server = {};


            systemd.services."amadou-server" = {
              description = "Amadou Server";
              wantedBy = ["multi-user.target"];
              wants = [ "network.target"];
              after = [ "network.target"];

              serviceConfig = {
                ExecStart = "${inputs.self.packages.${pkgs.stdenv.hostPlatform.system}.amadou_server}/bin/server --port ${toString cfg.port}";
                Restart = "always";
                RestartSec = "5";
                User = "amadou-server";
                Group = "amadou-server";
                WorkingDirectory = config.users.users.amadou-server.home;
              };
            };
          };
        };
      };
    };

    perSystem = {pkgs, system, ...}: let
      #fdb = fdbPackages.foundationdb73;
      fdb = inputs.paulg.legacyPackages.${system}.foundationdb-bin.override { version = "7.3.59"; };
    in {
      packages = {
        amadou_server = pkgs.callPackage (
          {pkgs, ...}: let
            pkgs = import nixos-unstable {
              inherit system;
              overlays = [ fenix.overlays.default ];
            };
            craneLib = (inputs.crane.mkLib pkgs).overrideToolchain (p: p.fenix.minimal.toolchain); # override necessary because we need nightly
          in craneLib.buildPackage {
            src = craneLib.cleanCargoSource (craneLib.path ./.);
            buildInputs = with pkgs; [
              fdb
              clang # for foundationdb-sys crate
            ];
            LIBCLANG_PATH="${pkgs.libclang.lib}/lib/"; # for foundationdb-sys crate
          }
        ) {};
      };

      devenv.shells.default = {
        packages = with pkgs; [
          fdb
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

        env = {
          LIBCLANG_PATH = "${pkgs.libclang.lib}/lib/"; # for foundationdb-sys crate
          LD_LIBRARY_PATH="${fdb.lib}/lib/"; # needed when debugging in vscode
          CARGO_NET_GIT_FETCH_WITH_CLI = "true";
        };
      };
    };
  };
}
