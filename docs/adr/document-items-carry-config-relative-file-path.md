---
id: "ADR-5d77ad02-8030-42ae-8d58-fefea17372cc"
type: adr
name: "文書を表す item には、どのサブコマンドでも、設定ファイルのあるディレクトリからの文書のパスを添える"
description: "文書を表す item には、どのサブコマンドでも、文書のファイルの、設定ファイルのあるディレクトリからの相対パスを添える。gap の情報の節の行も同じパスを持つ。"
section: json-output
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:37:53+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:12:53+09:00"
---
# 文書を表す item には、どのサブコマンドでも、設定ファイルのあるディレクトリからの文書のパスを添える

- ステータス: stable
- 日付: 2026-12-09
- 関連: [changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](envelope-changes-dry-run-label-and-path-keys.md), [check・gap・fresh の item を契約 × 文書の単位にする](result-items-per-contract-and-document.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

結果を読む人とスキルは、指摘を直すために文書のファイルを開く。要件は、文書を表す item の `key` を文書の ID、
`label` を文書の `name` にし、読み飛ばされたファイルのような文書の ID を持たない item の `key` と `label` を
設定ファイルのあるディレクトリからの相対パスにすると定めていた。文書を表す item のファイルのパスは定めて
いなかった。

写した契約テストは、`gap` と `fresh` の各節の要素と、`gap` の情報の一覧の行が、文書の ID と `name` に加えて
ファイルのパスを持つことを期待している。`check` の item のパスは、契約テストにも無い。

## 決定

文書を表す item には、どのサブコマンドでも、文書のファイルのパスを添える。パスは、設定ファイルのある
ディレクトリからの相対パスにする。`gap` の情報の節の一覧の行も、同じパスを持つ。

パスを item のどの欄に置くかは、outturn の仕様の item の定義に依るので、設計で決める。

## 根拠

パスがあれば、結果を読む人とスキルは、ID からファイルを探し直さずに文書を開ける。

パスの基点を、文書の ID を持たない item と同じ「設定ファイルのあるディレクトリ」にすれば、実行する場所や
計算機によらず同じ値になる。受け入れテストの fixture は設定ファイルを根に置くので、写した期待の値も変わらない。

`check` の item にも添えると、同じ文書を表す item の形がサブコマンドによって食い違わない。

## 棄却した代替案

### gap と fresh の item にだけ添える

写した契約テストが期待する範囲に限る案。`check` の item だけ形が違うことになる。

### 添えない

ファイルのパスの期待を引き継がない案。利用者が ID からファイルを探し直すことになる。

### 絶対パスにする

実行した場所によって値が変わり、受け入れテストで写した期待と同じ値を確かめられない。
