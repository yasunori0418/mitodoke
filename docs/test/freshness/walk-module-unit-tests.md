---
id: "CASE-1ae33563-ab3c-4d4c-8dcb-0cc8835a30eb"
type: test_case
name: "対話の候補を計算するモジュールの単体のテスト"
description: "対話の候補を計算するモジュールが、確認の対象が自分か下流に残る solution を ID の順に根の候補とし、型ごとの確認の対象をファイル名のバイト順に並べ、枝の 1 段の候補と、枝の確認の対象と、最も長い経路で決まるその順を計算することを単体のテストで確かめる"
resource: "src/walk.rs"
status: stable
covers:
  - "TC-fcb96894-b693-45db-a4bc-0f226c324c67"
  - "TC-46170d68-29a0-4aeb-9d34-b3b6097d09fe"
  - "TC-93c915de-0db0-4496-b9cc-59217054a27a"
  - "TC-923217bc-dbc8-402c-b575-3450375e29a2"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T13:15:26+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:30+09:00"
---

# 対話の候補を計算するモジュールの単体のテスト

## 確かめること

`src/walk.rs` の単体のテストは、item と、下流と上流の組の辺と、確認済みの item の ID から、対話の起点と枝の候補と、枝の確認の対象とその順を計算する処理を確かめる。

[verify は起点の型を solution・adr・ubiquitous_term から選ばせ、adr と用語はファイル名の順の一覧から選ばせる](verify-starts-from-root-type-and-lists-adr-and-term.md)
の根の候補と一覧の順と、
[verify の対話は、選んだ枝の item を上流から順に表示する](verify-walk-shows-branch-upstream-first.md)
の順と、
[verify の確認の対象は根から選んだ item までの経路と下流のすべてで、再確認待ちの判定と同じ relation をたどり、deprecated の item を経由してしか届かない item を外す](verify-walk-targets-path-and-downstream.md)
の範囲と、
[verify の対話は確認済みの item を表示せず一覧からも外し、下に確認の対象が残るときだけ印を付けて枝の候補に出し、deprecated の item は出さない](verify-offers-unconfirmed-items-and-marks-confirmed.md)
の、確認済みの item と `deprecated` の item の規則を、次の入力で確かめる。

| 入力 | 結果 |
|---|---|
| ID の順と違う順で渡した `solution`。自分だけが対象のもの、2 段下の同じ item だけが対象のもの 2 つ、自分も下流も確認済みのもの、対象へ `deprecated` の item を経由してしか届かないもの、`deprecated` のもの。渡した item に無い ID を指す辺も加える | 初めの 3 つだけが ID の順に並び、確認済みのものだけが確認済みとされる |
| 直接の下流に、確認済みで下流に対象が残るもの、対象のもの、下流も含めて確認済みのもの、`deprecated` のものを持つ item。2 つの親を持つ item も加える | 初めの 2 つだけが ID の順に候補になり、確認済みのものだけが確認済みとされる。2 つの親を持つ item は、どちらの親の候補にもなる。下流の無い item の候補は空になる |
| 根から 1 段と 3 段の経路で届く item を含む枝。間の item がどれも対象のものと、どれも確認済みのもの | 1 段で初めて届く層でなく、3 段の層に並ぶ。確認済みの item は出ないが、層には数える。同じ層の中は ID の順になる |
| 同じ層に 2 本ずつ並び、上の層の ID の順と、その子の ID の順が逆になる枝 | 子の層も、子の ID の順になる |
| 長さの等しい 2 つの経路で届く item を含む枝 | 1 度だけ出る |
| 同じグラフで、根・途中の item・子の無い item で決めた経路と、途中を経ない経路 | 経路の item と決めた item の下流だけが出る。経路の item のほかの子は、対象にも層にも入らない |
| `deprecated` の item だけを経由して届く item と、有効な item も経由して届く item | 後のものだけが出る |
| ファイル名のバイト順が、ID の順とも辞書の順とも違う `adr`。別のディレクトリにある同じ名前のファイル、確認済みのもの、`draft` と `deprecated` のもの、ほかの型の item を含む | その型の、確認済みでも `deprecated` でもない item が、ファイル名のバイト順に並ぶ。同じ名前のものはパスの順になる |
| item の無い型 | 一覧が空になる |

入力はテストのコードの中で組み立て、ファイルは読み書きしない。

## 範囲

確認済みかの判定と、その判定に使う relation は [鮮度の契約のモジュールの単体のテスト](freshness-contract-module-unit-tests.md) と
[verify の受け入れテスト](verify-acceptance-tests.md) が、候補の表示と選ばせ方は [verify の受け入れテスト](verify-acceptance-tests.md) が持つ。

テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
