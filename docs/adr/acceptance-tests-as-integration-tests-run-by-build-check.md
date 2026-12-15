---
id: "ADR-ef3a373c-61b0-47c3-ac31-380c1a7e4ee7"
type: adr
name: "受け入れテストを統合テストとして置き、ビルドの check で流す"
description: "受け入れテストを Rust の統合テストとして tests/ に置き、fixture を tests/fixtures/<名前>/ に置いて、新しい check を加えずにビルドの check で流す。"
section: risk-test-defect
status: stable
sources:
  - id: "issue-215"
    resource: "https://github.com/yasunori0418/mitodoke/issues/215"
    title: "epic: CLI の基盤を作る — Cargo・flake・CI、sara-core を呼ぶモジュール、読み込みの一本化、エンベロープ、受け入れテストの仕組み"
  - id: "issue-215-plan"
    resource: "https://github.com/yasunori0418/mitodoke/issues/215#issuecomment-7691943209"
    title: "#215 の計画 cli-common-modules の決定（2026-12-14）"
justifies:
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-e6af0d04-58c4-4c32-83d9-7b0d02fb0dab"
references:
  - "ADR-5797f9d8-b199-4abf-909e-9e7ac4579596"
  - "ADR-8188dbd5-87b5-414a-abfb-bfcaa5540ddf"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-14T21:31:24+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:21:10+09:00"
---
# 受け入れテストを統合テストとして置き、ビルドの check で流す

- ステータス: stable
- 日付: 2026-12-14
- 関連: [mitodoke 自身のテストのレベルを、単体のテストと受け入れテストの 2 つにする](two-test-levels-unit-and-acceptance.md), [受け入れテストは fixture だけに依り、実物のモデルを重ねない](acceptance-tests-depend-on-fixtures-only.md), [サブコマンドが共通に使うモジュールが外へ公開する関数と型](../design/cli-common-module-surface.md), [受け入れテストは、ビルドしたバイナリを fixture のリポジトリに対して実行する](../design/acceptance-test-execution.md), GitHub Issue #215
- 起点: issue #215 の計画の grilling（2026-12-14）で確定

## 背景

受け入れテストはビルドしたバイナリを fixture のリポジトリに対して実行し、端末からの実行を確かめるものは疑似端末で
流すと決めている。fixture は自分の `mitodoke.yaml` を持ち、実物のモデルを重ねない。受け入れテストをどこに置き、
何で流すかは決まっていなかった。

ルートの flake のビルドの check は、パッケージのビルドの中で `cargo test` を流す。この check は main で
必須の check である。

## 決定

受け入れテストは Rust の統合テストとして `tests/` に置く。fixture は `tests/fixtures/<名前>/` に置き、補助は
`tests/common/` に置く。新しい check は加えず、ビルドの check がビルドに `tests/` を入れて流す。疑似端末で
実行する補助の unsafe は、`tests/common/` の 1 か所に閉じる。

## 根拠

ビルドの check はすでに同じバイナリでテストを流しているので、統合テストとして置けば、必須の check で受け入れ
テストが流れる。統合テストは `cargo test` がビルドしたバイナリのパスを渡すので、ビルドしたバイナリを実行する
受け入れテストの決定と合う。

## 棄却した代替案

### シェルスクリプトを開発用のテストの置き場所に置き、CI の文書の検査の job で流す

その job は必須の check でなく、flake の check にもならない。

### ビルド済みのパッケージに対してテストを流す別の check を加える

ビルドの check がすでに同じバイナリでテストを流すので、check を分ける利点が無い。
