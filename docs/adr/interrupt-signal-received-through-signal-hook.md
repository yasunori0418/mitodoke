---
id: "ADR-c2a6f10d-c826-4f20-bd23-dd31620f0a4b"
type: adr
name: "verify の割り込みは、crate の signal-hook で受ける"
description: "verify が SIGINT を受ける手段に crate の signal-hook を使い、mitodoke のコードに unsafe を書かない。"
section: product-scope
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-84ff9485-01e9-4818-90ec-9822589ded7f"
references:
  - "ADR-85c27fec-1083-493d-b8f2-c85e44068edc"
  - "ADR-22a2cfdf-7f6f-4315-9a73-d3067684cf8b"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T08:45:47+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:14+09:00"
---
# verify の割り込みは、crate の signal-hook で受ける

- ステータス: stable
- 日付: 2027-01-01
- 関連: [verify は、入力待ちの割り込みと、ビューアかエディタが割り込みで終わったことと、item を渡した実行のコミットが割り込みで済まなかったことを中断とし、割り込みを表す exit code で終える](interrupt-at-prompt-or-in-viewer-or-editor-exits-as-interrupted.md), [Rust で書き、sara-core を crate として組み込む](rust-cli-embedding-sara-core.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定

## 背景

[verify は、入力待ちの割り込みと、ビューアかエディタが割り込みで終わったことと、item を渡した実行のコミットが割り込みで済まなかったことを中断とし、割り込みを表す exit code で終える](interrupt-at-prompt-or-in-viewer-or-editor-exits-as-interrupted.md)
は、入力待ちの SIGINT ではそこまでの記録をコミットしてから終わり、ビューア・エディタ・コミットの git の実行中の SIGINT では
終わらないと決めた。SIGINT の既定の動作はプロセスを終わらせるので、`mitodoke` が自分で SIGINT を受ける手段が要る。Rust の標準
ライブラリは、シグナルを受ける手段を持たない。

## 決定

SIGINT は、crate `signal-hook`（0.4 系）で受ける。`mitodoke` のコードに `unsafe` を書かない。

受ける時点、スレッドの分け方、crate の型を出してよい範囲は、design
[verify の対話は番号の行入力で選ばせ、設定のビューアとエディタを端末のまま起動し、終わり方ごとに記録をコミットする](../design/verify-dialogue-reads-numbers-and-runs-viewer-and-editor.md)
が持つ。

## 根拠

- シグナルのハンドラの中で呼べる関数の制約と OS の差を、crate に任せられる
- 0.4.7 を使った試作で、入力待ちの Ctrl-C と `kill -INT`、入力の終わり、子の実行中の Ctrl-C を子の終わり方で見分けることなど
  8 通りの動きを確かめた。確かめたのは Linux だけである

## 棄却した代替案

### crate `libc` の `sigaction` を直に呼ぶ

`src/` に `unsafe` が入り、ハンドラの制約と OS の差を自分のコードで守ることになる。
