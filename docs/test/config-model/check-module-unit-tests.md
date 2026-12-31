---
id: "CASE-e0ef5324-2233-4399-9fde-3b0024465b60"
type: test_case
name: "check のモジュールの単体のテスト"
description: "既定の強さのもとで、生成した sara.toml の設定で sara-core の検証を呼んだ合否と、check の sara check の 8 つの契約の合否が、満たす集合・破る集合・warning だけを持つ集合で同じになることを単体のテストで確かめる"
resource: "src/check.rs"
status: stable
covers:
  - "TC-14b0f252-ea40-470e-9713-326b9a13d7d2"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-26T01:23:16+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:59+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:03+09:00"
---

# check のモジュールの単体のテスト

## 確かめること

`src/check.rs` の単体のテストは、既定の強さで `sara check` と `check` の合否が同じになることを確かめる。
[生成した sara.toml は model.yaml の場所・走査の範囲・検証の設定を持つ](generated-sara-toml-holds-model-scan-scope-and-validation.md)
の、`validation` の設定のもとで合否が揃うことと、強さの設定に依らず `strict_mode` が `true` であることを、次の入力で確かめる。

`sara check` の合否は、初期の設定から生成した sara.toml を sara-core の設定の読み取りで読み、その `strict_mode` で sara-core の検証を
呼んで取る。`check` の合否は、同じ走査の結果の指摘に、契約の既定の強さを当てて取る。

| 入力 | 結果 |
|---|---|
| 「`sara check`」の項目のどの契約も満たす集合 | どちらも合格になる |
| `duplicate_identifier`・`invalid_metadata`・`broken_reference`・`circular_reference`・`invalid_relationship` の 1 つだけを破る集合 5 つ | どちらも不合格になる。`strict_mode` を `false` に変えた設定でも不合格になる |
| `redundant_relationship`・`orphan_item`・`invalid_id` の 1 つだけを破り、warning だけを持つ集合 3 つ | どちらも不合格になる。`strict_mode` を `false` に変えた設定では合格になる |
| 「`sara check`」の 8 つの契約をすべて報告に下げた設定 | 生成した sara.toml が、強さの設定の無いものと同じ内容で、`strict_mode` が `true` になる。合否は比べない |

どの集合でも、読み飛ばしたファイルが無く、すべてのファイルが item になり、狙った契約の指摘だけが出ることも確かめる。sara-core の検証は
読み飛ばしを受け取らないので、読み飛ばしがあると、その合否を `sara check` の合否とみなせないためである。

集合は、単体のテストが共有するテスト用のモデルで読む。モデルは 1 つのプロセスで 1 度しか install できないので、生成した model.yaml は
使わない。読み込みのモジュールは自分でモデルを install するので、このテストは走査を直接呼ぶ。

## 範囲

この test_case が確かめるのは、合否が揃うことまでである。次のものは範囲の外とする。

- 読み飛ばしたファイルがある集合での合否。sara の CLI を実行しないので、確かめていない
- `model_schema` と `repositories.paths` の値と、ほかの設定を持たないこと。
  [モデルの生成のモジュールの単体のテスト](generate-module-unit-tests.md) が持つ
- `check` のほかの挙動。[check の受け入れテスト](../inspection/check-acceptance-tests.md) が持つ

テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
