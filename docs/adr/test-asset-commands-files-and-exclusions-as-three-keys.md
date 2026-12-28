---
id: "ADR-701e68e1-f08e-4a6a-ade1-eccf26751f8e"
type: adr
name: "テスト資産の出どころと除外は、test_asset_commands・test_asset_files・test_asset_exclusions の 3 つのキーに書く"
description: "テスト資産を列挙するコマンド、コミットした一覧のファイル、一覧から外す資産を、設定ファイルのトップレベルの test_asset_commands・test_asset_files・test_asset_exclusions の 3 つのキーに分けて書く。"
section: model-config
status: stable
sources:
  - id: "issue-356"
    resource: "https://github.com/yasunori0418/mitodoke/issues/356"
    title: "epic: テスト資産の一覧と matrix を実装する（#336 から分離した epic）"
justifies:
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
references:
  - "ADR-df8a7f64-2b0e-44a0-8f89-b07065fdb1b2"
  - "ADR-718b1fbb-5b38-445a-a25d-a7248ea6c32a"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T20:24:22+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-29T00:38:53+09:00"
---
# テスト資産の出どころと除外は、test_asset_commands・test_asset_files・test_asset_exclusions の 3 つのキーに書く

- ステータス: stable
- 日付: 2026-12-28
- 関連: [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて英語のスネークケースで名付け、キーの一覧は設計が持つ](config-top-level-key-list-held-by-design.md), [テスト資産の列挙は内蔵せず、設定のコマンドかコミットしたファイルから読む](test-assets-listed-by-configured-sources.md), GitHub Issue #356
- 起点: issue #356 の計画の grilling（2026-12-28）で確定

## 背景

テスト資産の一覧は、設定に書いた列挙のコマンドとコミットした一覧のファイルから読み、一覧から外す資産も設定に書くと決めている。
設定ファイルのキーの名前と分け方は決まっていなかった。

## 決定

設定ファイルのトップレベルに、次の 3 つのキーを置く。どのキーも省ける。

- `test_asset_commands`: テスト資産を列挙するコマンド
- `test_asset_files`: コミットした一覧のファイル
- `test_asset_exclusions`: 一覧から外す資産

## 根拠

[設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて英語のスネークケースで名付け、キーの一覧は設計が持つ](config-top-level-key-list-held-by-design.md)
は、設定の入力 1 つにトップレベルのキーを 1 つ置く。コマンド、ファイル、除外は、値の形も検証の規則も違う別の入力である。
キーを分ければ、1 つのキーの値は 1 つの形で読める。

## 棄却した代替案

### コマンドとファイルを、1 つの列（`test_asset_sources`）に混ぜる

要素の形が 2 通りになり、検証と誤りの文が増える。

### `test_assets` の下に、出どころと除外を入れ子で置く

出どころと除外は、読む段階も検証の規則も別である。トップレベルのキー 1 つが表す、1 つの入力に当たらない。
