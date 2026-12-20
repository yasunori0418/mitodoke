---
id: "REQ-69e3ce56-c0ac-4f84-8c08-072bbaf494e8"
type: requirement
name: "new は section を持つ型の section、solution の stale_after、risk の quality_characteristic を省いた起票を拒む"
description: "new は section を持つ型で section の無い起票、solution で stale_after の無い起票、risk で quality_characteristic の無い起票を拒む。"
section: commands
status: stable
derives_from:
  - "UC-7575b60a-c45b-4d2c-9c88-3cf68a884a35"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:17+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:21:22+09:00"
---
# new は section を持つ型の section、solution の stale_after、risk の quality_characteristic を省いた起票を拒む

## 仕様

- `new` は、`section` を持つ型の起票で `--section` が無ければ、起票を拒む
- `solution` の起票で `--stale-after` が無ければ、起票を拒む
- `risk` の起票で `--quality-characteristic` が無ければ、起票を拒む
- `section` を持たない型では `--section` を、`solution` のほかの型では `--stale-after` を、`risk` のほかの型では
  `--quality-characteristic` を省いても、起票を拒まない
- 上の 3 つのほかにも、モデルが必須にし、仮の値を持たないフィールド（設定で加えた独自のフィールドを含む）のオプションが無ければ、起票を拒む

## 出典

根拠の決定は次の ADR が持つ。

- [index.md の節は 6 つの型で item の section から生成する](../adr/index-sections-in-six-types.md)
- [solution に stale_after を必須にし、期限までの間隔を 90 日以内にする](../adr/solution-requires-stale-after-within-interval.md)
- [risk に ISO/IEC 25010:2023 の品質特性を 1 つ必須で持たせる](../adr/risk-quality-characteristic.md)
- [new は必須で仮の値を持たないフィールドを省いた起票を、1 つの規則で拒む](../adr/new-rejects-omitted-required-fields-without-placeholder.md)
