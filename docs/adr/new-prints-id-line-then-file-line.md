---
id: "ADR-5bb7dd51-e15b-414e-8ee9-221303f26825"
type: adr
name: "new は起票に成功したときの 2 行を id: → file: の順に固定する"
description: "mitodoke new は --json の無い実行で起票に成功したとき、id: の行を先に、file: の行を後に出し、この順を要件に書いて受け入れテストで確かめる。"
section: commands
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-dde5eee8-1d60-4c78-a6de-e7aaf000e6c6"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:19:20+09:00"
---
# new は起票に成功したときの 2 行を id: → file: の順に固定する

- ステータス: stable
- 日付: 2026-12-19
- 関連: [new は採番した ID と書いたファイルのパスを id: と file: の 2 行で出す](../requirements/new-prints-id-and-file.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-18）で確定

## 背景

要件は、`--json` の無い実行で起票に成功したときに `id: <ID>` と `file: <パス>` の 2 行を出すと定めるが、2 行の順を定めて
いなかった。写した開発用のスクリプトは `id:` → `file:` の順に出し、写した契約テストは 2 行が 1 行ずつあることだけを数える。

## 決定

起票に成功したときの 2 行は、`id:` → `file:` の順に出す。順は要件 [new は採番した ID と書いたファイルのパスを id: と file: の 2 行で出す](../requirements/new-prints-id-and-file.md) に書き、受け入れテストで確かめる。

## 根拠

順を要件に書いてテストで確かめれば、実装を変えたときに順が変わっても気づける。

## 棄却した代替案

### 順を定めない

実装を変えたときに順が変わっても、テストで気づけない。
