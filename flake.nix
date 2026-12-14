{
  description = "Traceability of quality decisions from requirements to implemented test cases";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
    treefmt-nix = {
      url = "github:numtide/treefmt-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    inputs@{ flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      imports = [ inputs.treefmt-nix.flakeModule ];
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      perSystem =
        { pkgs, lib, ... }:
        let
          cargoToml = lib.importTOML ./Cargo.toml;
          mitodoke = pkgs.rustPlatform.buildRustPackage {
            pname = cargoToml.package.name;
            inherit (cargoToml.package) version;
            # 文書だけの変更でパッケージを作り直さないよう、Rust のビルドに要るファイルだけを入れる。
            src = lib.fileset.toSource {
              root = ./.;
              fileset = lib.fileset.unions [
                ./Cargo.toml
                ./Cargo.lock
                ./src
                ./tests
              ];
            };
            cargoLock = {
              lockFile = ./Cargo.lock;
              # git 依存の hash。outturn の rev を変えたら更新する。
              outputHashes."outturn-0.1.0" = "sha256-L0igcfHMkupEpZntsOCNiaU7T9PndUinIozF/iXAW0s=";
            };
            meta.mainProgram = "mitodoke";
          };
        in
        {
          packages = {
            inherit mitodoke;
            default = mitodoke;
          };

          checks = {
            # checkPhase で cargo test も走る。
            build = mitodoke;
            clippy = mitodoke.overrideAttrs (old: {
              pname = "${old.pname}-clippy";
              nativeBuildInputs = old.nativeBuildInputs ++ [ pkgs.clippy ];
              buildPhase = ''
                runHook preBuild
                cargo clippy --all-targets --offline -- -D warnings
                runHook postBuild
              '';
              doCheck = false;
              installPhase = ''
                touch $out
              '';
            });
          };

          treefmt = {
            projectRootFile = "flake.nix";
            programs.nixfmt = {
              enable = true;
              package = pkgs.nixfmt;
            };
            programs.rustfmt = {
              enable = true;
              edition = cargoToml.package.edition;
            };
          };
        };
      flake = {
        # プロジェクト固有の outputs をここに追加
      };
    };
}
