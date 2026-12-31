---
id: "CASE-2381a8ad-4f9e-45d3-9789-42916fb10be4"
type: test_case
name: "frontmatter の契約のモジュールの単体のテスト"
description: "frontmatter の形、宣言の無いキー、OKF のキーの形と値、OKF に重ねる制約の 4 つの契約が、item 1 つと型の定義と現在時刻から違反を決め、決めた文と並びで返すことを単体のテストで確かめる"
resource: "src/contract/frontmatter.rs"
status: stable
covers:
  - "TC-4b172d22-ab28-4310-8132-e794eaac2dd3"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T12:32:26+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:40+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:32+09:00"
---

# frontmatter の契約のモジュールの単体のテスト

## 確かめること

`src/contract/frontmatter.rs` の単体のテストは、`malformed_frontmatter`・`undeclared_frontmatter_key`・`invalid_okf_key`・
`okf_constraint_violation` の 4 つの契約の違反を作る関数を確かめる。
[check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない](check-fails-each-structural-contract-violation.md)
の、frontmatter の形、宣言の無い frontmatter のキー、OKF のキーの形と値、OKF に重ねる制約のクラスを、次の入力で確かめる。
違反の入力は、どれも 1 か所だけを誤らせた item で、4 つの契約のうち当たる契約の指摘が、決めた文で 1 つだけ出ることを見る。

| 入力 | 結果 |
|---|---|
| `generated` が数値、`verified` の要素が文字列か null、`generated` と `verified` の要素の `by` か `at` が文字列でない | `malformed_frontmatter` |
| 値が 1 つのフィールド（text・date・`item_ref`・enum）の値が文字列でない、リストのフィールドの値が文字列 1 つか、null か数値を含む列 | `malformed_frontmatter` |
| relation の値が数値、null を含む列、mapping。逆向きの名前の relation を含む | `malformed_frontmatter` |
| どの型も宣言していないキー（文字列でないキー、値が null のキー、値を書かないキーを含む）、ほかの型だけが宣言したフィールドと relation（requirement の `supersedes` と `covers` を含む） | `undeclared_frontmatter_key` |
| `generated.at` と `verified` の要素の `at` が、受け付けない書式、存在しない日時、現在時刻の 1 秒後。`verified` の要素の `by` が空の文字列 | `invalid_okf_key` |
| `stale_after` が数値、受け付けない書式、存在しない日時、solution でない型の空の文字列 | `invalid_okf_key` |
| `sources` がリストでない、要素が mapping でない、要素の `resource` が無いか null か数値、`last_modified` と `usage_window` の `from`・`to` が文字列でないか時刻として読めない | `invalid_okf_key` |
| `generated` とその `by`・`at`、`verified` の要素の `by`・`at` が、無いか null。`verified` が 1 つの mapping か文字列 | `okf_constraint_violation` |
| `generated.by` が空の文字列か、二重引用符・バックスラッシュ・LF・CR を含む | `okf_constraint_violation` |
| 宣言のある任意のキーの null、`description`、空のリスト、文字列 1 つと列の relation、張り先に宣言された relation の逆向きの名前、型が宣言していない `stale_after` | 違反が無い |
| 現在時刻と同じ時刻の `generated.at` と `verified` の `at`、`generated.at` より前の `verified` の `at`、小数の秒と `Z` を持つ時刻、二重引用符とバックスラッシュを含む `verified` の `by` | 違反が無い |
| 空の `resource`、mapping でない `usage_window`、現在時刻より後の `last_modified`、OKF のキーの中の定義に無いキー | 違反が無い |
| solution の空の `stale_after`、書式の合わない文字列を持つ独自の date と `item_ref` のフィールド | 違反が無い |
| 4 つの契約の違反を 2 つ以上ずつ持ち、`verified` を `generated` より前に書いた item | 契約の順に並び、契約の中は違反の種類の順、同じ種類の中は書かれた順に並ぶ |
| `deprecated` の item と、frontmatter を読めなかった item と、独自の型の item | 読めなかった item だけを調べず、契約ごとに渡した順で返す |

入力はテストのコードの中の文字列から作り、現在時刻を引数で渡す。型の定義は、初期の設定から組み立てたモデルに、値の種類
ごとのフィールドを持つ独自の型を 1 つ足したものを使う。モデルの install も、item のファイルの読み書きもしない。

## 範囲

この test_case が確かめるのは、読み込んだ item から違反の列を作るところまでである。次のものは範囲の外とする。

- 契約を働かせるかの判断、強さ、違反を結果の item にすること、exit code。[check の受け入れテスト](check-acceptance-tests.md) が持つ
- 必須のフィールドの型違いと、enum の一覧に無い値。読み飛ばしになり、この 4 つの契約に届かない
- 同じ test_condition のほかの項目のクラス
- 時刻の書式のクラスのすべて。[時刻のモジュールの単体のテスト](../foundation/time-module-unit-tests.md) が持つ

テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
