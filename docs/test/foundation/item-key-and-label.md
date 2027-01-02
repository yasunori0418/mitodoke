---
id: "TC-029535e9-7355-4191-8257-c97ad07bff5b"
type: test_condition
name: "文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる"
description: "文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-aef109fb-1e12-4363-948f-c67492e957f5"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T20:24:28+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:44:52+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:52:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:31+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:41:07+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:32+09:00"
---

# 文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる

## 検証のテーマ

結果エンベロープの item の `key` と `label` が、item の表すものに合う値になることを確かめる。
[サブコマンドの --json は outturn のエンベロープを出し、既定の text 出力は変えない](../../requirements/json-outturn-envelope.md)
と [check・gap・fresh の item は契約と文書の組を単位とする](../../requirements/result-item-unit.md) は、文書を表す
item の `label` を文書の `name` にし、読み飛ばされたファイル、書いたファイル、ID が重複したファイル、同じ slug の
test_condition の無い対の JSON のファイル、必須のフィールドの空の値の指摘で文書を 1 つに絞れないファイルのような、文書の ID を持たない item の
`key` と `label` を、設定ファイルのあるディレクトリからの相対パスにすることを定める。
後者はさらに、文書を表す item に、どのサブコマンドでも、文書のファイルの、設定ファイルのあるディレクトリからの
相対パスを添えることと、有効な risk を持たない品質特性を表す item の `key` と `label` を品質特性の値にし、テスト資産を表す
item の `key` と `label` を資産識別子にすることを定める。

[結果エンベロープの形がサブコマンドによって食い違う](../../risks/envelope-shape-diverges-across-subcommands.md)
の向きのうち、「文書を表す item の `label` が文書の `name` でないか、文書の ID を持たない item（品質特性と
テスト資産を表す item を除く）の `key` と `label` が設定ファイルのあるディレクトリからの相対パスでない」と、「文書を表す item が
文書のファイルのパスを持たないか、そのパスか、`gap` の情報の節の一覧の行が持つパスが、設定ファイルのある
ディレクトリからの相対パスでない。有効な risk を持たない品質特性を表す item の `key` と `label` が品質特性の値で
ないか、テスト資産を表す item の `key` と `label` が資産識別子でない」を拾う。

name の「文書の ID を持たない item」は、読み飛ばされたファイルや書いたファイルのような、ファイルを表す item を
指す。ID が重複したファイルは frontmatter に ID を持つが、ID では文書を 1 つに決められないので、ファイルを表す item に含める。品質特性を表す item とテスト資産を表す item はこれに含めず、`key` と `label` を
それぞれ品質特性の値と資産識別子にする。

## テスト設計

技法は `equivalence_partitioning` にした。`key` と `label` の値は「item が表すもの」の区別で決まり、どの区別も
入力として有効なので、同値クラスを 1 つずつ確かめれば足りる。区別は前記の 2 つの要件の文面から取った。「文書」の
クラスでは `label` に加えて文書のファイルのパスを確かめ、`check`・`gap`・`fresh` のどれでも同じ形になることを
見る。「ID が重複したファイル」のクラスでは、ID の重複そのものの item と、その文書のほかの違反の item の両方を選ぶ。
どの指摘をどの対象の item にするかは
[check の item は、直す文書か、文書に結べない指摘のファイルを対象にし、契約の順と key の順に並ぶ](../../test/inspection/check-items-target-document-to-fix-in-contract-order.md)
が確かめる。`gap` の情報の節の一覧（`risk_exempt` を持つ要件、`human_judgement` を持つテスト条件、`infrastructure_exempt` を
持つ `quality` の一覧）の行が持つパスも、「文書」のクラスと同じ基点の相対パスになることを確かめる。

「設定ファイルの場所」を因子に加えた。設定ファイルが作業ディレクトリにある fixture では、作業ディレクトリからの
相対パスと設定ファイルのあるディレクトリからの相対パスが一致し、両者を取り違えても結果に表れない。`--config` で
作業ディレクトリと別のディレクトリの設定ファイルを指す水準が、この取り違えを拾う。文書のファイルのパスと、`gap` の
情報の節の一覧の行が持つパスの取り違えも、同じ水準が拾う。
