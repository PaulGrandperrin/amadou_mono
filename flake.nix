{
  description = "Amadou";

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
    android-nixpkgs = {
      url = "github:tadfisher/android-nixpkgs/stable";
      inputs.nixpkgs.follows = "nixos-unstable";
    };
    devenv = {
      url = "github:cachix/devenv";
      # don't override deps to be able to use the cache
    };
    flake-parts = {
      url = "github:hercules-ci/flake-parts";
      inputs.nixpkgs-lib.follows = "nixos-unstable";
    };
    #fenix = {
    #  url = "github:nix-community/fenix";
    #  inputs.nixpkgs.follows = "nixos-unstable";
    #};
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixos-unstable";
    };
    crane.url = "github:ipetkov/crane"; # eventually, use dream2nix when it's more stable
    paulg.url = "github:PaulGrandperrin/nix-systems";
  };

  outputs = inputs @ {nixpkgs, nixos-unstable, flake-parts, ...}: flake-parts.lib.mkFlake { inherit inputs; } {
    imports = [
      inputs.devenv.flakeModule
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
                type = types.port;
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
            };
            users.groups.amadou-server = {};

            systemd.services."amadou-server" = {
              description = "Amadou Server";
              wantedBy = [ "multi-user.target" ];
              wants = [ "network.target" ];
              after = [ "network.target" ];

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

    perSystem = {system, pkgs, pkgs-sys, ...}: let
      #fdb = fdbPackages.foundationdb73;
      fdb = inputs.paulg.legacyPackages.${system}.foundationdb-bin.override { version = "7.3.59"; };
    in {
      packages = {
        amadou_server = let
          pkgsWithRust = import nixos-unstable {
            inherit system;
            overlays = [ (import inputs.rust-overlay) ];
          };
          craneLib = (inputs.crane.mkLib pkgsWithRust).overrideToolchain (
            p: p.rust-bin.selectLatestNightlyWith (toolchain: toolchain.minimal)
          );
          crate = craneLib.crateNameFromCargoToml { cargoToml = ./crates/server/Cargo.toml; };
        in craneLib.buildPackage {
          inherit (crate) pname version;
          src = pkgsWithRust.lib.fileset.toSource {
            root = ./.;
            fileset = pkgsWithRust.lib.fileset.unions [
              ./Cargo.toml
              ./Cargo.lock
              (craneLib.fileset.commonCargoSources ./crates/common)
              (craneLib.fileset.commonCargoSources ./crates/server)
              (craneLib.fileset.commonCargoSources ./crates/client_lib)
              (craneLib.fileset.commonCargoSources ./client/rust)
            ];
          };
          cargoExtraArgs = "--locked -p amadou_server";
          nativeBuildInputs = [ pkgsWithRust.clang ]; # for foundationdb-sys crate
          buildInputs = [ fdb ];
          LIBCLANG_PATH = "${pkgsWithRust.libclang.lib}/lib/"; # for foundationdb-sys crate
        };
      };
      # override pkgs to allow unfree and android_sdk
      _module.args.pkgs = import nixos-unstable {
        inherit system;
        config = {
          android_sdk.accept_license = true;
          allowUnfree = true;
        };
      };

      _module.args.pkgs-sys = import nixpkgs {
        inherit system;
        config = {
          android_sdk.accept_license = true;
          allowUnfree = true;
        };
      };

      devenv.shells.default = let
        androidSdk = ((pkgs.androidenv.override {licenseAccepted = true;}).composeAndroidPackages {
          platformVersions = [
            "32" # legacy Android SDK level (kept while verifying transitive plugins)
            "33" # legacy Android SDK level (vibration 3.3.0 uses compileSdk 34)
            "34" # vibration
            "35" # android-35 emulator / jni
            "36" # flutter / integration_test
          ];
          buildToolsVersions = [ "36.0.0" ]; # aapt2, apksigner.. AGP 9 / Flutter 3.50 requires 36.0.0
          #platformToolsVersion = "33.0.3";
          abiVersions = [ "x86_64" ]; # for emulator
          includeEmulator = true;
          includeSystemImages = true; # for emulator
          systemImageTypes = [ "google_apis_playstore" ]; # only install version with playstore
          useGoogleAPIs = true; # for emulator
          includeNDK = true; # for flutter_rust_bridge
          includeCmake = true;
          cmakeVersions = [
            "3.22.1"
          ];
          ndkVersions = [
            #"27.0.12077973" # required by flutter_rust_bridge, see https://github.com/fzyzcjy/flutter_rust_bridge/issues/2739
            "28.2.13676358" # android build
          ];
          extraLicenses = [
            "android-googletv-license"
            "android-sdk-arm-dbt-license"
            "android-sdk-license"
            "android-sdk-preview-license"
            "google-gdk-license"
            "intel-android-extra-license"
            "intel-android-sysimage-license"
            "mips-android-sysimage-license"
          ];

        }).androidsdk;
        androidSdkSubPath="libexec/android-sdk";

        #androidSdk = inputs.android-nixpkgs.sdk.${system} (sdkPkgs: with sdkPkgs; [
        #  platforms-android-34 # flutter 3.22 needs this version
        #  build-tools-30-0-3 # aapt2, apksigner.. flutter needs this version
        #  cmdline-tools-latest # avdmanager, sdkmanager ... mandatory. but flutter doesn't care which version
        #  platform-tools # adb, fastboot. no version choice but flutter doesn't care and the NixOS version is fine too
        #  #tools # deprecated, replaced by cmdline-tools
        #  emulator
        #  #system-images-android-35-google-apis-playstore-x86-64

        #]);
        #androidSdkSubPath="share/android-sdk";

      in {
        packages = with pkgs; [
          #androidStudioPackages.stable
          cmake ninja gtk3 #flutter
          #qemu_kvm
          #google-chrome

          androidSdk
          flutter

          fdb glibc_multi.dev
          flutter_rust_bridge_codegen
          cargo-deny
          cargo-expand # required by flutter_rust_bridge
          wasm-pack # required by flutter_rust_bridge on web
          #rustup # required by cargokit, used by flutter_rust_brigdge: https://github.com/irondash/cargokit/issues/86
          (writeShellApplication { # http://github.com/irondash/cargokit/issues/100#issuecomment-3239395214
            name = "rustup";
            text= ''
              case "$1" in
                run)
                  if [[ "$2" == "stable" ]]; then
                    shift 2
                    if [[ $# -eq 0 ]]; then
                      echo "fake rustup: no command given" >&2
                      exit 1
                    fi
                    exec "$@"
                    exit 0
                  fi
                  ;;

                toolchain)
                  if [[ "$2" == "list" ]]; then
                    echo "stable (default)"
                    exit 0
                  fi
                  ;;

                target)
                  if [[ "$2" == "list" && "$3" == "--toolchain" && "$4" == "stable" && "$5" == "--installed" ]]; then
                    echo "x86_64-unknown-linux-gnu"
                    echo "aarch64-linux-android"
                    echo "i686-linux-android"
                    echo "x86_64-linux-android"
                    #echo "armv7-linux-androideabi"
                    exit 0
                  fi
                  ;;
              esac

              exec ${pkgs.rustup}/bin/rustup "$@"
            '';
          })
          (rustPlatform.buildRustPackage (finalAttrs: rec {
            pname = "cavif";
            version = "1.5.6";

            src = fetchCrate { # github repo doesn't have a Cargo.lock
              inherit (finalAttrs) pname version;
              hash = "sha256-vUmf9kTG3Gm4SH0gRf0NUK7Rr0Xq0BHNW2//5y4jMXY=";
            };

            cargoHash = "sha256-ZMrpisAxcdXCQRzKdLQrnIYRTBCxC+R22+cGZSFFiYg=";

            nativeBuildInputs = [
              nasm
            ];

            meta = {
              description = "AVIF image creator in pure Rust";
              longDescription = "Encoder/converter for AVIF images. Based on rav1e and avif-serialize via the ravif crate, which makes it an almost pure-Rust tool (it uses C LCMS2 for color profiles).";
              homepage = "https://lib.rs/crates/cavif";
              downloadPage = "https://github.com/kornelski/cavif-rs/releases";
              license = lib.licenses.bsd3;
              maintainers = [ ];
            };
          }))
        ];

        languages = {
          nix.enable = true;
          java = {
            enable = true; # also sets JAVA_HOME
            #gradle.enable = true;
            #jdk.package = pkgs.jdk22; # needs to change gradle version in android/gradle/wrapper/gradle-wrapper.properties to 8.8
            jdk.package = pkgs.jdk17;
          };
          #dart.enable = true;
          rust = {
            enable = true;
            channel = "nightly"; # required by flutter_rust_bridge when building for the web
            mold.enable = true;
            components = [ "rustc" "cargo" "clippy" "rustfmt" "rust-analyzer" "rust-src" "rustc-codegen-cranelift-preview" ];
            targets = [
              "wasm32-unknown-unknown"
              "aarch64-linux-android"
              "i686-linux-android"
              #"armv7-linux-androideabi"
              "x86_64-linux-android"
            ];
            rustflags = "-Z threads=8 --cfg tokio_unstable";
          };

        };

        #  Stable SDK paths:
        #  android: $(pwd)/.devenv/profile/${androidSdkSubPath}
        #  flutter: $(pwd)/.devenv/profile
        #  java:    $(pwd)/.devenv/profile/lib/openjdk
        #
        #  flutter doctor --android-licenses
        #  flutter create --no-pub --description "Example" --org "org.example" --project-name "example" --platforms "ios,android,linux,web" example
        #  rm -rf ~/.gradle ~/.cache/flutter ~/.pub-cache ~/.android ~/.dart ~/.dartServer/ ~/.dart-tool/ ~/.flutter ~/.cache/Google/ ~/.config/Google/
        #  rm -rf ~/.gradle ~/.cache/flutter && flutter clean && flutter build apk
        # https://github.com/SharezoneApp/sharezone-app/blob/ca90027f6988c068ca08087c865575c980fc0a8f/devenv.nix
        # https://manuelplavsic.ch/articles/flutter-environment-with-nix/

        #  /home/paulg/.config/tool_state ?

        # avdmanager create avd --device pixel_8_pro --name flutter_emulator --package 'system-images;android-35;google_apis_playstore_ps16k;x86_64'

        scripts = {
          check-rust.exec = ''
            set -euo pipefail
            cd "$DEVENV_ROOT"
            cargo fmt --all --check
            cargo clippy --workspace --all-targets -- -D warnings
            cargo check -p amadou_common_lib -p amadou_client_lib --no-default-features --target wasm32-unknown-unknown
            RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
            cargo deny check bans licenses sources
            python3 .agents/checks/check_arch.py
            cargo test --workspace
          '';
          check-flutter.exec = ''
            set -euo pipefail
            cd "$DEVENV_ROOT/client"
            find lib test integration_test -name '*.dart' \
              ! -path 'lib/rust_ffi/*' ! -name '*.g.dart' ! -name '*.freezed.dart' \
              -exec dart format --output=none --set-exit-if-changed {} +
            dart analyze --fatal-infos --fatal-warnings
            flutter test
          '';
          check-all.exec = ''
            set -euo pipefail
            check-rust
            check-flutter
          '';
          codegen.exec = ''
            set -euo pipefail
            cd "$DEVENV_ROOT/client"
            flutter_rust_bridge_codegen generate
            dart run build_runner build
          '';
          check-codegen.exec = ''
            set -euo pipefail
            cd "$DEVENV_ROOT/client"
            hash_generated() {
              find rust/src/frb_generated.rs lib/rust_ffi lib -maxdepth 5 \
                \( -path 'rust/src/frb_generated.rs' -o -path 'lib/rust_ffi/*' -o -name '*.g.dart' -o -name '*.freezed.dart' \) \
                -type f 2>/dev/null | LC_ALL=C sort | xargs -r sha256sum
            }
            before="$(hash_generated)"
            flutter_rust_bridge_codegen generate
            dart run build_runner build
            after="$(hash_generated)"
            if [ -n "$before" ] && [ "$before" != "$after" ]; then
              echo "Generated FFI/Dart bindings drifted from previously generated outputs; inspect and re-run checks." >&2
              exit 1
            fi
            if [ ! -f rust/src/frb_generated.rs ]; then
              echo "check-codegen: client/rust/src/frb_generated.rs missing after codegen." >&2
              exit 1
            fi
            cd "$DEVENV_ROOT"
            cargo check -p rust_lib_amadou
          '';
        };

        enterShell = ''
          export ANDROID_USER_HOME=$HOME/.android # /!\ some tools are extra retarded and use "$HOME/.config/.android" -_-
          export ANDROID_EMULATOR_HOME=$ANDROID_USER_HOME
          export ANDROID_AVD_HOME=$ANDROID_EMULATOR_HOME/avd

          # custom flutter
          #export FLUTTER_ROOT=$HOME/Repos/flutter
          #export DART_ROOT=$HOME/Repos/flutter/bin/cache/dart-sdk
          #export PATH=$FLUTTER_ROOT/bin:$PATH

          # fix running on linux with native library (flutter_rust_bridge), see https://github.com/fzyzcjy/flutter_rust_bridge/issues/2527#issuecomment-2639428587
          LD_LIBRARY_PATH=\$ORIGIN/lib/:$LD_LIBRARY_PATH

          # As crazy as it sounds, "flutter config" creates this generic looking file in the general user files!
          # It can contain outdated paths to SDKs and then good luck understanding why your project doesn't pick up the correct one!
          # Remove this insanity
          rm -f $HOME/.config/settings

          # Also remove some other crazy files persisting SDK paths
          rm -rf $HOME/.dartServer
          rm -f $DEVENV_ROOT/client/android/local.properties

          # and this one persists the path of the current shell
          rm -f $DEVENV_ROOT/client/android/gradlew

          # remove build dir which contains path to the nix store that might go stale
          rm -rf $DEVENV_ROOT/client/build

          # Yet another flutter workaround: #https://github.com/flutter/flutter/issues/159199
          mkdir -p $DEVENV_ROOT/client/build/native_assets/linux
        '';

        env = rec {
          ANDROID_HOME = "${androidSdk}/${androidSdkSubPath}";
          ANDROID_SDK_ROOT = ANDROID_HOME; # androidSdkSubPath="share/android-sdk"; deprecated
          ANDROID_NDK_ROOT = "${ANDROID_HOME}/ndk-bundle";

          FLUTTER_ROOT = "${pkgs.flutter}";
          DART_ROOT = "${pkgs.flutter}/bin/cache/dart-sdk";

          QT_QPA_PLATFORM = "wayland;xcb"; # emulator related: try using wayland, otherwise fall back to X.
          CHROME_EXECUTABLE = "${pkgs-sys.google-chrome}/bin/google-chrome-stable";
          LD_LIBRARY_PATH =
            "${fdb.lib}/lib" # needed when debugging in vscode
            + ":${pkgs.lib.makeLibraryPath [pkgs.vulkan-loader pkgs.libGL]}"; # emulator related: vulkan-loader and libGL shared libs are necessary for hardware decoding
          LIBCLANG_PATH="${pkgs.libclang.lib}/lib/"; # for foundationdb-sys crate
        };
      };
    };
  };
}
