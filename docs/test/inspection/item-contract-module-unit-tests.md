---
id: "CASE-79204d04-8d2f-45bb-841d-5b209df9adbd"
type: test_case
name: "item 単体の契約のモジュールの単体のテスト"
description: "ID の置き場所、risk の level の導出、型と置き場所の一致の 3 つの契約が、item 1 つと設定と型の定義から違反を決め、決めた文と並びで返すことを単体のテストで確かめる"
resource: "src/contract/item.rs"
status: stable
covers:
  - "TC-4b172d22-ab28-4310-8132-e794eaac2dd3"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-26T00:28:02+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:48+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:39+09:00"
---

# item 単体の契約のモジュールの単体のテスト

## 確かめること

`src/contract/item.rs` の単体のテストは、`misplaced_id`・`mismatched_risk_level`・`misplaced_item` の 3 つの契約の違反を作る
関数を確かめる。
[check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない](check-fails-each-structural-contract-violation.md)
の、ID の置き場所、risk の `level` の導出、型と置き場所の一致のクラスを、次の入力で確かめる。

| 入力 | 結果 |
|---|---|
| H1、本文、コードスパン、コードブロック、リンク文字列、リンク先のパス、`id` と relation と `item_ref` のほかのキーの値、キーの名前、YAML のコメントに書いたフル ID。前後に英数字が続くものを含む | `misplaced_id` |
| 書いてよい値と、コメントか本文の両方に書いたフル ID。`item_ref` のフィールドを宣言していない型の、同じ名前のキーに書いたフル ID | `misplaced_id` |
| `id`（引用符付きのキーを含む）、文字列 1 つと列の relation、逆向きの名前の relation、型が受け付けない relation、`item_ref` とそのリストのフィールドに書いたフル ID | 違反が無い |
| 独自の型の接頭辞のフル ID と省略形。UUIDv4、UUIDv7、区切りが `-` でない UUID の形 | `misplaced_id` |
| 接頭辞の末尾が、別の型の接頭辞と同じになるフル ID | 最も長いもの 1 つだけの `misplaced_id` |
| version か variant の桁が型の ID の形と違う ID、大文字の 16 進を持つ ID、桁の足りない ID、モデルに無い接頭辞の ID、連番の ID の形の型の接頭辞を持つ ID | 違反が無い |
| 本文、`id`・relation・`item_ref` の値、コメントに書いた 8 文字の省略形。後ろに 16 進でない文字が続くものを含む | `misplaced_id` |
| 前に英数字か `-` が続くか、後ろに 16 進の文字（大文字を含む）か `-` が続く省略形、大文字の 16 進を持つ省略形、7 桁の省略形 | 違反が無い |
| 2 つのフル ID と 2 つの省略形を持ち、同じ ID を 2 回以上書いた item | ID ごとに指摘が 1 つになり、フル ID、省略形の順に、それぞれ ID の順に並ぶ |
| 既定の導出表で、`likelihood` と `impact` と `level` の値の 27 通りの組 | 表と違う `level` だけが `mismatched_risk_level` になり、文が導いた値と軸の値を持つ |
| 軸を 1 つ加えて順を入れ替えた設定の導出表 | 設定の表で判定し、文の軸が表の軸の順に並ぶ |
| 加えた軸の値が無いか null の risk | 軸の値が無いことだけが `mismatched_risk_level` になり、`level` を比べない |
| risk でない型の、導出表と合わない `level` | 違反が無い |
| 置き場所を持つ型と、test_condition と test_case の item。直下、サブディレクトリ、別の型の置き場所、一覧に無い区分、`docs/test` の外 | 直下のほかは `misplaced_item` |
| 置き場所を設定に持たない独自の型の item。別の型の置き場所と `docs/test` の、直下とその下、どの置き場所でもないディレクトリ | 別の型の置き場所と `docs/test` の下だけが `misplaced_item` |
| 3 つの契約の違反を持つ `deprecated` の risk 2 つと、frontmatter を読めなかった risk | 読めなかった item だけを調べず、契約の順、渡した文書の順で返す |

入力はテストのコードの中の文字列から作る。設定とモデルは、初期の設定から組み立てたものを使い、モデルには独自の型の定義を足す。
モデルの install も、item のファイルの読み書きもしない。

## 範囲

この test_case が確かめるのは、読み込んだ item から違反の列を作るところまでである。次のものは範囲の外とする。

- 契約を働かせるかの判断、強さ、違反を結果の item にすること、exit code。[check の受け入れテスト](check-acceptance-tests.md) が持つ
- 組み込みの採点の軸か `level` の値の欠けと、一覧に無い値。読み飛ばしになり、この 3 つの契約に届かない
- 導出表の検証と、既定の表を選ぶこと。[設定のモジュールの単体のテスト](../foundation/config-module-unit-tests.md) が持つ
- 同じ test_condition のほかの項目のクラス
- item でないファイルに書いた ID。契約は、読み込んだ item だけを受ける

テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
