---
id: "ADR-f8925b11-6e08-4781-917d-b2c04ea41381"
type: adr
name: "matrix はテスト資産の重複を、入力の誤りとして exit 2 で終える"
description: "同じ資産識別子が 2 か所以上の出どころから出たとき、matrix は入力の誤りとして exit 2 で終える。check では構造の契約の違反のままにする。"
section: commands
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
origin: "issue #160 の grilling（2026-12-04）で確定"
justifies:
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:56:24+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:53:20+09:00"
---
# matrix はテスト資産の重複を、入力の誤りとして exit 2 で終える

- ステータス: stable
- 日付: 2026-12-04
- 関連: [exit code の 0・1・2 の意味と 1 を返す場合を、すべてのサブコマンドに共通の 1 つの規則にする](exit-codes-shared-by-all-subcommands.md), [テスト資産の重複は資産識別子を鍵に出どころの間だけで判定し、1 つの出どころの中の同じ資産識別子は受け付ける](inventory-duplicates-judged-across-sources-by-asset-id.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

同じ資産識別子が 2 か所以上の出どころから出たときは、失敗にする。`check` では、構造の契約の項目
「テスト資産の重複」の違反として、exit code 1 で報告する。

`matrix` もテスト資産の一覧を読んで対応表を作る。exit code の全体の規則で、`matrix` は 1 を返さない。
`matrix` がテスト資産の重複に出会ったときの exit code は決めていなかった。

## 決定

同じ資産識別子が 2 か所以上の出どころから出たとき、`matrix` は入力の誤りとして exit code 2 で終える。
`check` では、構造の契約の違反（1）のままにする。

## 根拠

重複は失敗にすると決めているので、`matrix` も重複を受け付けずに止める。`matrix` は全体の規則で 1 を
返さないので、止める終わり方で残るのは、入力や環境の誤りを表す 2 だけである。

`check` は構造の契約を検査するサブコマンドで、テスト資産の重複は構造の契約の項目にある。`check` での扱いは
変えない。

## 棄却した代替案

記録に、比べた代替案は無い。`matrix` が 1 を返さないという全体の規則から、残る終わり方が 2 だけだったので
決まった。
