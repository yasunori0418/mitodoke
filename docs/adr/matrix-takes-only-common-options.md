---
id: "ADR-26d0d351-f5aa-4bdb-aed4-1d22a223baa4"
type: adr
name: "matrix の引数は、共通の --json・--config・--help だけにする"
description: "matrix は共通の --json・--config・--help だけを受け、出力先のパスと書式を選ぶ引数を持たない。"
section: commands
status: stable
sources:
  - id: "issue-392"
    resource: "https://github.com/yasunori0418/mitodoke/issues/392"
    title: "epic: matrix を実装する（#356 から分離した epic）"
justifies:
  - "REQ-815ed66d-90b4-46ea-8c8c-d381052d9a03"
references:
  - "ADR-2b4bb97f-93d4-4e99-b715-552d32a99c43"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:16:37+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:08+09:00"
---
# matrix の引数は、共通の --json・--config・--help だけにする

- ステータス: stable
- 日付: 2026-12-29
- 関連: [changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](envelope-changes-dry-run-label-and-path-keys.md), GitHub Issue #392
- 起点: issue #392 の計画の grilling（2026-12-29）で確定

## 背景

`matrix` の対応表は、文書としてファイルに残す使い方も考えられる。共通の引数のほかに、出力先や書式を選ぶ引数を持たせるかは
決まっていなかった。

## 決定

`matrix` の引数は、共通の `--json`・`--config`・`--help` だけにする。

## 根拠

`matrix` は読むだけのサブコマンドで、結果は標準出力に出る。ファイルに残すことも、ほかの書式に変えることも、`matrix` の外でできる。

## 棄却した代替案

### 出力先のパスを受ける

ファイルを書くと、読むだけのサブコマンドでなくなり、`dryRun` と `changes[]` の規則を変えることになる。標準出力をシェルでファイルに
向ければ足りる。

### 書式を選ぶ引数を持つ

求める製品がまだ無く、`--json` から作れる。
