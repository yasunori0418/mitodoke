---
id: "ADR-73874295-7484-4d92-b970-77b84b867cc3"
type: adr
name: "組み込みの型への追加は同じ id の項目に fields と allowed_targets だけを書き、mitodoke が取り出して組み込みの定義に重ねる"
description: "組み込みの型への追加は独自の定義の item_types に同じ id の項目で fields と allowed_targets だけを書き、ほかの属性は値が同じでも組み込みの定義の変更として拒み、mitodoke がこの項目を先に取り出して組み込みの定義に重ねる。"
section: model-config
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-69c1c6b2-bbb7-425b-8256-9f340d9ad36f"
  - "REQ-26df91d3-8166-4192-9b78-7b4b82c306c8"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
references:
  - "ADR-5fe4eb91-5de6-45ef-a7bb-ff64d0bfe408"
  - "ADR-e7f77675-7d60-4905-851b-7764754d3225"
  - "ADR-4588def6-00c5-49cc-a923-bdd2098c8aa4"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:24:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:07+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:11+09:00"
---
# 組み込みの型への追加は同じ id の項目に fields と allowed_targets だけを書き、mitodoke が取り出して組み込みの定義に重ねる

- ステータス: stable
- 日付: 2026-12-15
- 関連: [独自の型・relation・フィールドは、組み込みの型へのフィールドの追加を含めて追加だけを許し、組み込みの定義は変えさせない](custom-definitions-additive-only-including-fields-on-builtin-types.md), [組み込みの型に加えてよい relation を、張り先が独自の型だけの独自の relation に限る](builtin-types-gain-only-custom-relations-to-custom-types.md), [設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にする](config-notation-follows-embedded-sara-core.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

組み込みの型に独自のフィールドと、張り先が独自の型だけの独自の relation を加えてよいと決めている。独自の定義は sara の model.yaml と同じ書き方で書く。組み込みの型に加えるものをどこにどう書くかは決まっていなかった。sara-core の型の定義は `display_name`・`prefix`・`id_format` を必須にするので、加えるものだけを書いた項目は、sara の model.yaml の型の定義としては成り立たない。

## 決定

組み込みの型への追加は、独自の定義の `item_types` に組み込みの型と同じ `id` の項目を書き、加える `fields` と `allowed_targets` だけを持たせる。

- `display_name`・`prefix`・`id_format`・`parent_types` を書いた項目は、値が組み込みの定義と同じでも、組み込みの定義の変更として拒む
- この項目は sara の model.yaml の型の定義としては成り立たないので、mitodoke が先に取り出して組み込みの定義に重ね、残りを sara-core の書き方として読む
- 独自の型の項目は、sara の model.yaml の型の定義をそのまま書く

## 根拠

フィールドと relation の書き方は組み込みの型への追加でも独自の型でも同じなので、同じ `item_types` の下に書ける。組み込みの属性を書かせなければ、組み込みの定義が版で変わったときに設定が拒まれるようにならない。

## 棄却した代替案

### 独自の定義の外の別のキーに書く

フィールドの定義の書き方が同じなのに、書く場所が型の種類で分かれる。

### 組み込みの定義と同じ値の属性は受け付ける

組み込みの定義が版で変わったときに、設定が急に拒まれるようになる。
