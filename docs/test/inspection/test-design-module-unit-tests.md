---
id: "CASE-2874ae79-ca4a-4c28-a7b2-9397254b2c07"
type: test_case
name: "対の JSON を読むモジュールの単体のテスト"
description: "テスト設計の対の JSON を決めたディレクトリの直下だけで探し、6 つの技法の型に読み、JSON として読めないことと Schema に合わないことを区別して返すことを単体のテストで確かめる"
resource: "src/test_design.rs"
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
    at: "2026-12-28T17:47:43+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:33+09:00"
---

# 対の JSON を読むモジュールの単体のテスト

## 確かめること

`src/test_design.rs` の単体のテストは、対の JSON の中身を型に読む関数と、対の JSON を探して読む関数を確かめる。
[check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない](check-fails-each-structural-contract-violation.md)
の、テスト設計の対の JSON のクラスのうち、JSON として読めないファイル、Schema に合わない JSON、Schema には合うが受け付けない
JSON と、探すディレクトリを、次の入力で確かめる。

| 入力 | 結果 |
|---|---|
| 6 つの技法の正しい JSON、`guard` の無い遷移、空の `when`、空の条件の名前、選択肢のすべての値 | 読める。6 つの技法の JSON は `technique` の値を返す |
| 配列で書いた要素のオブジェクト（要素の 11 の構造体のそれぞれ）、キーの欠け、宣言の無いキー、空の名前、空の列、数値でない `min`、`guard` の null、一覧に無い選択肢の値、対応で書いた選択肢の値（`{"Y": null}`）、1 の `strength` | Schema に合わない誤りになり、`technique` の値を持つ |
| 同じキーが 2 回ある JSON（構造体のキーと、`when` の中のキー）、`2.0` の `strength` | Schema に合わない誤りになり、`technique` の値を持つ |
| 配列で書いた全体、`technique` の無いオブジェクト、文字列でない `technique` | Schema に合わない誤りになり、`technique` の値を持たない |
| 6 つの技法のどれでもない `technique` | Schema に合わない誤りになり、その値を持つ |
| 2 行目に誤りがあり、後ろに空行が続く JSON | 誤りの文が 2 行目を指す |
| 空の中身、途中で切れた JSON、2 つ続けて書いた JSON、UTF-8 でない中身 | JSON として読めない誤りになる |
| 区分のディレクトリの直下、区分の外の test_condition の隣、test_condition の無いサブディレクトリ、requirement の隣に置いた JSON と、名前の合わない JSON。区分の 1 つはディレクトリが無い | 区分の直下と test_condition の隣の JSON だけを、1 つにつき 1 度、パスの順に返す |
| 区分のディレクトリの場所にある通常のファイル | そのパスを持つ読み取りの誤りになる |

中身の入力はテストのコードの中の文字列から作り、リポジトリの対の JSON は読まない。探して読む関数のテストだけが、一時ディレクトリに
ファイルを書く。

## 範囲

この test_case が確かめるのは、対の JSON を探して型に読むところまでである。次のものは範囲の外とする。

- test_condition との対と、違反の対象と文。[対の JSON の契約のモジュールの単体のテスト](test-design-contract-module-unit-tests.md) が持つ
- 対の JSON のファイルを読めない失敗と、読み取りの失敗の exit code。[check の受け入れテスト](check-acceptance-tests.md) が持つ
- 同じ test_condition のほかの項目のクラス

テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
