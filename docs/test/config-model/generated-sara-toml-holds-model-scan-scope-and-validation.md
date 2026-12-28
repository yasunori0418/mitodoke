---
id: "TC-14b0f252-ea40-470e-9713-326b9a13d7d2"
type: test_condition
name: "生成した sara.toml は model.yaml の場所・走査の範囲・検証の設定を持つ"
description: "生成した sara.toml は model.yaml の場所・走査の範囲・検証の設定を持つ"
status: stable
mitigates:
  - "RISK-689ed16a-0747-45cd-b949-0410efcc0a83"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:59+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:41:40+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:21:48+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:18+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:56:41+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:34:59+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:34+09:00"
---

# 生成した sara.toml は model.yaml の場所・走査の範囲・検証の設定を持つ

## 検証のテーマ

`model` が設定から生成した sara.toml が、
[model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる](../../requirements/model-and-sara-toml-generated-from-config.md)
の定める次の 3 つだけを持つことを確かめる。

- `model_schema` が、同じ設定から生成した model.yaml を指す
- `repositories.paths` が、走査の範囲と一致する。走査の範囲は
  [item の置き場所は、設定に持つ型ごとの置き場所と一致しなければならない](../../requirements/type-locations-in-config.md)
  のとおり、設定が持つ型ごとの置き場所とテストの置き場所 `docs/test/` のすべてを含む最も深いディレクトリ 1 つである
- `validation` の設定のもとで、`check` の検査の強さが既定のとき、`sara check` の合否が `check` の構造の契約「`sara check`」の合否と同じになる

これら 3 つ以外の設定を持たないことも確かめる。

拾う失敗の向きは
[設定から生成した model.yaml と sara.toml が設定や組み込みの定義と食い違うか、--check が差分を見逃す](../../risks/generated-model-diverges-from-config.md)
の、生成した sara.toml の 3 つの設定が、生成した model.yaml、走査の範囲、`check` の構造の契約「`sara check`」と
食い違う向きと、これら 3 つ以外の設定を持つ向きである。

確かめ方は 2 通りある。`model_schema`・`repositories.paths` と、これら 3 つ以外の設定の有無は、生成物を設定と
要件に照らして確かめる。`validation` の設定は、読む文書の集合ごとに、`sara check` と既定の強さの `check` の合否を比べて
確かめる。比べるのは `check` のモジュールの単体のテストで行い、sara の CLI は実行しない。生成した sara.toml を sara-core の設定の
読み取りで読み、その `strict_mode` で sara-core の検証を呼んだ合否を `sara check` の合否とする。この検証は読み飛ばしを
受け取らないので、どの集合にも読み飛ばしたファイルが無いことも確かめる。強さの設定で強さを変えたときの合否は比べない。

次の違いは、test_case を起こすときの入力の違いとして扱う。

- 型ごとの置き場所の並び方: 共通の親が置き場所の 1 つと一致する設定、どの置き場所とも違うディレクトリになる
  設定、名前の先頭が同じ兄弟のディレクトリを含む設定、共通の親がリポジトリのルートになる設定
- 検査の強さの設定: 強さの設定が無い設定と、構造の契約「`sara check`」の 8 つの契約をすべて報告に
  下げた設定。どちらでも、生成した
  `strict_mode` が `true` であることを確かめる。報告に下げた設定では、合否を比べない
- `validation` の設定のもとで読む文書の集合: 構造の契約「`sara check`」を満たす集合、破る集合、warning だけを
  持つ集合。どの集合でも、期待は `sara check` と既定の強さの `check` の合否が同じになることである

`technique` は付けない。照らして確かめるものは設定ファイルから 1 つの期待に決まり、合否を比べるものは期待が
合否の一致の 1 つである。どちらも因子の表から展開する形ではない。
