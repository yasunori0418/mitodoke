---
id: "TC-b7fe16e9-59eb-4a01-b592-1b82b3264f42"
type: test_condition
name: "どのサブコマンドの --json も、results[] を subject.name が documents の 1 つの要素にまとめ、サブコマンドの種類に合う dryRun と changes[] を出す"
description: "どのサブコマンドの --json も、results[] を subject.name が documents の 1 つの要素にまとめ、サブコマンドの種類に合う dryRun と changes[] を出す"
technique: decision_table
status: stable
mitigates:
  - "RISK-aef109fb-1e12-4363-948f-c67492e957f5"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:24:23+09:00"
---

# どのサブコマンドの --json も、results[] を subject.name が documents の 1 つの要素にまとめ、サブコマンドの種類に合う dryRun と changes[] を出す

## 検証のテーマ

`--json` の結果エンベロープの外形が、サブコマンドの種類だけから決まることを確かめる。
[サブコマンドの --json は outturn のエンベロープを出し、既定の text 出力は変えない](../../requirements/json-outturn-envelope.md)
は、`results[]` の要素を 1 つにして `subject.name` を `documents` にすることと、ファイルを書くサブコマンド、
`index` と `model` の `--check`、読むだけのサブコマンドで `dryRun` と `changes[]` の扱いを分けることを定める。

[結果エンベロープの形がサブコマンドによって食い違う](../../risks/envelope-shape-diverges-across-subcommands.md)
の向きのうち、次の 3 つを拾う。どれも「サブコマンドの種類からエンベロープの外形が決まる」という 1 つの規則に
当たる。

- `results[]` の要素が 1 つでないか、`subject.name` が `documents` でない
- `dryRun` の値が、ファイルを書くサブコマンド、`index` と `model` の `--check`、読むだけのサブコマンドの区別と
  合わない
- 読むだけのサブコマンドが `changes[]` を出すか、ファイルを書くサブコマンドが `add` と `modify` を並べない

item の `key` と `label` の向きは
[文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる](item-key-and-label.md)
が持つ。エンベロープが outturn の仕様に適合するかは
[draft の outturn の仕様が変わり、エンベロープが仕様に適合しなくなる](../../risks/outturn-spec-change-breaks-conformance.md)
の側で確かめ、この test_condition は mitodoke が決めた外形だけを持つ。

## テスト設計

技法は `decision_table` にした。外形を決める入力は「ファイルを書くサブコマンドである」と「`--check` を
付けた」の 2 つの条件で、条件の組ごとに `dryRun` と `changes[]` の扱いが決まるからである。条件と動作は前記の
要件の文面から取った。`--check` を持つのは `index` と `model` だけなので、読むだけのサブコマンドの規則では
`--check` を問わない。

規則は次のサブコマンドのすべてで展開する。種類の代表 1 つで済ませると、サブコマンドによる食い違いを拾えない。

- ファイルを書き、`--check` を付けない規則: `new`・`init`・`index`・`model`・`verify`
- ファイルを書き、`--check` を付けた規則: `index`・`model`
- 読むだけの規則: `check`・`gap`・`fresh`・`matrix`・`export`
