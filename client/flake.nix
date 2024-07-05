{
  description = "Amadou";

  nixConfig = {
    extra-trusted-public-keys = "devenv.cachix.org-1:w1cLUi8dv3hnoSPGAuibQv+f9TZLr6cv/Hm9XgU50cw=";
    extra-substituters = "https://devenv.cachix.org";
  };

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    android-nixpkgs = {
      url = "github:tadfisher/android-nixpkgs/stable";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    devenv = {
      url = "github:cachix/devenv";
      # don't override deps to be able to use the cache
    };
    flake-parts = {
      url = "github:hercules-ci/flake-parts";
      inputs.nixpkgs-lib.follows = "nixpkgs";
    };
  };

  outputs = inputs @ {nixpkgs, flake-parts, ...}: flake-parts.lib.mkFlake { inherit inputs; } {
    imports = [
      inputs.devenv.flakeModule
    ];
    systems = nixpkgs.lib.systems.flakeExposed;

    perSystem = {system, pkgs, ...}: {
      # override pkgs to allow unfree and android_sdk
      _module.args.pkgs = import nixpkgs {
        inherit system;
        config = {
          android_sdk.accept_license = true;
          allowUnfree = true;
        };
      };

      devenv.shells.default = let
        #androidSdk = (pkgs.androidenv.composeAndroidPackages {
        #  platformVersions = [ "34" ];
        #  buildToolsVersions = ["30.0.3"];
        #  #platformToolsVersion = "33.0.3";
        #  #abiVersions = [ "x86_64" ];
        #}).androidsdk;
        #androidSdkSubPath="lib-exec/android-sdk";

        androidSdk = inputs.android-nixpkgs.sdk.${system} (sdkPkgs: with sdkPkgs; [
          platforms-android-34 # flutter 3.22 needs this version
          build-tools-30-0-3 # aapt2, apksigner.. flutter needs this version
          cmdline-tools-latest # avdmanager, sdkmanager ... mandatory. but flutter doesn't care which version
          platform-tools # adb, fastboot. no version choice but flutter doesn't care and the NixOS version is fine too
          #tools # deprecated, replaced by cmdline-tools
          emulator
          #system-images-android-35-google-apis-playstore-x86-64

        ]);
        androidSdkSubPath="share/android-sdk";

      in {pkgs, config, ...}:{
        packages = with pkgs; [
          androidStudioPackages.stable
          flutter
          #google-chrome
          
          #androidSdk
        ];

        languages.java = {
          enable = true; # also sets JAVA_HOME
          #gradle.enable = true;
          #jdk.package = pkgs.jdk22; # needs to change gradle version in android/gradle/wrapper/gradle-wrapper.properties to 8.8
          jdk.package = pkgs.jdk17;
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

        #  /home/paulg/.config/tool_state ?

        enterShell = ''
          export ANDROID_HOME="$HOME/Android/Sdk" # we expect it to be already installed
          export ANDROID_SDK_ROOT="$ANDROID_HOME"
        '';

        env = rec {
          #ANDROID_HOME = "${androidSdk}/${androidSdkSubPath}";
          #ANDROID_SDK_ROOT = ANDROID_HOME; # androidSdkSubPath="share/android-sdk"; deprecated
          #CHROME_EXECUTABLE = "${pkgs.google-chrome}/bin/google-chrome-stable";
        };
      };
    };
  };
}
