---
id: "ADR-df8a7f64-2b0e-44a0-8f89-b07065fdb1b2"
type: adr
name: "設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて英語のスネークケースで名付け、キーの一覧は設計が持つ"
description: "mitodoke.yaml は設定の入力ごとにトップレベルのキーを 1 つ置き、キーの名前を英語のスネークケースにし、独自の定義は custom の下に sara の model.yaml と同じ書き方で置く。どのキーを持つかの一覧は設計の item が持つ。"
section: model-config
status: stable
sources:
  - id: "issue-217"
    resource: "https://github.com/yasunori0418/mitodoke/issues/217"
    title: "epic: 検査を実装する — check・gap・matrix、テスト資産の一覧、検査の強さ"
justifies:
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
supersedes:
  - "ADR-bdaca244-e05d-40ba-b7dc-b0c996c7fedc"
references:
  - "ADR-0d1bff6d-f08a-42e8-bdc7-b38b80da1cb1"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-23T23:39:40+09:00"
---
# 設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて英語のスネークケースで名付け、キーの一覧は設計が持つ

- ステータス: stable
- 日付: 2026-12-23
- 関連: [設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にし、mitodoke が不正と定めた書き方だけを除く](config-notation-from-embedded-sara-core-except-rejected.md), GitHub Issue #217
- 起点: issue #217 の計画の grilling（2026-12-23）で確定。設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて 9 つのキーを持ち、キーの名前を英語のスネークケースにする ADR を書き直した

## 背景

設定ファイルを YAML の `mitodoke.yaml` にし、独自の定義を sara の model.yaml と同じ書き方で書くと決めている。設定の入力を
どのキーに置くかを決める必要がある。入力を使うサブコマンドは起票・検査・生成にまたがり、あとから入力が増える。

キーの名前と形と拒む規則は、[設定ファイルのキーと読み込みの検証](../design/config-file-keys-and-validation.md) が表で持つ。

## 決定

設定ファイルは、設定の入力 1 つにトップレベルのキーを 1 つ置き、キーの名前を英語のスネークケースにする。

- あとから加える入力も、同じ規則でトップレベルのキーにする
- `custom` の中は sara の model.yaml と同じ書き方で、`item_types` と `relations` を持つ
- どのキーを持つかの一覧は、[設定ファイルのキーと読み込みの検証](../design/config-file-keys-and-validation.md) が持つ。この規則に従って
  キーを加えるときは、設計の表に行を足す

## 根拠

入力ごとにトップレベルのキーを置けば、入力を加えるときに置き場所を考えずに済む。起票・検査・生成のどれもが使う入力
（置き場所の表など）を、特定のサブコマンドの下に置かずに済む。

一覧を設計に任せれば、規則に従ってキーを加えるだけの変更で、この決定を書き直さずに済む。

## 棄却した代替案

### 持つキーを ADR に列挙する

対象外の品質特性の宣言を加えた 10 個を列挙しても、検査の強さなどの入力を加えるときに、もう一度置き換えになる。

### 入力を親のキー（`model:`・`inspection:` など）の下にまとめる

入力を加えるたびに、どの親に入れるかを決めることになる。置き場所の表のように起票・検査・生成のどれもが使う入力は、
どの親にも収まらない。
