---
id: "CASE-00699ded-88d9-483c-81f2-27eff2f0cf40"
type: test_case
name: "対の JSON の契約のモジュールの単体のテスト"
description: "テスト設計の対の JSON の契約が、test_condition の列と読んだ JSON の列から 5 つの違反を決め、文書か JSON のファイルを対象に、決めた文と並びで返すことを単体のテストで確かめる"
resource: "src/contract/test_design.rs"
status: stable
covers:
  - "TC-4b172d22-ab28-4310-8132-e794eaac2dd3"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-26T01:09:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:34+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:26+09:00"
---

# 対の JSON の契約のモジュールの単体のテスト

## 確かめること

`src/contract/test_design.rs` の単体のテストは、`inconsistent_test_design_json` の違反を作る関数を確かめる。
[check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない](check-fails-each-structural-contract-violation.md)
の、テスト設計の対の JSON のクラスを、次の入力で確かめる。

| 入力 | 結果 |
|---|---|
| `technique` が同じ test_condition と JSON の組、`technique` も JSON も持たない test_condition | 違反が無い |
| ファイル名が UTF-8 でない test_condition と、同じ slug の JSON の組 | 違反が無い |
| `technique` を持ち、JSON の無い test_condition | 文書の違反になり、文が JSON の名前と `technique` を持つ |
| `technique` を持たない test_condition と JSON の組、`technique` の違う組、Schema に合わない JSON との組 | 文書の違反になり、文がその理由を持つ |
| Schema に合わず、`technique` も違うか、test_condition が `technique` を持たない組 | 当たる 2 つの違反が、対の違反、Schema の違反の順に並ぶ |
| Schema に合わず、`technique` が文字列でない JSON と、`technique` を持つ test_condition の組 | `technique` を比べず、Schema の違反だけになる |
| JSON として読めないファイル。同じ slug の test_condition が、`technique` を持つもの・持たないもの・無いもの | 読めない違反だけになる。test_condition があれば文書、無ければ JSON のファイルの違反になる |
| 同じ slug の item が、別のディレクトリの test_condition と、同じディレクトリの test_case だけの JSON | JSON のファイルの違反になる。Schema にも合わなければ、その違反も続く |
| frontmatter を読めなかった test_condition。隣に JSON があるものと無いもの | 違反が無い。隣の JSON も、test_condition の無い JSON に数えない |
| 文書の違反 2 つと、ファイルの違反 1 つ | 渡した文書の順に並び、ファイルの違反が続く。ファイルの違反どうしはパスの順に並ぶ |

入力はテストのコードの中の文字列と、手で組み立てた読み取りの結果から作る。モデルの install も、ファイルの読み書きもしない。

## 範囲

この test_case が確かめるのは、読み込んだ item と読んだ JSON の列から違反の列を作るところまでである。次のものは範囲の外とする。

- JSON を探すディレクトリと、どの JSON を Schema に合わないとするか。[対の JSON を読むモジュールの単体のテスト](test-design-module-unit-tests.md) が持つ
- 契約を働かせるかの判断、強さ、違反を結果の item にすること、exit code。[check の受け入れテスト](check-acceptance-tests.md) が持つ
- 同じ test_condition のほかの項目のクラス

テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
