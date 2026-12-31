---
id: "CASE-69938ee4-e37b-40f2-b5ac-285349f67705"
type: test_case
name: "index のサブコマンドのモジュールの単体のテスト"
description: "index のサブコマンドが、置き場所の直下の item を型ごとの節と区分の見出しに分け、行に name と説明（無ければ本文の最初の段落）と adr の status と用語の別の言語の名前を書き、deprecated の item を末尾の節に置くことを、ステップごとの単体のテストで確かめる"
resource: "src/index.rs"
status: stable
covers:
  - "TC-901aacf2-a604-42eb-8a91-f8d54817f2fc"
  - "TC-664e7bad-607c-49f6-84a9-6c1172352062"
  - "TC-d01f7b5e-72fb-44e8-90ce-6df39f771d45"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T17:45:10+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:20:20+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:36+09:00"
---

# index のサブコマンドのモジュールの単体のテスト

## 確かめること

`src/index.rs` の単体のテストは、読み込んだ item から index.md の内容を組み立てるステップを、ファイルを読み書きせずに確かめる。
次の test_condition の、組み立てで区別できるクラスを確かめる。

- [index の見出しと節は型ごとの置き場所の表とテストの区分の一覧から導かれ、節は表の順に、節の中はファイル名順に並ぶ](index-sections-follow-location-and-category-tables.md)
- [index.md の行は name と説明（無ければ本文の最初の段落）と adr の status を出し、角括弧をエスケープし、用語には設定で選んだ言語の名前を添える](index-line-shows-name-description-and-adr-status.md)
- [index.md は deprecated の item を主題の節から外し、末尾の節にまとめる](index-deprecated-items-in-trailing-section.md)

| ステップ | 確かめる入力と結果 |
|---|---|
| 本文の最初の段落 | H1 の後の見出し・箇条書き・表・引用・HTML・字下げ・2 種のフェンスを飛ばし、段落の途中の空行・箇条書き・見出し・表・引用・フェンスで終わり、HTML の行と字下げの行はつなぐ。行末の空白を除き、ASCII の文字どうしの改行だけを空白にする。H1 の無い本文、散文の無い本文、空の本文では空になる。箇条書きは記号のあとに空白があるものだけにする |
| 行の説明 | `description` の改行を含む空白の連なりを空白 1 つに畳む。`description` が無いか空白だけなら本文の最初の段落を使い、どちらも無ければリンクだけにする |
| 行の名前と status | adr の行は説明が無くても status を添え、ほかの型には添えない。用語の行は設定の言語の順に空でない名前を添え、どれも無ければ name だけにする。リンク文字列の角括弧をエスケープする |
| 節 | `sections` の値の順に節を置いて item の無い節を出さず、risk は区分の一覧で節に分け、節を持たない型はファイル名のバイト列の順に並べる。区分の index.md は 2 つの見出しを常に持ち、deprecated の test_condition と test_case を 1 つの末尾の節にまとめる。主題が空なら末尾の節を題の直後に置き、本文が空なら題だけにする |
| 載せる item | 置き場所の直下にある、その置き場所の型の item だけを載せる |

## 範囲

ファイルの書き込み、`--check`、exit code は [index の受け入れテスト](index-acceptance-tests.md) が持つ。テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
