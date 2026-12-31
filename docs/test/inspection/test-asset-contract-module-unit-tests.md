---
id: "CASE-fcf7105c-6bff-490f-8585-444abcaa8c4d"
type: test_case
name: "テスト資産の契約のモジュールの単体のテスト"
description: "test_case とテスト資産の 1:1 と、テスト資産の重複の 2 つの契約が、item の列と除外を当てる前の一覧と設定の除外から違反を決め、資産・文書・設定ファイルを対象に、決めた文と並びで返すことを単体のテストで確かめる"
resource: "src/contract/test_asset.rs"
status: stable
covers:
  - "TC-4f89961d-6b72-4b95-b1bc-f9a97ca840f6"
  - "TC-d9c1e287-0c25-4e74-9bcb-539287790ff2"
  - "TC-4b172d22-ab28-4310-8132-e794eaac2dd3"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T21:18:14+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:48+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:09+09:00"
---

# テスト資産の契約のモジュールの単体のテスト

## 確かめること

`src/contract/test_asset.rs` の単体のテストは、`test_asset_not_one_to_one` と `duplicate_test_asset` の 2 つの契約の違反を作る関数を
確かめる。次の test_condition のクラスと規則のうち、2 つの契約の判定で決まるものを確かめる。

- [外した資産を除くすべてのテスト資産は resource で自身を指す test_case をちょうど 1 本持ち、matrix の対応表に載る](test-case-and-asset-one-to-one.md)
- [テスト資産の一覧はすべての出どころを合わせて外した資産を除いた 1 つの一覧になり、同じ資産識別子が 2 か所以上の出どころから出れば失敗になる](inventory-merges-sources-and-fails-on-duplicates.md)
- [check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない](check-fails-each-structural-contract-violation.md)

| 入力 | 結果 |
|---|---|
| 有効な test_case がちょうど 1 本指す資産（`deprecated` の test_case も指すものを含む）、どの test_case も指さないか `deprecated` の test_case だけが指す外した資産、`deprecated` の test_case か test_case でない item だけが指す一覧に無い資産、資産も test_case も 0 件 | 違反が無い |
| どの item も指さない資産、`deprecated` の test_case だけが指す資産、test_case でない item だけが指す資産 | 資産ごとの違反になる |
| 一覧の `a` に対して `./a` を指す有効な test_case | 一覧に無い `resource` として、その文書の違反になる |
| 同じ資産を指す有効な test_case 3 本と `deprecated` の test_case 1 本 | 有効な 3 本のそれぞれの文書の違反になり、文がほかの有効な test_case を ID の順に名指す |
| 一覧に無い資産の除外 2 つと、有効な test_case が指す資産の除外 2 つを交ぜて書いた設定 | 設定ファイルの違反になり、一覧に無い資産、test_case を持つ資産の順に、それぞれ除外を書いた順で並ぶ。文が資産識別子と、test_case を持つ資産ではその ID を名指す |
| 一覧に無く、有効な test_case 2 本が指し、設定で外した資産 | 当たる違反がすべて出る。文書ごとに 2 つ、設定ファイルに 2 つになる |
| コマンドとファイルから出た資産、2 つのファイルから出て設定で外した資産、1 つの出どころの中に複数のテストを持つ資産 | 前の 2 つだけが重複になり、文が出どころを読んだ順に名指す。重複は 1:1 の違反のあとに並ぶ |
| 資産の違反 | 結果の item にすると、対象が資産識別子の値になる |

入力はテストのコードの中の文字列と、手で組み立てた一覧から作る。列挙のコマンドの実行も、一覧のファイルの読み取りもしない。

## 範囲

この test_case が確かめるのは、読み込んだ item と一覧と除外から違反の列を作るところまでである。次のものは範囲の外とする。

- 出どころを読んで一覧を作ることと、一覧の誤り。[テスト資産の一覧のモジュールの単体のテスト](inventory-module-unit-tests.md) が持つ
- 契約を働かせるかの判断、強さ、item の並び、exit code。[check の受け入れテスト](check-acceptance-tests.md) が持つ
- 除外の設定の検証。[設定のモジュールの単体のテスト](../foundation/config-module-unit-tests.md) が持つ
- `matrix` の対応表に載ることと、`matrix` での重複の扱い
- 3 つ目の test_condition のほかの項目のクラス

テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
