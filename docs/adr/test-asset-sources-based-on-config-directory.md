---
id: "ADR-6a66801b-22e1-4fb2-abf9-5801f1e9b2f2"
type: adr
name: "列挙のコマンドの作業ディレクトリと一覧のファイルのパスの基点を、設定ファイルのあるディレクトリにする"
description: "テスト資産を列挙するコマンドは設定ファイルのあるディレクトリを作業ディレクトリにして実行し、test_asset_files のパスは同じディレクトリからの相対パスで書き、資産識別子はパスとして解釈しない。"
section: commands
status: stable
sources:
  - id: "issue-356"
    resource: "https://github.com/yasunori0418/mitodoke/issues/356"
    title: "epic: テスト資産の一覧と matrix を実装する（#336 から分離した epic）"
justifies:
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
references:
  - "ADR-2e247081-26c7-4dec-b781-e8d710218683"
  - "ADR-c737be5b-39b9-4cf8-86e6-0d6d8a2312a6"
  - "ADR-beea4989-2605-4f06-82a0-14ada2f46b9e"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T20:24:22+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-29T00:39:11+09:00"
---
# 列挙のコマンドの作業ディレクトリと一覧のファイルのパスの基点を、設定ファイルのあるディレクトリにする

- ステータス: stable
- 日付: 2026-12-28
- 関連: [列挙のコマンドは段の列の列で書き、人の識別子のコマンドと同じ規則で実行する](test-asset-commands-as-lists-of-stages-without-shell.md), [型ごとの置き場所は組み込みの 10 型に必須にして既定を持たず、テスト系の型の置き場所と規則に反するパスと入れ子を拒む](type-locations-required-without-defaults-and-not-nested.md), [test_case はテスト資産の識別子を resource に持つ](test-case-resource-holds-asset-identifier.md), GitHub Issue #356
- 起点: issue #356 の計画の grilling（2026-12-28）で確定

## 背景

設定ファイルは `--config` で作業ディレクトリの外のものも指せる。列挙のコマンドをどのディレクトリで実行するかと、
`test_asset_files` のパスをどこからの相対パスとして読むかは決まっていなかった。人の識別子のコマンドは、`mitodoke` を実行した
ディレクトリで動く。

## 決定

列挙のコマンドの作業ディレクトリと、`test_asset_files` のパスの基点は、どちらも設定ファイルのあるディレクトリにする。

- `test_asset_files` に書けるのは相対パスだけにする。空のパス、絶対パス、`..` を含むパスは、型ごとの置き場所の `path` と同じく、
  不正な設定として拒む。置き場所どうしの重なりと入れ子の規則は当てない
- 資産識別子は書かれたままの文字列として比べ、パスとして解釈しない

## 根拠

資産識別子は test_case の `resource` と同じ表記で、リポジトリの中のパスを書く製品が多い。基点を設定ファイルのあるディレクトリに
すれば、`mitodoke` をどこで実行しても、コマンドの出力と一覧のファイルが同じ表記になる。

人の識別子は、実行した人の環境から取る値なので、基点が違ってよい。

## 棄却した代替案

### `mitodoke` を実行したディレクトリを基点にする

`--config` を使うと、実行した場所で一覧が変わり、test_case の `resource` の表記と合わなくなる。
