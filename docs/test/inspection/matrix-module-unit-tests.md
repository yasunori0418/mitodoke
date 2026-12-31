---
id: "CASE-79c654f4-1b0c-406c-8b5a-125971b1b736"
type: test_case
name: "サブコマンド matrix のモジュールの単体のテスト"
description: "matrix のモジュールが、有効な test_case を設定の除外・一覧の資産・一覧に無い資産のどれか 1 つに 1 回ずつ載せ、covers と mitigates の辺の先の有効な item だけを ID の順に並べ、重複した資産をすべて誤りにすることを単体のテストで確かめる"
resource: "src/matrix.rs"
status: stable
covers:
  - "TC-a94158c4-dc6b-4163-be29-db3657ccf745"
  - "TC-d9c1e287-0c25-4e74-9bcb-539287790ff2"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:51:10+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:23+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:40+09:00"
---

# サブコマンド matrix のモジュールの単体のテスト

## 確かめること

`src/matrix.rs` の単体のテストは、読み込んだ item と辺、除外を当てる前の一覧、設定の除外から対応表を作る関数と、一覧の重複を誤りに
する関数を確かめる。次の test_condition のうち、表への載せ方と重複の判定で決まるものを確かめる。

- [matrix は、外していない資産と有効な test_case を対応の有無に依らず決まった一覧に出し、有効な test_condition と risk だけをつないで、決まった並びで --json と text に出す](matrix-lists-active-links-and-unmatched-assets-and-cases.md)
- [テスト資産の一覧はすべての出どころを合わせて外した資産を除いた 1 つの一覧になり、同じ資産識別子が 2 か所以上の出どころから出れば失敗になる](inventory-merges-sources-and-fails-on-duplicates.md) の、`matrix` が重複を誤りにする規則

| 観点 | 確かめる入力と結果 |
|---|---|
| 行の中身 | 資産の行が一覧の種別とテスト名を出た順のまま持ち、空のテスト名も残す。test_case・test_condition・risk は、ID と name と、設定ファイルのあるディレクトリからの相対パスを持つ |
| 載せる場所と並び | 有効な test_case を、除外、一覧の資産、一覧に無い資産の順に見て 1 か所だけに載せる。test_case の無い資産は空の列を持ち、同じ資産を指す 2 本は ID の順に並ぶ。一覧に無い資産の除外も載り、除外は設定に書いた順でなく資産識別子の順に並ぶ。一覧に無い資産を指す test_case は、`resource` が空の文字列のものも含めて ID の順に並ぶ。資産識別子をパスとして解釈しない |
| 有効な item と型 | `deprecated` の test_case・test_condition・risk と、型の違う先と、読み込んだ item に無い先を載せない。ほかの型の item が張った `covers` をたどらない |
| 同じ ID の文書 | 同じ ID の test_case と test_condition をどちらもパスの順に載せ、同じ ID の test_case は同じ `covers` の先を持つ |
| 重複 | 2 か所以上の出どころから出た資産のすべてが、一覧の順に 1 つの誤りに入り、それぞれの文がすべての出どころを名指す。重複が無ければ一覧をそのまま返す |

入力はテストのコードの中で組み立て、ファイルは読み書きしない。

## 範囲

この test_case が確かめるのは、対応表の値か重複の誤りを返すところまでである。次のものは範囲の外とする。

- 設定と item と一覧を読む順と、どこで止まるか。`matrix` の受け入れテストが持つ
- 文書に書いた辺から、どちらの側に書いても同じ向きの組を引くこと。`matrix` の受け入れテストが持つ
- エンベロープと text 出力の形。[outturn のモジュールの単体のテスト](../foundation/outturn-module-unit-tests.md) が持つ
- 重複の誤りの共通コードと文。[サブコマンドに共通の部分のモジュールの単体のテスト](../foundation/cli-module-unit-tests.md) が持つ

テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
