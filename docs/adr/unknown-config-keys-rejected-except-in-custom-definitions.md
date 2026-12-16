---
id: "ADR-95e53e2e-cfdb-49db-be14-a67590f55df7"
type: adr
name: "mitodoke が定めていないキーを持つ設定を不正な設定として拒み、独自の定義の中は sara-core の読み方に従う"
description: "トップレベルと、mitodoke が形を定めるキーの中に、mitodoke が定めていないキーを持つ設定を不正な設定として exit code 2 で拒み、独自の定義の中は組み込む sara-core の読み方に従う。"
section: model-config
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-26df91d3-8166-4192-9b78-7b4b82c306c8"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
references:
  - "ADR-4588def6-00c5-49cc-a923-bdd2098c8aa4"
  - "ADR-de680290-f34d-4283-8f47-6cd21ed8b73e"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:57+09:00"
---
# mitodoke が定めていないキーを持つ設定を不正な設定として拒み、独自の定義の中は sara-core の読み方に従う

- ステータス: stable
- 日付: 2026-12-15
- 関連: [設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にする](config-notation-follows-embedded-sara-core.md), [不正な設定と組み込みの定義を変える設定は、設定を読むサブコマンドが処理を始める前に exit 2 で拒む](invalid-config-rejected-before-processing.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

不正な設定は、設定を読むサブコマンドが処理を始める前に exit code 2 で拒むと決めている。何が不正な設定に当たるかは入力を定める要件が決めるが、mitodoke が定めていないキーの扱いはどこにも書かれていなかった。独自の定義の書き方の正本は、組み込む sara-core が model.yaml として受け付ける書き方で、sara-core は知らないキーを捨てる。

## 決定

mitodoke が定めていないキーを持つ設定は、不正な設定として exit code 2 で拒む。

- 範囲は、トップレベルと、mitodoke が形を定めるキーの中
- 独自の定義（`custom`）の中は sara-core の読み方に従い、sara-core が捨てるキーを誤りにしない
- mitodoke がまだ読まない入力のキーも、読む処理を加えるまでは定めていないキーとして拒む

## 根拠

綴りを誤ったキーを拒めば、書いた値が読まれないまま検査や生成が進むことを防げる。独自の定義の中は、書き方の正本を sara-core にした決定に揃える。

## 棄却した代替案

### 知らないキーを無視する

綴りを誤ったキーが読まれないまま、利用者が気づかない。

### 独自の定義の中も拒む

書き方の正本を組み込む sara-core が受け付ける書き方にした決定と食い違う。
