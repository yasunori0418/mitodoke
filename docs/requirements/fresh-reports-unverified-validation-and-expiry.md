---
id: "REQ-f27d4510-f215-403e-beda-b39fa824e368"
type: requirement
name: "fresh は、人の確認の無い high の risk・solution・use_case、期限切れ、期限の間隔の超過を報告する"
description: "mitodoke fresh は人の確認の無い有効な high の risk と solution と use_case、stale_after の期限切れ、stale_after の間隔の超過を見直しの義務として報告する。"
section: inspection
status: stable
derives_from:
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:00:25+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:42:17+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:18:47+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:51+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:06+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:18+09:00"
---
# fresh は、人の確認の無い high の risk・solution・use_case、期限切れ、期限の間隔の超過を報告する

## 仕様

`mitodoke fresh` は、見直しの義務として次を報告する。

- 人の確認の無い、`level` が high の有効な `risk` を報告する
- 人の確認の無い有効な `solution` と `use_case` を報告する。[人の確認](../ubiquitous-language/human-verification.md)は、`by` が `human:` で始まり、`at` が `generated.at` 以降の `verified` の要素とする
- `stale_after` が現在時刻より前の有効な item を、[期限切れ](../ubiquitous-language/expired.md)として報告する
- 日数 N の間隔を設定した型の有効な item のうち、`stale_after` が「起点 + N 日」より先のものを報告する。起点は `generated.at` 以降の最新の `human:` の `verified` の時刻で、無ければ `generated.at` とする。間隔を設定していない型は検査しない
- 設定ファイルは、型ごとの `stale_after` の間隔（日数）を持つ。`mitodoke init` が作る設定ファイルは、`solution` の間隔を 90 日にする。間隔は 1 以上の整数にし、モデルに無い型の間隔と、1 未満か整数でない間隔を持つ設定は、不正な設定として拒む
- `stale_after` を持たない item は、期限切れと間隔の超過のどちらでも検査しない
- `fresh` は、有効な item が判定に使う `generated.at`・`verified[].at`・`stale_after` を時刻として読めないとき、`generated` が無いとき、`verified` がリストでないときは、処理を始めずに exit code 2 で終わる。`check` は同じ入力を構造の契約の違反として報告する
- 「有効な」は、`status` が `deprecated` でないことを指し、`draft` を含む

## 出典

根拠の決定は次の ADR が持つ。

- [level が high の risk と、有効な solution と use_case に人の verified を求める](../adr/human-verified-required-for-high-risk-and-upper-layers.md)
- [solution に stale_after を必須にし、期限までの間隔を 90 日以内にする](../adr/solution-requires-stale-after-within-interval.md)
- [init が作る設定ファイルは、solution の stale_after の間隔を 90 日にする](../adr/init-sets-solution-interval-to-90-days.md)
- [stale_after を持たない item は、期限切れと間隔の超過のどちらでも検査しない](../adr/items-without-stale-after-skip-expiry-checks.md)
- [fresh は、有効な item の判定に使う時刻を読めないとき、処理を始めずに終える](../adr/fresh-stops-when-judgement-timestamps-unreadable.md)
- [省けるキーの空の値は省いたときと同じに扱い、言語の値と間隔の日数の規則に反する設定を拒む](../adr/empty-optional-keys-and-value-rules-for-languages-and-intervals.md)
