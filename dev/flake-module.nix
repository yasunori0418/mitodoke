{ inputs, ... }:
{
  imports = [
    inputs.treefmt-nix.flakeModule
    inputs.layat.flakeModules.default
    # dev/skills/ を .claude/skills/ へ配置する config（perSystem.layat.skills）。
    ./layat.nix
  ];
  perSystem =
    {
      config,
      inputs',
      lib,
      pkgs,
      ...
    }:
    let
      cargoToml = lib.importTOML ../Cargo.toml;
      inherit (config.packages) mitodoke;

      # dev/tests/term-avoid.sh が avoid の綴りの検出に使う。
      textlint = pkgs.textlint.withPackages [ pkgs.textlint-rule-prh ];

      # sara new を包む item 起票ラッパー。
      #
      #   sara-new <型> <slug> <配置ディレクトリ> -- --description <要約> [<sara new のオプション>...]
      #
      # 実体の dev/scripts/sara-new.sh を PATH に載せる薄い wrapper。
      sara-new = pkgs.writeShellApplication {
        name = "sara-new";
        runtimeInputs = [
          inputs'.nur.packages.sara
          # date / mkdir / mv / rm / tr。
          pkgs.coreutils
          # ID 行の抽出に使う。
          pkgs.gnused
          # frontmatter の閉じの直前へ generated を足すのに使う。
          pkgs.gawk
          # 下の text が exec するインタプリタ自身。
          pkgs.bash
        ];
        text = ''
          exec bash ${./scripts/sara-new.sh} "$@"
        '';
      };

      # sara ドキュメントグラフの未カバーを列挙する決定論コマンド。
      #
      #   sara-gap [--json]
      #
      # 実体の dev/scripts/sara-gap.sh を PATH に載せる薄い wrapper。
      sara-gap = pkgs.writeShellApplication {
        name = "sara-gap";
        runtimeInputs = [
          inputs'.nur.packages.sara
          pkgs.jq
          pkgs.coreutils
          # sara.toml のある走査基点をリポジトリルート基準で解決するため。
          pkgs.git
          # 下の text が exec するインタプリタ自身。
          pkgs.bash
        ];
        text = ''
          exec bash ${./scripts/sara-gap.sh} "$@"
        '';
      };

      # 再確認待ちの item・`--base` の ref からの generated の更新漏れ・人の確認が無い high の risk・見直しの候補などを列挙する決定論コマンド。
      #
      #   sara-fresh [--json] [--base <ref>]
      #
      # 実体の dev/scripts/sara-fresh.sh を PATH に載せる薄い wrapper。
      sara-fresh = pkgs.writeShellApplication {
        name = "sara-fresh";
        runtimeInputs = [
          inputs'.nur.packages.sara
          pkgs.jq
          # frontmatter の generated / verified と据え置きの記録を読む yq-go（mikefarah/yq v4）。
          pkgs.yq-go
          # frontmatter を 1 本の multi-document にまとめるのに使う。
          pkgs.gawk
          pkgs.coreutils
          # sara.toml のある走査基点をリポジトリルート基準で解決するため。
          pkgs.git
          # 下の text が exec するインタプリタ自身。
          pkgs.bash
        ];
        text = ''
          exec bash ${./scripts/sara-fresh.sh} "$@"
        '';
      };

      # 見直しの候補を更新せずそのままにする判断を、据え置きの記録として書くコマンド。
      #
      #   sara-keep <item> --reason <文>
      #
      # 実体の dev/scripts/sara-keep.sh を PATH に載せる薄い wrapper。
      sara-keep = pkgs.writeShellApplication {
        name = "sara-keep";
        runtimeInputs = [
          # 見直しの候補の判定。
          sara-fresh
          pkgs.jq
          # 記録の TOML を読み書きする yq-go（mikefarah/yq v4）。
          pkgs.yq-go
          pkgs.coreutils
          # リポジトリルートの解決。
          pkgs.git
          # 下の text が exec するインタプリタ自身。
          pkgs.bash
        ];
        text = ''
          exec bash ${./scripts/sara-keep.sh} "$@"
        '';
      };

      # 枝を選んで上流から順に item を表示し、人の確認を verified に記録する対話のコマンド。
      #
      #   sara-verify [--all]
      #
      # 実体の dev/scripts/sara-verify.sh を PATH に載せる薄い wrapper。ビューアの leaf は flake に入れず、PATH から使う。
      sara-verify = pkgs.writeShellApplication {
        name = "sara-verify";
        runtimeInputs = [
          inputs'.nur.packages.sara
          pkgs.jq
          # frontmatter の generated / verified を読む yq-go（mikefarah/yq v4）。
          pkgs.yq-go
          # frontmatter を 1 本の multi-document にまとめ、verified へ要素を足すのに使う。
          pkgs.gawk
          pkgs.coreutils
          # 確認の問いを # の行にするのに使う。
          pkgs.gnused
          # リポジトリルートの解決・未コミットの変更の確認・記録のコミット。
          pkgs.git
          # 枝と、記録するかどうかを選ぶ。
          pkgs.fzf
          # SARA_VERIFY_HUMAN_ID が無いときに <id> を gh api user で得る。
          pkgs.gh
          # 下の text が exec するインタプリタ自身。
          pkgs.bash
        ];
        text = ''
          exec bash ${./scripts/sara-verify.sh} "$@"
        '';
      };
    in
    {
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
        # tack が配布する resolver。上流との差分を増やさないよう整形しない。
        settings.global.excludes = [ ".tack/default.nix" ];
        programs.nixfmt = {
          enable = true;
          package = pkgs.nixfmt;
        };
        programs.rustfmt = {
          enable = true;
          edition = cargoToml.package.edition;
        };
      };

      devShells = {
        # ローカル開発用: LSP・linter・formatter フル搭載
        default = pkgs.mkShell {
          packages = with pkgs; [
            statix # Nix linter
            nixd # Nix language server
            config.formatter # nix fmt と同じ treefmt
            inputs'.nur.packages.sara # ドキュメント間の関連性の記述・検証
            # item 起票ラッパー（sara new + 規約どおりの rename）。
            sara-new
            # グラフ未カバーと到達率の列挙。
            sara-gap
            # 再検証待ちの item・generated の更新漏れ・人の確認が無い high の risk の列挙。
            sara-fresh
            # 据え置きの記録を書くコマンド。
            sara-keep
            # 枝を選んで人の確認を記録する対話のコマンド。
            sara-verify
            # CASE frontmatter を読む yq-go（mikefarah/yq v4）。python-yq とは別実装。
            yq-go
            # test-doc-matrix.sh が sara report matrix --format json を整形するのに使う。
            jq
            # dev/skills/ のスキルを .claude/skills/ へ配置する。
            inputs'.layat.packages.layat
            # Rust のツールチェーン。版はルートの flake と同じ nixpkgs に従う。
            cargo
            rustc
            clippy
            rustfmt
            cargo-llvm-cov
          ];
          # cargo-llvm-cov は rustc と同じ LLVM の llvm-cov と llvm-profdata を使う。
          env = {
            LLVM_COV = "${pkgs.rustc.llvm}/bin/llvm-cov";
            LLVM_PROFDATA = "${pkgs.rustc.llvm}/bin/llvm-profdata";
          };
          shellHook = ''
            export REPO_ROOT=$(git rev-parse --show-superproject-working-tree --show-toplevel)
            # dev/skills/ を .claude/skills/ に配置する。競合したら待たずに skip する。
            layat apply skills -f "$REPO_ROOT" --no-wait
          '';
        };

        # CI の sara check と dev/tests/ の各テスト専用シェル。
        sara = pkgs.mkShell {
          packages = [
            inputs'.nur.packages.sara
            sara-new
            sara-gap
            sara-fresh
            sara-keep
            sara-verify
            # 以下は dev/tests/ の各テストが使う。
            pkgs.git
            pkgs.gnused
            pkgs.coreutils
            # dev/tests/sara-new.sh が fixture の残存ファイルを数えるのに使う。
            pkgs.findutils
            pkgs.gnugrep
            # dev/tests/test-doc-map.sh が CASE frontmatter を読む yq-go（mikefarah/yq v4）。
            pkgs.yq-go
            # dev/tests/sara-gap.sh が --json 出力のアサーションに使う。
            pkgs.jq
            # dev/tests/term-avoid.sh が avoid の綴りを検出する。
            textlint
            # dev/tests/test-design-pair.sh が対の JSON を Schema で確かめる。
            pkgs.check-jsonschema
          ];
          env.TERM = "dumb";
        };

        # CI 用: 最小構成 + TERM=dumb
        ci = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            rustc
            clippy
            rustfmt
            cargo-llvm-cov
          ];
          env = {
            TERM = "dumb";
            LLVM_COV = "${pkgs.rustc.llvm}/bin/llvm-cov";
            LLVM_PROFDATA = "${pkgs.rustc.llvm}/bin/llvm-profdata";
          };
          shellHook = ''
            export REPO_ROOT=$(git rev-parse --show-superproject-working-tree --show-toplevel)
          '';
        };
      };
    };
}
