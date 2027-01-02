---
id: "ADR-9f885cda-dec7-4535-8f69-d967c7e8a72b"
type: adr
name: "verify が起点に出す adr と用語の一覧は、ファイル名の順に並べる"
description: "verify が起点に adr か ubiquitous_term を選んだときに出す item の一覧は、ファイル名の順（バイト順）に並べる。"
section: verification
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
references:
  - "ADR-319f319a-e826-4709-a779-55155e332340"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T02:50:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:38+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:32+09:00"
---
# verify が起点に出す adr と用語の一覧は、ファイル名の順に並べる

- ステータス: stable
- 日付: 2026-12-09
- 関連: [item を指定しない verify は、枝の根からの最も長い経路で層を決め、どの item もその上流より先に示さない](verify-walk-layers-by-longest-path.md), [verify の起点に選べる型を、solution・adr・ubiquitous_term にする](verify-starts-from-solution-adr-or-term.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。写した契約テストの期待にだけある verify の挙動を、要件に起こすと決めた

## 背景

[verify の起点に選べる型を、solution・adr・ubiquitous_term にする](verify-starts-from-solution-adr-or-term.md)
により、`verify` は起点に `adr` か `ubiquitous_term` を選ぶと、その型の item の一覧から選ばせる。写した契約テストは、
この一覧がファイル名の順に並ぶことを期待する。

要件
[verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md)
は、枝の同じ層の中を ID の順に表示すると定めるが、一覧の並びは定めていない。ID は UUID で、ID の順は人には意味を持たない。

## 決定

`verify` が起点に出す `adr` と `ubiquitous_term` の一覧は、ファイル名の順（バイト順）に並べる。枝の同じ層の中を ID の順に
表示する要件は変えない。

## 根拠

人が読んで探すものはファイル名の順にし、機械が読む結果は key である ID の順にする。一覧は、人が読んで 1 本を探すものである。

## 棄却した代替案

### ID の順に並べる

一覧の並びが人には無作為に見える。

### 枝の層の中の順もファイル名の順にそろえる

層の中の順は ID の順と決めてあり、その決定を変えることになる。

### 並び順を定めない

出力が実行ごとに変わりうる。
