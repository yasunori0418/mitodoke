---
id: "ADR-7f129590-f719-42a9-b50e-8f94392dcfb8"
type: adr
name: "サブコマンドを init・new・gap・fresh・index・matrix・model・verify・export・check に分け、init は初期の設定ファイルを生成する"
description: "mitodoke の CLI のサブコマンドを、初期の設定ファイルを生成する init と、開発に使う script の名前から接頭辞を外した 9 つの、合わせて 10 個にし、すべてに --json を持たせ、index と model の --check は差分があれば exit code 1 で終える。"
section: commands
status: deprecated
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
supersedes:
  - "ADR-34e97b34-98a3-4e2a-a24b-c21bf86d05dd"
references:
  - "ADR-7bea8abc-2ccf-4010-9903-323e936e58f3"
  - "ADR-7bef3ffc-d2db-4da1-98d0-3678f57c3ea6"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T19:00:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:51+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:27:14+09:00"
---
# サブコマンドを init・new・gap・fresh・index・matrix・model・verify・export・check に分け、init は初期の設定ファイルを生成する

> **廃止（2027-01-02）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - サブコマンドを 10 個とし、`init` 以外は script の名前から接頭辞を外した名前で機能ごとに分ける → `keep` を加えた 11 個にする決定に変えて [サブコマンドを init・new・gap・fresh・index・matrix・model・verify・keep・export・check に分ける](subcommands-split-eleven-ways-adding-keep.md)
> - `init` は初期の設定ファイルを生成する → [サブコマンドを init・new・gap・fresh・index・matrix・model・verify・keep・export・check に分ける](subcommands-split-eleven-ways-adding-keep.md)
> - すべてのサブコマンドは `--json` を持つ → [サブコマンドを init・new・gap・fresh・index・matrix・model・verify・keep・export・check に分ける](subcommands-split-eleven-ways-adding-keep.md)
> - `index` と `model` の `--check` は、差分があれば exit code 1 で終わる → [サブコマンドを init・new・gap・fresh・index・matrix・model・verify・keep・export・check に分ける](subcommands-split-eleven-ways-adding-keep.md)
> - `check` は検査をまとめて実行し、設定の強さで失敗か報告かを決める → [サブコマンドを init・new・gap・fresh・index・matrix・model・verify・keep・export・check に分ける](subcommands-split-eleven-ways-adding-keep.md)

- ステータス: deprecated
- 日付: 2026-12-15
- 関連: [検査・起票・生成を、別の実行ファイルに分けず 1 つの CLI のサブコマンドとして持つ](subcommands-held-inside-one-cli.md), [サブコマンドを new・gap・fresh・index・matrix・model・verify・export・check に分ける](subcommands-split-by-function.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定。サブコマンドを init・new・gap・fresh・index・matrix・model・verify・export・check に分けるの ADR を書き直した

## 背景

mitodoke の開発では、起票・つながりの欠けの報告・再確認待ちの報告・index.md の生成・対応表の生成を、別々の script で行っている。CLI は script の機能に加えて、設定からの model.yaml の生成、人の確認の記録、item の一覧の JSON の出力、検査をまとめて実行する機能を持つ。サブコマンドを 10 個に分けると決めたとき、`init` は初期の設定ファイルとディレクトリを生成するとしていたが、`init` が作るものは初期の設定ファイルだけになった。

## 決定

サブコマンドは `mitodoke init`・`new`・`gap`・`fresh`・`index`・`matrix`・`model`・`verify`・`export`・`check` の 10 個とする。`init` 以外は今の script の名前から `sara-` などを外した名前で、機能ごとに分ける。

- `init` は、初期の設定ファイルを生成する
- すべてのサブコマンドは `--json` を持つ
- `index` と `model` は、生成した結果とコミットされたファイルの差分を確かめる `--check` を持ち、差分があれば exit code 1 で終わる
- `check` は、構造の契約・つながりの欠け・見直しの義務の検査をまとめて実行し、設定の強さで失敗か報告かを決める

## 根拠

今の script と名前が 1 対 1 で対応するので、スキルの書き換えは名前の置き換えが中心になり、script を確かめるテストを対応するサブコマンドに当てられる。動詞でまとめても、サブコマンドの数は減らず、打つ語が 1 つ増えるだけである。導入のはじめに初期の設定ファイルを用意する手段は script に無いので、`init` を 1 つ加える。`--json` をすべてのサブコマンドに持たせれば、どれが当たるかを読み手が決めずに済む。`index` と `model` の差分を exit code で返せば、CI の job が差分で失敗する。

## 棄却した代替案

### 報告と生成を動詞でまとめる

サブコマンドの数は減らず、打つ語が 1 つ増えるだけで、今の script との名前の対応も崩れる。
