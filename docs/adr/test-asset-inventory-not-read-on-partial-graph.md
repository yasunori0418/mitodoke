---
id: "ADR-c3ce16e8-b047-4cbb-a64b-6b04f8c0169c"
type: adr
name: "1:1 と重複の契約を働かせないグラフでは、テスト資産の一覧を読まない"
description: "check は、読み飛ばしたファイルか検証の前段の違反があって 1:1 と重複の契約を働かせないグラフでは、テスト資産の一覧のファイルを読まず、列挙のコマンドも実行しない。"
section: inspection
status: stable
sources:
  - id: "issue-356"
    resource: "https://github.com/yasunori0418/mitodoke/issues/356"
    title: "epic: テスト資産の一覧と matrix を実装する（#336 から分離した epic）"
justifies:
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
references:
  - "ADR-180c342c-e984-4599-9917-8e81cf7a9979"
  - "ADR-0dfa408f-376b-4c04-932a-fa542bc3c01e"
  - "ADR-f30413c1-d8e8-4d66-875e-61d51983a3e6"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T20:24:22+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-29T00:39:07+09:00"
---
# 1:1 と重複の契約を働かせないグラフでは、テスト資産の一覧を読まない

- ステータス: stable
- 日付: 2026-12-28
- 関連: [check は、読み飛ばしたファイルがあるとき、item 1 つで判定できる契約だけを働かせる](check-runs-only-single-item-contracts-when-files-skipped.md), [check は、検証の前段の違反があるグラフを、読み飛ばしたファイルがあるときと同じ範囲の契約で検査する](check-treats-prevalidation-violations-like-skipped-files.md), [テスト資産の一覧を読む実行で一覧を作れないときは、check と matrix が exit 2 で終える](unbuildable-test-asset-inventory-exits-as-input-error-when-read.md), GitHub Issue #356
- 起点: issue #356 の計画の grilling（2026-12-28）で確定

## 背景

`check` は、読み飛ばしたファイルか検証の前段の違反があると、item 1 つで判定できる契約だけを働かせる。「test_case とテスト資産の
1:1」と「テスト資産の重複」はこれに入らない。このとき、テスト資産の一覧を読むかは決まっていなかった。一覧を作れなければ exit
code 2 で終わるので、読むかどうかで結果が変わる。

## 決定

`check` は、2 つの契約を働かせないグラフでは、一覧のファイルを読まず、列挙のコマンドも実行しない。

## 根拠

一覧を使うのは 2 つの契約だけなので、働かせないときに読んでも結果に出ない。読まなければ、読み飛ばしたファイルの指摘が exit code 1
の item として必ず出る。一覧の誤りは、グラフを直したあとの実行で出る。

## 棄却した代替案

### 常に一覧を先に読む

読み飛ばしの指摘より先に、一覧の誤りが exit code 2 で出る。働かせない契約のために、コマンドの終わりを待つ。
