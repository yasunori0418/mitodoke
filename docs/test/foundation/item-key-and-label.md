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
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:24:23+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:44:52+09:00"
---

# 文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる

## 検証のテーマ

結果エンベロープの item の `key` と `label` が、item の表すものに合う値になることを確かめる。
[サブコマンドの --json は outturn のエンベロープを出し、既定の text 出力は変えない](../../requirements/json-outturn-envelope.md)
と [check・gap・fresh の item は契約と文書の組を単位とする](../../requirements/result-item-unit.md) は、文書を表す
item の `label` を文書の `name` にし、読み飛ばされたファイルや書いたファイルのような文書の ID を持たない item の
`key` と `label` を、設定ファイルのあるディレクトリからの相対パスにすることを定める。

[結果エンベロープの形がサブコマンドによって食い違う](../../risks/envelope-shape-diverges-across-subcommands.md)
の向きのうち、「文書を表す item の `label` が文書の `name` でないか、文書の ID を持たない item の `key` と
`label` が設定ファイルのあるディレクトリからの相対パスでない」を拾う。

## テスト設計

技法は `equivalence_partitioning` にした。`key` と `label` の値は「item が表すもの」の区別で決まり、どの区別も
入力として有効なので、同値クラスを 1 つずつ確かめれば足りる。区別は前記の 2 つの要件の文面から取った。

「設定ファイルの場所」を因子に加えた。設定ファイルが作業ディレクトリにある fixture では、作業ディレクトリからの
相対パスと設定ファイルのあるディレクトリからの相対パスが一致し、両者を取り違えても結果に表れない。`--config` で
作業ディレクトリと別のディレクトリの設定ファイルを指す水準が、この取り違えを拾う。
