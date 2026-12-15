---
id: "CASE-1e33e02e-e1c6-4f50-b347-219df749dd9e"
type: test_case
name: "読み込みを 1 つにまとめるモジュールの単体のテスト"
description: "読み込みを 1 つにまとめるモジュールが、読み飛ばし・モデルを読めないこと・モデルの install の失敗・sara check の項目の違反を区別して返し、deprecated の文書を有効な item にしないことを単体のテストで確かめる"
resource: "src/load.rs"
status: stable
covers:
  - "TC-a3456052-3173-473f-9f7d-f731d3e820e1"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-15T02:11:03+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-13T00:42:55+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:17:38+09:00"
---

# 読み込みを 1 つにまとめるモジュールの単体のテスト

## 確かめること

`src/load.rs` の単体のテストは、読み込みを 1 つにまとめるモジュールが返す読み込みの結果の分類を確かめる。
[ファイルの読み飛ばしとモデルを読めないことは強さの設定に依らず読み込みの前提として扱われ、sara check の項目の違反は gap・fresh・verify を止め、欠けたグラフのまま検査も書き込みも進まない](unreadable-input-stops-processing.md)
の条件のうち、読み込みの結果で区別できるものを、原因ごとに別のテストで確かめる。

| 入力 | 読み込みの結果 |
|---|---|
| sara-core が読み飛ばしたファイルがある | 読み込みの結果が読み飛ばしを持ち、読み飛ばしの契約名は `unreadable_file` になる |
| sara-core が item として返したが、frontmatter の層が読めない文書がある | 文書の列にその文書を frontmatter 無しで残し、読み飛ばしにも加える |
| モデルのファイルを読めない | モデルのファイルを読めないことを表す誤りを返す |
| モデルのファイルは読めたが、内容をモデルとして解釈できない | 内容をモデルとして解釈できないことを表す誤りを返し、ファイルを読めないことと区別する |
| 同じプロセスで 2 度目の install をする | install の失敗を表す誤りを返し、モデルを読めないことと区別する |
| 参照先の無い relation か、接続漏れがある | 読み込みの結果が `sara check` の項目の指摘を持つ |
| `status` が `deprecated` の文書がある | その文書を有効な item にしない。`draft` の文書と `status` の無い文書は有効な item にする |

fixture はテストのコードの中の文字列から一時ディレクトリに書き出す。成功する読み込みのテストは、単体のテスト用の
モデルを 1 度だけ install してから、install のあとの部分を呼ぶ。

## 範囲

この test_case が確かめるのは、読み込みの結果の分類までである。サブコマンドと exit code を条件にする規則は、
サブコマンドを作る epic の受け入れテストが持つ。テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
