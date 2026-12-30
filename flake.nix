{
  description = "Traceability of quality decisions from requirements to implemented test cases";

  outputs =
    { self, ... }:
    let
      # 依存は flake の inputs ではなく .tack/pins.toml で管理する。
      # _ で始まる属性と __functor は tack の管理用なので、inputs として渡さない。
      pins = removeAttrs (import ./.tack) [
        "_meta"
        "_patched"
        "__functor"
      ];
      # flake-parts の inputs' は引数の inputs ではなく self.inputs を読むため、self 側にも載せる。
      inputs = pins // {
        self = self // {
          inputs = pins;
        };
      };
    in
    inputs.flake-parts.lib.mkFlake { inherit inputs; } {
      imports = [ inputs.flake-parts.flakeModules.partitions ];
      # 開発用の出力を分け、パッケージの評価で treefmt-nix・nur・layat を取得しないようにする。
      partitionedAttrs = {
        checks = "dev";
        devShells = "dev";
        formatter = "dev";
        layat = "dev";
      };
      partitions.dev.module = ./dev/flake-module.nix;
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
            nativeCheckInputs = [ pkgs.git ];
            meta.mainProgram = "mitodoke";
          };
        in
        {
          packages = {
            inherit mitodoke;
            default = mitodoke;
          };
        };
      flake = {
        # プロジェクト固有の outputs をここに追加
      };
    };
}
