---
id: "CASE-8280aadd-8c99-4390-8272-a4122be824d4"
type: test_case
name: "辺の契約のモジュールの単体のテスト"
description: "supersedes の先と、test_case の covers と follows の 2 つの契約が、item の列と辺から違反を決め、決めた文と並びで返すことを単体のテストで確かめる"
resource: "src/contract/link.rs"
status: stable
covers:
  - "TC-4b172d22-ab28-4310-8132-e794eaac2dd3"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-26T00:42:26+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:53+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:44+09:00"
---

# 辺の契約のモジュールの単体のテスト

## 確かめること

`src/contract/link.rs` の単体のテストは、`supersedes_non_deprecated_adr` と `test_case_without_covers_or_follows` の 2 つの契約の違反を
作る関数を確かめる。
[check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない](check-fails-each-structural-contract-violation.md)
の、`supersedes` の先と、test_case の `covers` と `follows` のクラスを、次の入力で確かめる。

| 入力 | 結果 |
|---|---|
| `status` が `stable`・`draft`・`deprecated` の ADR を先に持つ `supersedes` の辺。張る側の ADR は `stable` と `deprecated` | 先が `deprecated` でないものだけが `supersedes_non_deprecated_adr` になる。違反は張る側の ADR に付き、文が先の ID と `status` を持つ |
| どの ADR からも `supersedes` で指されない `deprecated` の ADR | 違反が無い |
| 先の item が無いか、先か張る側が ADR でない `supersedes` の辺 | 違反が無い |
| `deprecated` でない ADR 2 つを先に持つ ADR | 指摘が先の ID の順に並ぶ |
| `covers` と `follows` の、両方・片方だけ・どちらも無い test_case。文書に書いた relation だけがあって辺が無いもの（先の item が無い）と、辺だけがあって文書の relation が無いもの（反対の側に書いた） | どちらの書き方でも、無い relation だけが `test_case_without_covers_or_follows` になり、`covers`、`follows` の順に並ぶ |
| 別の item が張った辺か、test_case を先に持つ辺と、ほかの relation だけを持つ test_case | `covers` と `follows` の両方が無い違反になる |
| 2 つの契約の違反を持つ、`deprecated` を含む ADR と test_case、frontmatter を読めなかった ADR と test_case、独自の型の item | 読めなかった item と独自の型の item だけを調べず、契約の順、渡した文書の順で返す |

入力はテストのコードの中の文字列と、ID の組の列から作る。モデルの install も、item のファイルの読み書きもしない。

## 範囲

この test_case が確かめるのは、読み込んだ item と辺の列から違反の列を作るところまでである。次のものは範囲の外とする。

- ドキュメントグラフから辺を読み、反対の側に `superseded_by`・`is_covered_by`・`is_followed_by` で書いた辺の向きを揃えること。
  `src/sara.rs` の単体のテストが持つ
- 契約を働かせるかの判断、強さ、違反を結果の item にすること、exit code。[check の受け入れテスト](check-acceptance-tests.md) が持つ
- 壊れた参照と不正な relation の指摘。「`sara check`」の項目の契約が持つ
- 同じ test_condition のほかの項目のクラス

テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
