---
id: "ADR-21f5b498-82c5-4c84-a1c4-0bea23513fe7"
type: adr
name: "verify の対話は stdout に表示し、候補は番号の入力で選ばせる"
description: "verify の対話は、候補・確認の問い・入力を促す行をすべて stdout に出す。候補には番号を付けて並べ、番号と Enter の行入力で選ばせ、不正な入力は訊き直す。"
section: verification
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
  - "REQ-73949e27-20a9-4df4-9265-a7d7048d22fe"
references:
  - "ADR-07b4beb7-5cbc-4d32-91f4-743acccc1f1c"
  - "ADR-7950f7a8-ecc6-4045-bf82-19317aef497e"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T01:41:17+09:00"
---
# verify の対話は stdout に表示し、候補は番号の入力で選ばせる

- ステータス: stable
- 日付: 2026-12-31
- 関連: [verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](verify-dialogue-started-only-by-interactive-option.md), [実行中に呼ぶ外部のプロセスは、git と設定のコマンドだけにする](external-processes-limited-to-git-and-configured-commands.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定

## 背景

[verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](verify-dialogue-started-only-by-interactive-option.md)
は、対話で枝と item を選ばせると決めた。選ぶ画面の形と、対話の表示を stdout と stderr のどちらに出すかは
決まっていなかった。対話は `--json` を持たないので、stdout にエンベロープを出すことは無い。

## 決定

- 選ぶ画面は、番号の行入力にする。候補に番号を付けて並べ、人は番号と Enter で選ぶ
- 不正な入力は、誤りで終わらずに訊き直す
- 対話の表示（候補、確認の問い、入力を促す行）は、すべて stdout に出す

## 根拠

- 行入力なら、端末を描く crate を足さずに作れる。受け入れテストも、制御文字を解釈せずに出力の行を読める
- 対話を始めるときに stdout が端末であることを確かめているので、stdout に出した表示は人に届く

## 棄却した代替案

### 全画面の選択の画面にする

端末を描く crate が増え、テストが制御文字を読むことになる。

### 候補の絞り込みを付ける

番号の行入力に、あとから足せる。

### 選択に使うコマンドを設定で指定する

`mitodoke` が呼ぶ外部のプロセスの一覧（[実行中に呼ぶ外部のプロセスは、git と設定のコマンドだけにする](external-processes-limited-to-git-and-configured-commands.md)）を広げることになる。

### 対話の表示を stderr に出す

`2>file` を付けた実行で、対話が見えなくなる。
