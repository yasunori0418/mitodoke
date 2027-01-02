---
id: "ADR-8cd8acb2-112a-4e04-94ef-f06eb08f60c5"
type: adr
name: "設定ファイルの絶対パスはリンクを解決せずに作る"
description: "設定ファイルの絶対パスは、作業ディレクトリと渡されたパスをつないで . と .. を文字の上で畳んで作り、シンボリックリンクを解決しない。"
section: json-output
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
references:
  - "ADR-ece53521-d8e1-4175-8864-3fc751b022d1"
  - "ADR-5d77ad02-8030-42ae-8d58-fefea17372cc"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:21:17+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:39:33+09:00"
---
# 設定ファイルの絶対パスはリンクを解決せずに作る

- ステータス: stable
- 日付: 2026-12-14
- 関連: [作業ディレクトリは workingDirectory に出し、設定ファイルのパスと、actor の環境変数を含む暗黙の入力の値を info に記録する](working-directory-and-implicit-inputs-including-keep-actor-recorded-in-envelope.md), [文書を表す item には、どのサブコマンドでも、設定ファイルのあるディレクトリからの文書のパスを添える](document-items-carry-config-relative-file-path.md), [サブコマンドが共通に使うモジュールが外へ公開する関数と型](../design/cli-common-module-surface.md), GitHub Issue #215
- 起点: issue #215 の計画の grilling（2026-12-14）で確定

## 背景

読んだ設定ファイルの絶対パスはトップレベルの `info` に記録し、文書を表す item には、設定ファイルのあるディレクトリ
からの文書のパスを添えると決めている。`--config` に渡すパスは相対パスでもよく、`..` やシンボリックリンクを
含みうる。絶対パスをどう作るかは決まっていなかった。

## 決定

設定ファイルの絶対パスは、作業ディレクトリと渡されたパスをつなぎ、`.` と `..` を文字の上で畳んで作る。
シンボリックリンクは解決しない。設定ファイルのあるディレクトリは、この絶対パスの親にする。

## 根拠

リンクを解決すると、リンクの先のディレクトリが基点になり、文書の相対パスが `..` を含む形になりうる。利用者が
渡したパスの形のまま基点を決めれば、記録するパスが利用者の指したパスと対応する。

`..` を畳めば、走査が返す文書のパスと設定ファイルのあるディレクトリが前方で一致し、文書の相対パスを作れる。

## 棄却した代替案

### リンクを解決して絶対パスを作る

リンクの先のディレクトリが基点になり、文書の相対パスが `..` を含む形になりうる。

### `..` を畳まずに残す

走査が返す文書のパスと前方で一致しなくなり、相対パスを作れない見込みがある。
