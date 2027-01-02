---
id: "INF-7d683bd6-5d87-48e7-ad50-2147dcfbe793"
type: infrastructure
name: "ビルド・検証・リリースの基盤"
description: "Rust のコードの整形・静的解析・カバレッジ・プラットフォームごとの検証、バージョンとタグ、sara の版の揃え、workflow の権限、受け入れテストの実行を支える基盤を draft で表す"
status: draft
satisfies:
  - "QA-1b6075e4-bb76-4da5-86a3-72e7486d7997"
  - "QA-4643187c-702a-4d53-9efe-b8352938d6d7"
  - "QA-b1f0d6f5-3d96-4d3f-9378-5ad23f27249a"
  - "QA-0c13507d-a425-49ac-b98b-eca5185dfb40"
  - "QA-927c1c38-06b7-4980-baf1-d354a9470203"
  - "QA-8f4da12f-6ce7-4d78-9b59-fb67891e8f71"
  - "DSG-e6af0d04-58c4-4c32-83d9-7b0d02fb0dab"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T14:13:39+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:07:47+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:51:31+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-13T00:42:59+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:18:12+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:30:30+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:10+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T16:12:29+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:11+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:48+09:00"
---
# ビルド・検証・リリースの基盤

## 構成

mitodoke の CLI をビルドし、マージ前に検証し、リリースする基盤である。次の規範と設計を支える仕組みを
1 本にまとめる。どの仕組みを使うかは、この item では決めない。

| 規範・設計 | 今の状態 |
|---|---|
| [rustfmt と clippy をマージ前の検証に入れ、手元でも同じ判定を得られるようにする](../quality/formatting-and-static-analysis-before-merge.md) | ルートの flake の `checks.clippy`（`-D warnings`）と `checks.treefmt`（rustfmt を含む）を、CI の `nix flake check` が見る。手元では同じ `nix flake check` か、`dev/` の devShell の `cargo clippy --all-targets -- -D warnings` と `cargo fmt --check` で同じ判定を得る |
| [カバレッジは報告にとどめ、閾値でマージを止めない](../quality/coverage-reported-without-threshold.md) | CI の `coverage` job が、`dev/` の `ci` シェルの `cargo llvm-cov` の結果を Job Summary に出す。閾値は持たず、required にしていない |
| [プラットフォームの差が出る層は、マージ前に開発に使うプラットフォームで、リリース前に配布の対象のすべてのプラットフォームで検証を成功させる](../quality/platform-dependent-layers-verified-on-all-platforms.md) | CI の `flake-check` job が、x86_64-linux・aarch64-linux・aarch64-darwin の 3 つで `nix flake check` を毎回流す。main の ruleset は、開発に使う x86_64-linux の check だけを required にしている。リリースの前にすべてのプラットフォームでの成功を確かめる仕組みは無い |
| [バージョンは一次情報 1 か所から導き、タグとリリースノートは自動で作る](../quality/version-from-single-source-with-automated-tags.md) | 今は無い。バージョンもタグも無い |
| [sara は配る CLI の版が上がるときに組み込む版も上げ、同じタグに揃える](../quality/sara-version-upgrade-policy.md) | `Cargo.lock` が sara-core を 0.13.0 に固定し、`.tack/pins.lock.json` の nur が入れる sara の CLI も 0.13.0 である。2 つの版が揃っていることを確かめる仕組みは無い |
| [workflow は最小権限の permissions を宣言し、外部の action はコミット SHA で固定する](../quality/workflows-least-privilege-and-pinned-actions.md) | `.github/workflows/check.yml` は先頭で `permissions: contents: read` を宣言し、checkout は `persist-credentials: false` で資格情報を残さない。外部の action はコミット SHA で固定している |
| [受け入れテストは、ビルドしたバイナリを fixture のリポジトリに対して実行する](../design/acceptance-test-execution.md) | 受け入れテストを Rust の統合テストとして `tests/` に置き、ルートの flake の `checks.build` がパッケージのビルドの `cargo test` で流す。CI の `flake-check` job が 3 つのプラットフォームでこの check を流す。基準のリビジョンを使うテストが一時ディレクトリに git リポジトリを作るので、`checks.build` は git を使い、パッケージの定義の `nativeCheckInputs` が git を入れる。`--json` の出力を schema に照らす check は無い |

## 今の状態

`status` は `draft` で、上の表のとおり、仕組みのほとんどはまだ無い。#6 の子の epic が仕組みを作り、
そのときに構成を書いて `status` を `stable` にする。
