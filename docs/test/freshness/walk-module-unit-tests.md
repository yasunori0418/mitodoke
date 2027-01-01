---
id: "CASE-1ae33563-ab3c-4d4c-8dcb-0cc8835a30eb"
type: test_case
name: "対話の候補を計算するモジュールの単体のテスト"
description: "対話の候補を計算するモジュールが、確認の対象が自分か下流に残る solution を ID の順に根の候補とし、型ごとの確認の対象をファイル名のバイト順に並べることを単体のテストで確かめる"
resource: "src/walk.rs"
status: stable
covers:
  - "TC-fcb96894-b693-45db-a4bc-0f226c324c67"
  - "TC-923217bc-dbc8-402c-b575-3450375e29a2"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T11:04:54+09:00"
---

# 対話の候補を計算するモジュールの単体のテスト

## 確かめること

`src/walk.rs` の単体のテストは、item と、下流と上流の組の辺と、確認済みの item の ID から、対話の起点の候補を計算する処理を確かめる。

[verify は起点の型を solution・adr・ubiquitous_term から選ばせ、adr と用語はファイル名の順の一覧から選ばせる](verify-starts-from-root-type-and-lists-adr-and-term.md)
の根の候補と一覧の順と、
[verify の対話は確認済みの item を表示せず一覧からも外し、下に確認の対象が残るときだけ印を付けて枝の候補に出し、deprecated の item は出さない](verify-offers-unconfirmed-items-and-marks-confirmed.md)
の、確認済みの item と `deprecated` の item の規則を、次の入力で確かめる。

| 入力 | 結果 |
|---|---|
| ID の順と違う順で渡した `solution`。自分だけが対象のもの、2 段下の同じ item だけが対象のもの 2 つ、自分も下流も確認済みのもの、対象へ `deprecated` の item を経由してしか届かないもの、`deprecated` のもの。渡した item に無い ID を指す辺も加える | 初めの 3 つだけが ID の順に並び、確認済みのものだけが確認済みとされる |
| ファイル名のバイト順が、ID の順とも辞書の順とも違う `adr`。別のディレクトリにある同じ名前のファイル、確認済みのもの、`draft` と `deprecated` のもの、ほかの型の item を含む | その型の、確認済みでも `deprecated` でもない item が、ファイル名のバイト順に並ぶ。同じ名前のものはパスの順になる |
| item の無い型 | 一覧が空になる |

入力はテストのコードの中で組み立て、ファイルは読み書きしない。

## 範囲

確認済みかの判定と、たどる relation の選び方は [鮮度の契約のモジュールの単体のテスト](freshness-contract-module-unit-tests.md) と
[verify の受け入れテスト](verify-acceptance-tests.md) が、候補の表示と選ばせ方は [verify の受け入れテスト](verify-acceptance-tests.md) が持つ。

テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
