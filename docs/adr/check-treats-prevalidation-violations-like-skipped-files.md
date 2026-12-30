---
id: "ADR-0dfa408f-376b-4c04-932a-fa542bc3c01e"
type: adr
name: "check は、検証の前段の違反があるグラフを、読み飛ばしたファイルがあるときと同じ範囲の契約で検査する"
description: "check は、ID の重複か必須のフィールドの空の値があるグラフでは、その違反と item 1 つで判定できる契約の指摘だけを出し、ほかの契約は働かせずに、その契約の名前を結果の情報に記録する。"
section: inspection
status: deprecated
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
references:
  - "ADR-180c342c-e984-4599-9917-8e81cf7a9979"
  - "ADR-8d1fd57d-979d-44ed-8a95-d0203dee0359"
  - "ADR-c5b0d324-1077-4401-a881-482b82222147"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:04+09:00"
---
# check は、検証の前段の違反があるグラフを、読み飛ばしたファイルがあるときと同じ範囲の契約で検査する

> **廃止（2026-12-30）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 前段の違反と、item 1 つで判定できる契約の指摘を出す → [check は、検証の前段の違反があるグラフで、読み飛ばしたファイルがあるときと同じ契約だけを働かせる](prevalidation-violations-limit-check-like-skipped-files.md)
> - item 1 つで判定できる契約は、読み飛ばしたファイルがあるときの 7 項目と同じである → 数を書かずに同じ範囲とする決定に変えて [check は、検証の前段の違反があるグラフで、読み飛ばしたファイルがあるときと同じ契約だけを働かせる](prevalidation-violations-limit-check-like-skipped-files.md)
> - ほかの契約は働かせず、その名前を記録する → [check は、検証の前段の違反があるグラフで、読み飛ばしたファイルがあるときと同じ契約だけを働かせる](prevalidation-violations-limit-check-like-skipped-files.md)
> - 前段の 2 つの契約の強さは設定で変えられる → [check は、検証の前段の違反があるグラフで、読み飛ばしたファイルがあるときと同じ契約だけを働かせる](prevalidation-violations-limit-check-like-skipped-files.md)

- ステータス: deprecated
- 日付: 2026-12-25
- 関連: [check は、読み飛ばしたファイルがあるとき、item 1 つで判定できる契約だけを働かせる](check-runs-only-single-item-contracts-when-files-skipped.md), [構造の契約の sara check の項目に違反するグラフでは、gap・fresh・verify が処理を始めずに終える](sara-check-violations-stop-gap-fresh-and-verify.md), [sara の検証の種類ごとに契約名を割り当て、kind とコードを契約名から導く](contract-name-per-sara-validation-kind.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

sara-core の検証は 2 段になっている。前段は、ID の重複（`duplicate_identifier`）と、必須のフィールドの空の値
（`invalid_metadata`）を見る。前段に違反が 1 件でもあると、sara-core はグラフを作らず、壊れた参照・循環・接続漏れなどを見る
後段へ進まない。

`check` は、この違反を強さの設定に従って item にする。このとき、グラフが要る契約をどうするかは決まっていなかった。

## 決定

検証の前段の違反があるグラフでは、`check` は、前段の違反と、item 1 つで判定できる契約の指摘を出す。

- item 1 つで判定できる契約は、読み飛ばしたファイルがあるときに働かせる 7 項目と同じである
- ほかの契約は働かせず、働かせなかった契約の名前を、読み飛ばしたファイルがあるときと同じ所に記録する
- 前段の 2 つの契約の強さは、ほかの契約と同じく設定で変えられる

## 根拠

後段を見ていないグラフは、読み飛ばしで欠けたグラフと同じく、ほかの item が要る契約を正しく判定できない。2 つの場合を
同じ範囲にすれば、欠けたグラフで働かせる契約の規則が 1 つで済む。

前段の 2 つの契約を報告に下げた設定では、ほかの item が要る契約が働かないまま、`check` が exit code 0 で終わりうる。気づく
手段は、結果の情報の記録と、報告の指摘だけになる。これを承知のうえで、前段の違反の強さも設定で変えられるままにする。

## 棄却した代替案

### 検証せずに組み立てたグラフで、すべての契約を働かせる

ID が重複したグラフでは、片方の文書の辺が欠けるので、偽の指摘が出る。sara-core の後段は見ないままなので、壊れた参照だけが
出ない半端な結果になる。

### 前段の違反を、常に失敗にする

構造の契約の違反を強さの設定に従って item で報告するという要件と ADR を、直すことになる。
