---
id: "ADR-d452ba06-b99d-4ac8-8b8f-cd20a2a51baf"
type: adr
name: "区分の一覧は空でなく重複せず、どの値もディレクトリの名前 1 つとして使えるものに限る"
description: "テストの区分の一覧は、空でなく、値が重複せず、どの値もディレクトリの名前 1 つとして使えるものに限り、破る設定は不正な設定として拒む。"
section: model-config
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
origin: "issue #160 の grilling（2026-12-04）で確定"
justifies:
  - "REQ-9ab110e1-6a93-4c21-b5c3-d9023a77d5c1"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:55:15+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:58:20+09:00"
---
# 区分の一覧は空でなく重複せず、どの値もディレクトリの名前 1 つとして使えるものに限る

- ステータス: stable
- 日付: 2026-12-04
- 関連: [テストの区分を製品の概念にし、中身は設定で決める](test-categories-configured-per-product.md), [不正な設定と組み込みの定義を変える設定は、設定を読むサブコマンドが処理を始める前に exit 2 で拒む](invalid-config-rejected-before-processing.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

テストの区分は設定の 1 つの一覧で決め、test_condition と test_case のディレクトリ、risk の `section` の値、
区分ごとの index の見出しをその一覧から導く。しかし、一覧が空のとき、同じ値が 2 回あるとき、ディレクトリの
名前に使えない値があるときの扱いを書いた文書が無かった。

## 決定

区分の一覧は、次の 3 つを満たすものに限る。破る設定は不正な設定として拒む。

- 空でない
- 値が重複しない
- どの値も `docs/test/` の下のディレクトリの名前 1 つとして使える（パスの区切り・`.`・`..` を含まない）

## 根拠

一覧からディレクトリと risk の `section` の値を導くので、導いた先が成り立たない一覧は、誤った前提での検査に
つながる。空の一覧では risk の `section` に使える値が無くなり、どの risk も置けない。重複した値や
ディレクトリの名前に使えない値では、区分とディレクトリが 1 対 1 に対応しない。

## 棄却した代替案

### 区分の一覧の形を決めず、実装に任せる

空の一覧では risk の `section` に使える値が無くなり、どの risk も置けない。不正な設定を受け付ける懸念の失敗の
向きが残る。
