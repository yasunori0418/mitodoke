---
id: "ADR-c50f58f4-a521-4784-b220-3f7a5648bc17"
type: adr
name: "検査の強さは、設定のキー inspection_strengths に契約名から failure か report への対応で書く"
description: "検査の強さの設定をトップレベルのキー inspection_strengths に契約名から failure か report への対応で書き、強さを設定できる検査の名前でないものと 2 つの綴りのほかの値を不正な設定として拒む。"
section: model-config
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
references:
  - "ADR-eec351ff-63ad-4ba8-9e80-1f23c1eaa3f3"
  - "ADR-df8a7f64-2b0e-44a0-8f89-b07065fdb1b2"
  - "ADR-95e53e2e-cfdb-49db-be14-a67590f55df7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:30+09:00"
---
# 検査の強さは、設定のキー inspection_strengths に契約名から failure か report への対応で書く

- ステータス: stable
- 日付: 2026-12-25
- 関連: [検査の強さは、契約名を単位に設定する](inspection-strength-set-per-contract-name.md), [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて英語のスネークケースで名付け、キーの一覧は設計が持つ](config-top-level-key-list-held-by-design.md), [mitodoke が定めていないキーを持つ設定を不正な設定として拒み、独自の定義の中は sara-core の読み方に従う](unknown-config-keys-rejected-except-in-custom-definitions.md), [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](scan-skips-fail-check-and-block-graph-commands.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

設定の入力 1 つにトップレベルのキーを 1 つ置き、名前を英語のスネークケースにすると決めている。検査の強さは契約名を
単位に設定する。キーの名前と、値の形と、強さの綴りは決まっていなかった。

## 決定

- キーは `inspection_strengths` にし、値は契約名から強さへの対応にする。強さの綴りは `failure` と `report` の 2 つにする
- 書いていない契約は、既定の強さになる。既定と同じ強さを書いてもよい
- キーを省いたときと空の対応は、同じに扱う
- 次の設定は、不正な設定として exit code 2 で拒む
  - 強さを設定できる検査の名前でないもの。読み飛ばしの契約名 `unreadable_file` と、まだ実装していない検査の名前を含む
  - 同じ名前の重なり
  - 2 つの綴りのほかの値
- 検査を無効にする値は置かない

## 根拠

契約名から強さへの対応なら、1 つの検査の強さを 1 行で読める。綴りは、製品の用語の「失敗」と「報告」に当たる語にした。

知らない名前を拒めば、綴りを誤った名前の強さが、何も知らせずに既定のままになることを防げる。まだ実装していない検査の名前を
拒むのは、まだ読まない入力のキーを拒む扱いに揃えたものである。`unreadable_file` を拒むのは、読み飛ばしを強さの設定の
対象にしないと決めているためである。

## 棄却した代替案

### 失敗にする名前の列と、報告にする名前の列の 2 つを持つ

同じ名前を両方の列に書いた設定を拒む規則が増え、1 つの検査の強さを 1 行で読めない。

### 強さの綴りを error と warning にする

製品の用語は「失敗」と「報告」である。`--json` の `errors` と `warnings` は、別の意味で使っている。
