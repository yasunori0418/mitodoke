---
id: "ADR-26d5c45d-036f-40d5-bf7d-f6547a2df75c"
type: adr
name: "サブコマンドを init・new・gap・fresh・index・matrix・model・verify・keep・export・check に分ける"
description: "mitodoke の CLI のサブコマンドを、据え置きの記録を書く keep を含む 11 個にし、すべてに --json を持たせ、index と model の --check は差分があれば exit code 1 で終える。"
section: commands
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
supersedes:
  - "ADR-7f129590-f719-42a9-b50e-8f94392dcfb8"
references:
  - "ADR-7bea8abc-2ccf-4010-9903-323e936e58f3"
  - "ADR-26447f75-8fbe-4d26-b1fc-7a64b15feb57"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:32:38+09:00"
---
# サブコマンドを init・new・gap・fresh・index・matrix・model・verify・keep・export・check に分ける

- ステータス: stable
- 日付: 2027-01-02
- 関連: [検査・起票・生成を、別の実行ファイルに分けず 1 つの CLI のサブコマンドとして持つ](subcommands-held-inside-one-cli.md), [据え置きの記録は、下流の item を 1 つ取る keep で、当たる記録の無い見直しの候補のすべてに 1 度に書く](keep-records-unrecorded-candidates-of-one-item-at-once.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定。サブコマンドを init・new・gap・fresh・index・matrix・model・verify・export・check に分け、init は初期の設定ファイルを生成する ADR を書き直した

## 背景

mitodoke の開発では、起票・つながりの欠けの報告・再確認待ちの報告・index.md の生成・対応表の生成を、別々の script で行っている。CLI は script の機能に加えて、初期の設定ファイルの生成、設定からの model.yaml の生成、人の確認の記録、item の一覧の JSON の出力、検査をまとめて実行する機能を持つ。

見直しの候補を更新せずそのままにする判断は、据え置きの記録として残す（[据え置きの記録は、下流の item を 1 つ取る keep で、当たる記録の無い見直しの候補のすべてに 1 度に書く](keep-records-unrecorded-candidates-of-one-item-at-once.md)）。この記録を書く機能を、どのサブコマンドに置くかを決める必要がある。

## 決定

サブコマンドは `mitodoke init`・`new`・`gap`・`fresh`・`index`・`matrix`・`model`・`verify`・`keep`・`export`・`check` の 11 個とし、機能ごとに分ける。`init` と `keep` 以外は今の script の名前から `sara-` などを外した名前にする。

- `init` は、初期の設定ファイルを生成する
- `keep` は、据え置きの記録を書く
- すべてのサブコマンドは `--json` を持つ
- `index` と `model` は、生成した結果とコミットされたファイルの差分を確かめる `--check` を持ち、差分があれば exit code 1 で終わる
- `check` は、構造の契約・つながりの欠け・見直しの義務の検査をまとめて実行し、設定の強さで失敗か報告かを決める

## 根拠

今の script と名前が 1 対 1 で対応するので、スキルの書き換えは名前の置き換えが中心になり、script を確かめるテストを対応するサブコマンドに当てられる。導入のはじめに初期の設定ファイルを用意する手段は script に無いので、`init` を加える。

据え置きの記録は、人の確認でも、読むだけの報告でもない。独立したサブコマンドにすれば、`verify` は人の確認だけを記録し、`fresh` は読むだけのままにできる。

`--json` をすべてのサブコマンドに持たせれば、どれが当たるかを読み手が決めずに済む。`index` と `model` の差分を exit code で返せば、CI の job が差分で失敗する。

## 棄却した代替案

### 報告と生成を動詞でまとめる

サブコマンドの数は減らず、打つ語が 1 つ増えるだけで、今の script との名前の対応も崩れる。

### `verify` にオプションを加えて、据え置きの記録を書く

`verify` は、端末からの人の確認だけを記録する。端末の判定と、記録した者の取り方が 2 通りになる。

### `fresh` にオプションを加えて、据え置きの記録を書く

読むだけのサブコマンドに書き込みが加わり、結果の形と exit code の決まりが 2 通りになる。

### `keep` を `dismiss` か `ack` と名付ける

`dismiss` は候補を消す動作に読めるが、記録があっても候補は一覧に残る。`ack` は略語で、何を認めたのかが名前に出ない。
