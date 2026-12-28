---
id: "TC-03c93006-cbd9-4aee-a441-a21d9851f990"
type: test_condition
name: "new は section を持つ型の section、solution の stale_after、risk の quality_characteristic を省いた起票を拒み、持たない型ではそれらを省ける"
description: "new は section を持つ型の section、solution の stale_after、risk の quality_characteristic を省いた起票を拒み、持たない型ではそれらを省ける"
technique: decision_table
status: stable
mitigates:
  - "RISK-6dc9612e-725d-4531-91f8-e915194ea1dd"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:33+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:10+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:32+09:00"
---

# new は section を持つ型の section、solution の stale_after、risk の quality_characteristic を省いた起票を拒み、持たない型ではそれらを省ける

## 検証のテーマ

`new` が、`section` を持つ型で `--section` の無い起票、`solution` で `--stale-after` の無い起票、`risk` で
`--quality-characteristic` の無い起票を拒むことを確かめる。`section` を持たない型では `--section` を、`solution` の
ほかの型では `--stale-after` を、`risk` のほかの型では `--quality-characteristic` を省いても拒まないことも確かめる。モデルが必須にし、仮の値を持たない
ほかのフィールド（設定で加えた独自のフィールドを含む）のオプションが無い起票も拒むことを確かめる。規則は [new は section を持つ型の section、solution の stale_after、risk の quality_characteristic を省いた起票を拒む](../../requirements/new-requires-section-stale-after-quality-characteristic.md) が定める。

拾う失敗の向きは、[new が置き場所の不一致、設定に無い区分、description の無い起票を受け付ける](../../risks/new-accepts-wrong-location-or-missing-description.md) のうち、`section`・`stale_after`・`quality_characteristic` の無い起票を受け付ける
3 つの向きと、必須で仮の値を持たないほかのフィールドの無い起票を受け付ける向きである。

## テスト設計

規則は型の種類とオプションの有無の組み合わせで起票するか拒むかが決まるので、decision_table を選んだ。条件は
要件の 3 つの拒否の規則から取った。拒む規則は、1 つのオプションだけが欠けた起票にする。型の条件はその規則の型に合わせ、その型が必須にするほかの
オプションはあるとする。受け付ける規則は、その型が必須にしないオプションを無しにして、省いても拒まないことを
確かめる。`risk` は `section` も持つので、`risk` を受け付ける規則では `--section` もあるとした。条件「型が仮の値を持たない
ほかの必須のフィールドを持つ」は、設定で加えた独自の必須のフィールドを持つ型で Y にし、そのフィールドのオプションの有無で
拒むか受け付けるかを分ける。ほかの規則では N にする。
