---
id: "ADR-eec351ff-63ad-4ba8-9e80-1f23c1eaa3f3"
type: adr
name: "検査の強さは、契約名を単位に設定する"
description: "検査の強さを設定で変える単位を契約名とし、設定に書く名前を check の item の kind と同じにして、設定が変えるのを check の強さだけにする。"
section: inspection
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
references:
  - "ADR-c5b0d324-1077-4401-a881-482b82222147"
  - "ADR-3ec80a6d-cc67-41da-91b9-07a4125816fc"
  - "ADR-8ecff574-4751-4b2d-a008-1899bc17a096"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:28+09:00"
---
# 検査の強さは、契約名を単位に設定する

- ステータス: stable
- 日付: 2026-12-25
- 関連: [sara の検証の種類ごとに契約名を割り当て、kind とコードを契約名から導く](contract-name-per-sara-validation-kind.md), [一覧に無い資産の除外と、test_case を持つ資産の除外は、構造の契約の 1:1 の項目の違反として数える](exclusion-mismatches-counted-under-one-to-one.md), [つながりの欠けの契約名には、欠けを調べる型か品質特性の名前を入れる](connection-contracts-named-with-type-names.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

どの検査の強さも設定で変えられると決めている。設定で変えるときに、何を 1 つの単位にするかは決まっていなかった。

`check` の指摘は、`--json` の `kind` に契約名を持つ。構造の契約の「`sara check`」の項目は指摘の種類ごとに 8 つの契約名を
持ち、つながりの欠けは節ごとに契約名を持つ。要件の列挙の項目と契約名は、1 対 1 にならない。

## 決定

検査の強さは、契約名を単位に設定する。

- 設定に書く名前は、`check` の item の `kind` と同じ契約名にする
- 構造の契約の「`sara check`」の項目は、8 つの契約名のそれぞれで強さを変えられる
- 設定が変えるのは、`check` の強さだけである。`index` と `model` の `--check` が同じ契約名の item を出すときも、差分は
  常に失敗のままにする

## 根拠

設定に書く名前が `kind` と同じなら、利用者は結果に出た名前をそのまま設定に書ける。項目の名前と `kind` の対応表も要らない。

1 つの項目の中で強さが分かれるのは「`sara check`」だけになる。接続漏れだけを報告に下げるような設定ができる。

強さの設定が働くのは `check` だけと、要件が決めている。`index` と `model` の `--check` は、同じ契約名を使っていても、この
設定に従わない。

## 棄却した代替案

### 要件の列挙の項目を単位にする

「`sara check`」の 8 種類を 1 つの名前で設定する案。接続漏れだけを報告に下げる設定ができず、項目の名前と `kind` の
対応表が要る。

### 違反の種類ごとに契約名を分けて、それを単位にする

対の JSON を 5 つに分けるように、1 つの項目の違反の種類ごとに契約名を置く案。契約名が 30 前後に増える。1 つの項目の中で
強さを分けられることになり、[一覧に無い資産の除外と、test_case を持つ資産の除外は、構造の契約の 1:1 の項目の違反として数える](exclusion-mismatches-counted-under-one-to-one.md) が、1 つの項目の中で強さを 2 つに分けることを
棄却の理由にした考え方と合わない。
