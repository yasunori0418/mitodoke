---
id: "ADR-bdaca244-e05d-40ba-b7dc-b0c996c7fedc"
type: adr
name: "設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて 9 つのキーを持ち、キーの名前を英語のスネークケースにする"
description: "mitodoke.yaml は設定の入力ごとにトップレベルのキーを 1 つ置き、キーの名前を英語のスネークケースにし、人の識別子を取るコマンドの human_id_command を含む 9 つのキーを持ち、独自の定義は custom の下に sara の model.yaml と同じ書き方で置く。"
section: model-config
status: deprecated
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
supersedes:
  - "ADR-85ffb167-c065-459e-8687-482a937ee58c"
references:
  - "ADR-4588def6-00c5-49cc-a923-bdd2098c8aa4"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:18:26+09:00"
---
# 設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて 9 つのキーを持ち、キーの名前を英語のスネークケースにする

> **廃止（2026-12-23）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 設定の入力 1 つにトップレベルのキーを 1 つ置き、キーの名前を英語のスネークケースにする → [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて英語のスネークケースで名付け、キーの一覧は設計が持つ](config-top-level-key-list-held-by-design.md)
> - 置くキーは 9 つ → 一覧を設計の item が持つ決定に変えて [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて英語のスネークケースで名付け、キーの一覧は設計が持つ](config-top-level-key-list-held-by-design.md)
> - `custom` の中は sara の model.yaml と同じ書き方で、`item_types` と `relations` を持つ → [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて英語のスネークケースで名付け、キーの一覧は設計が持つ](config-top-level-key-list-held-by-design.md)
> - あとから加える入力も、同じ規則でトップレベルのキーにする → [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて英語のスネークケースで名付け、キーの一覧は設計が持つ](config-top-level-key-list-held-by-design.md)

- ステータス: deprecated
- 日付: 2026-12-19
- 関連: [設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にする](config-notation-follows-embedded-sara-core.md), [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置き、キーの名前を英語のスネークケースにする](config-top-level-key-per-input-in-snake-case.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-18）で、人の識別子を取るコマンドのキーを加えると決め、確定。設定ファイルは入力 1 つにトップレベルのキーを 1 つ置き、キーの名前を英語のスネークケースにする ADR を書き直した

## 背景

設定ファイルを YAML の `mitodoke.yaml` にし、独自の定義を sara の model.yaml と同じ書き方で書くと決めている。設定の入力（型ごとの置き場所、テストの区分、section の値、言語、導出表、独自の定義、人の識別子を取るコマンドなど）をどのキーに置くかを決める必要があった。入力を使うサブコマンドは起票・検査・生成にまたがり、あとから入力が増える。

## 決定

設定ファイルは、設定の入力 1 つにトップレベルのキーを 1 つ置き、キーの名前を英語のスネークケースにする。

- 置くキーは `locations`・`test_categories`・`sections`・`term_languages`・`risk_matrix`・`custom`・`stale_after_days`・`propagating_relations`・`human_id_command` の 9 つ
- `custom` の中は sara の model.yaml と同じ書き方で、`item_types` と `relations` を持つ
- あとから加える入力も、同じ規則でトップレベルのキーにする

## 根拠

入力ごとにトップレベルのキーを置けば、入力を加えるときに置き場所を考えずに済む。起票・検査・生成のどれもが使う入力（置き場所の表など）を、特定のサブコマンドの下に置かずに済む。

## 棄却した代替案

### 入力を親のキー（`model:`・`inspection:` など）の下にまとめる

入力を加えるたびに、どの親に入れるかを決めることになる。置き場所の表のように起票・検査・生成のどれもが使う入力は、どの親にも収まらない。
