---
id: "TC-14b0f252-ea40-470e-9713-326b9a13d7d2"
type: test_condition
name: "生成した sara.toml は model.yaml の場所・走査の範囲・検証の設定を持つ"
description: "生成した sara.toml は model.yaml の場所・走査の範囲・検証の設定を持つ"
status: stable
mitigates:
  - "RISK-689ed16a-0747-45cd-b949-0410efcc0a83"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T07:00:09+09:00"
---

# 生成した sara.toml は model.yaml の場所・走査の範囲・検証の設定を持つ

## 検証のテーマ

`model` が設定から生成した sara.toml が、
[model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる](../../requirements/model-and-sara-toml-generated-from-config.md)
の定める次の 3 つだけを持つことを確かめる。

- `model_schema` が、同じ設定から生成した model.yaml を指す
- `repositories.paths` が、走査の範囲と一致する。走査の範囲は
  [item の置き場所は、設定に持つ型ごとの置き場所と一致しなければならない](../../requirements/type-locations-in-config.md)
  のとおり、設定が持つ型ごとの置き場所のすべてを含む最も深いディレクトリ 1 つである
- `validation` の設定のもとで、`sara check` の合否が `check` の構造の契約「`sara check`」の合否と同じになる

拾う失敗の向きは
[設定から生成した model.yaml と sara.toml が設定や組み込みの定義と食い違うか、--check が差分を見逃す](../../risks/generated-model-diverges-from-config.md)
の、生成した sara.toml の 3 つの設定が、生成した model.yaml、走査の範囲、`check` の構造の契約「`sara check`」と
食い違う向きである。3 つの設定は、どれも生成物を設定と要件に照らす同じ確かめ方になる。型ごとの置き場所の
並び方の違い（共通の親が置き場所の 1 つと一致する設定と、どの置き場所とも違うディレクトリになる設定）は、
test_case を起こすときの入力の違いとして扱う。

`technique` は付けない。3 つの設定は、どれも設定ファイルから 1 つの期待に決まり、因子の表から展開する形ではない。
