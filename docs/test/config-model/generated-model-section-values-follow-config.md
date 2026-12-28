---
id: "TC-bffe3b9b-5973-4e14-9082-2fba78d332b0"
type: test_condition
name: "生成した model.yaml は、型ごとの section に設定の値だけを許す"
description: "生成した model.yaml は、型ごとの section に設定の値だけを許す"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-689ed16a-0747-45cd-b949-0410efcc0a83"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:42+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:35+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:56:48+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:37:27+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:24:19+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:22+09:00"
---
# 生成した model.yaml は、型ごとの section に設定の値だけを許す

## 検証のテーマ

設定から生成した model.yaml が、型ごとの `section` に設定の値だけを許すことを確かめる。[model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる](../../requirements/model-and-sara-toml-generated-from-config.md) が、
設定ファイルは型ごとに `section` の値と見出しを持ち、生成する model.yaml はその型の `section` に設定の値
だけを許すと定める。

拾う失敗の向きは、[設定から生成した model.yaml と sara.toml が設定や組み込みの定義と食い違うか、--check が差分を見逃す](../../risks/generated-model-diverges-from-config.md)
のうち、生成した model.yaml が型ごとの `section` に設定と違う値を許す向きである。

## テスト設計

技法は `equivalence_partitioning` にした。許す値の導き方は型の種類で分かれ、種類ごとに 1 つの設定で確かめれば
足りるからである。因子は前記の要件の文面から取った。

- 設定が値を持つ組み込みの型と独自の型では、生成したモデルがその型に許す値が設定の値と一致し、設定に無い値を
  許さないことと、`section` が必須のフィールドであることを見る。同じ値を 2 つの型に持たせ、型ごとに別々に許されることも見る
- 設定が値を持たない型では、生成したモデルがその型に `section` のフィールドを持たないことを見る
- risk の値は区分の一覧から導く。区分の一覧との一致は
  [生成したモデルが risk の section に許す値は設定の区分の一覧と一致し、一覧に無い section の値を持つ risk は誤りとして報告される](section-values-follow-test-categories.md)
  が確かめるので、このクラスでは、型ごとの `section` に risk を書かない設定で、risk に許す値が区分の一覧だけに
  なることを見る。型ごとの `section` に risk を書いた設定は、不正な設定として拒まれる
