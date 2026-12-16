---
id: "ADR-16aabdfc-af93-4540-b08d-a811846a5ddf"
type: adr
name: "用語の一覧の JSON は export の出力とし、サブコマンドを加えない"
description: "用語の一覧の JSON は、export が用語の item の info の下に出す宣言したフィールドの avoid とし、専用のサブコマンドを加えず、deprecated の用語も載せる。"
section: json-output
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-f78bd468-dd61-4564-9287-aec3a8ad6ba4"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T14:25:04+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:58:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:53+09:00"
---
# 用語の一覧の JSON は export の出力とし、サブコマンドを加えない

- ステータス: stable
- 日付: 2026-12-04
- 関連: [避ける綴りの検査は内蔵せず、JSON 出力から適用先が組み立てる](avoid-spelling-check-left-to-adopters.md), [export は sara 0.12 の items[] の形を写して固定し、OKF のキーを加える](export-shape-fixed-from-sara-items.md), [サブコマンドを init・new・gap・fresh・index・matrix・model・verify・export・check に分け、init は初期の設定ファイルを生成する](subcommands-split-ten-ways-with-init-creating-config.md), GitHub Issue #160
- 起点: 2026-12-04 の grilling（issue #160 の項目 27）で確定

## 背景

mitodoke は用語の一覧と各用語の `avoid`（避ける綴り）を JSON で出力し、適用先の製品はこの JSON から綴りの
検査を自分で組み立てる。しかし、どのサブコマンドがどの形でこの JSON を出すかと、deprecated の用語を載せるかを
決めた文書は無かった。

サブコマンドの組は閉じている。そのうち `export` は文書 1 件を item 1 つにして、宣言したフィールドを item の
`info` の下に出し、item にしない文書を残さない。用語の item の `avoid` は宣言したフィールドなので、`export` の
出力にすでに含まれる。

## 決定

- 用語の一覧の JSON は `export` の出力とする。用語の item の `info` の下の、宣言したフィールドの `avoid` が
  それに当たる。専用のサブコマンドは加えない
- deprecated の用語も載せる。`status` も出力にあるので、除くかは JSON を読む側が決める

## 根拠

`export` の出力がすでに用語と `avoid` を持つので、サブコマンドを加えなくても要件を満たせる。deprecated の用語を
載せることは、`export` が文書 1 件を item 1 つで出し、item にしない文書を残さないことから出る。deprecated の
用語だけを除くには、`status` で出力を分ける規則を `export` に加えることになり、`export` の形をそのまま使う
この決定と両立しない。

## 棄却した代替案

### 専用のサブコマンド（`terms` など）を加える

用語の一覧だけを出すサブコマンドを加える案。閉じたサブコマンドの組と、それを決めた ADR の決定を変えることに
なる。同じ内容が `export` からも出るので、出力が 2 つになる。このため採らない。

### deprecated の用語を除く

用語の一覧から deprecated の用語を除く案。`export` は item にしない文書を残さないと決めていて、`status` で
出力を分ける規則が `export` に入ることになるので採らない。
