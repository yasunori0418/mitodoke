---
id: "TC-ee39d592-f224-4e25-94f8-ee5540ad6076"
type: test_condition
name: "生成した model.yaml は、独自の型に必須の status と任意の stale_after のフィールドを持つ"
description: "生成した model.yaml は、独自の型に必須の status と任意の stale_after のフィールドを持つ"
status: stable
mitigates:
  - "RISK-a13b5a14-d002-403c-8aed-fd1409fd6350"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:45:44+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-18T21:39:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:32+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:20+09:00"
---
# 生成した model.yaml は、独自の型に必須の status と任意の stale_after のフィールドを持つ

## 検証のテーマ

生成した model.yaml が、独自の型のそれぞれに、必須の `status` と任意の `stale_after` のフィールドを持つことを確かめる。
[検査が独自の型に及ぶ範囲を、全型に働く契約と組み込みの型だけに働く契約に分ける](../../requirements/inspection-scope-for-custom-types.md) が、
この 2 つのフィールドを mitodoke が独自の型にも生成すると定める。

拾う失敗の向きは
[独自の型・relation・フィールドを設定に書けないか、契約と見直しの候補の伝播が独自の定義に及ぶ範囲を誤る](../../risks/custom-definitions-rejected-or-out-of-scope.md)
の、すべての型に働く契約を独自の型に働かせない向きである。フィールドが無ければ、`status` と `stale_after` を条件に持つ契約が
独自の型の item に働かない。

独自の型の定義がフィールドを持つとき、持たないとき、`fields` が null のとき、定義に YAML のタグが付いているときのどれでも
生成することを確かめる。組み込みの型の `status` と `stale_after` は、ここでは扱わない。`section` は
[生成した model.yaml は、型ごとの section に設定の値だけを許す](generated-model-section-values-follow-config.md) が確かめる。
