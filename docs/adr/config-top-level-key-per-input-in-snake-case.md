---
id: "ADR-85ffb167-c065-459e-8687-482a937ee58c"
type: adr
name: "設定ファイルは入力 1 つにトップレベルのキーを 1 つ置き、キーの名前を英語のスネークケースにする"
description: "mitodoke.yaml は設定の入力ごとにトップレベルのキーを 1 つ置き、キーの名前を英語のスネークケースにし、独自の定義は custom の下に sara の model.yaml と同じ書き方で置く。"
section: model-config
status: deprecated
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
references:
  - "ADR-4588def6-00c5-49cc-a923-bdd2098c8aa4"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:12+09:00"
---
# 設定ファイルは入力 1 つにトップレベルのキーを 1 つ置き、キーの名前を英語のスネークケースにする

> **廃止（2026-12-19）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 設定の入力 1 つにトップレベルのキーを 1 つ置き、キーの名前を英語のスネークケースにする → [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて 9 つのキーを持ち、キーの名前を英語のスネークケースにする](config-top-level-nine-keys-per-input-in-snake-case.md)
> - 置くキーは 8 つ → 人の識別子を取るコマンドの `human_id_command` を加えた 9 つに変えて [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて 9 つのキーを持ち、キーの名前を英語のスネークケースにする](config-top-level-nine-keys-per-input-in-snake-case.md)
> - `custom` の中は sara の model.yaml と同じ書き方で、`item_types` と `relations` を持つ → [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて 9 つのキーを持ち、キーの名前を英語のスネークケースにする](config-top-level-nine-keys-per-input-in-snake-case.md)
> - あとから加える入力も、同じ規則でトップレベルのキーにする → [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて 9 つのキーを持ち、キーの名前を英語のスネークケースにする](config-top-level-nine-keys-per-input-in-snake-case.md)

- ステータス: deprecated
- 日付: 2026-12-15
- 関連: [設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にする](config-notation-follows-embedded-sara-core.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

設定ファイルを YAML の `mitodoke.yaml` にし、独自の定義を sara の model.yaml と同じ書き方で書くと決めている。設定の入力（型ごとの置き場所、テストの区分、section の値、言語、導出表、独自の定義など）をどのキーに置くかは決まっていなかった。入力を使うサブコマンドは起票・検査・生成にまたがり、あとから入力が増える。

## 決定

設定ファイルは、設定の入力 1 つにトップレベルのキーを 1 つ置き、キーの名前を英語のスネークケースにする。

- 置くキーは `locations`・`test_categories`・`sections`・`term_languages`・`risk_matrix`・`custom`・`stale_after_days`・`propagating_relations` の 8 つ
- `custom` の中は sara の model.yaml と同じ書き方で、`item_types` と `relations` を持つ
- あとから加える入力も、同じ規則でトップレベルのキーにする

## 根拠

入力ごとにトップレベルのキーを置けば、入力を加えるときに置き場所を考えずに済む。起票・検査・生成のどれもが使う入力（置き場所の表など）を、特定のサブコマンドの下に置かずに済む。

## 棄却した代替案

### 入力を親のキー（`model:`・`inspection:` など）の下にまとめる

入力を加えるたびに、どの親に入れるかを決めることになる。置き場所の表のように起票・検査・生成のどれもが使う入力は、どの親にも収まらない。
