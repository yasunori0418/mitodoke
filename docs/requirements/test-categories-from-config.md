---
id: "REQ-9ab110e1-6a93-4c21-b5c3-d9023a77d5c1"
type: requirement
name: "テストの区分は設定で決め、置き場所・risk の section・index の見出しを導く"
description: "テストの区分は製品の概念で、中身は設定の 1 つの一覧で決め、テスト条件とテストケースの置き場所・risk の section の値・index の見出しをその一覧から導く。"
section: model-config
status: stable
derives_from:
  - "UC-a81ec7f7-0fb1-4ada-ae7c-0a20cdc0b074"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:57:38+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:41:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:35+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:57:59+09:00"
---
# テストの区分は設定で決め、置き場所・risk の section・index の見出しを導く

## 仕様

テストの区分は製品の概念で、中身は設定ファイルの 1 つの一覧で決める。

- test_condition と test_case の item は、一覧にある区分の `docs/test/<区分>/` に置く
- risk の `section` の値にも、テストの区分を使う
- test_condition と test_case のディレクトリ、risk の `section` の値、区分ごとの index の見出しは、
  すべて同じ一覧から導く
- risk の index.md は、item を `section` の値ごとの節に分ける。節の見出しは区分の名前にし、節は区分の一覧に
  書いた順に並べる。区分の index.md の題も区分の名前にする

区分の一覧は必須で、一覧を持たない設定も、空の一覧と同じく不正な設定として exit code 2 で拒む。
区分の一覧は、次の 3 つを満たさなければならない。破る設定は、不正な設定として exit code 2 で拒む。

- 空でない
- 同じ値を 2 回持たない
- どの値も `docs/test/` の下のディレクトリの名前 1 つとして使える（パスの区切り・`.`・`..` を含まない）

一覧に無い `section` を持つ risk は、設定の誤りでなく、読み飛ばしとして扱う。
[読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](../adr/scan-skips-fail-check-and-block-graph-commands.md)
のとおり、`check` は専用のコードの failed の item で報告して exit code 1 で終わり、ドキュメントグラフを読む
ほかのサブコマンドは exit code 2 で終わる。

## 出典

根拠の決定は次の ADR が持つ。

- [テストの区分を製品の概念にし、中身は設定で決める](../adr/test-categories-configured-per-product.md)
- [区分の一覧は空でなく重複せず、どの値もディレクトリの名前 1 つとして使えるものに限る](../adr/test-category-list-shape-validated.md)
- [risk の節はテストの区分と同じ語彙にする](../adr/risk-sections-follow-test-categories.md)
- [区分の一覧を必須にし、一覧の無い設定を空の一覧と同じく拒む](../adr/test-category-list-required.md)
