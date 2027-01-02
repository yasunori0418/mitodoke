---
id: "TC-b7fe16e9-59eb-4a01-b592-1b82b3264f42"
type: test_condition
name: "どのサブコマンドの --json も、exit code 2 でなければ results[] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes[] を出し、exit code 2 なら results[] を空にして誤りをトップレベルの errors[] に置く"
description: "どのサブコマンドの --json も、exit code 2 でなければ results[] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes[] を出し、exit code 2 なら results[] を空にして誤りをトップレベルの errors[] に置く"
technique: decision_table
status: stable
mitigates:
  - "RISK-aef109fb-1e12-4363-948f-c67492e957f5"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:56:26+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:45:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:57:19+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:20+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:41:20+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:47+09:00"
---

# どのサブコマンドの --json も、exit code 2 でなければ results[] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes[] を出し、exit code 2 なら results[] を空にして誤りをトップレベルの errors[] に置く

## 検証のテーマ

`--json` の結果エンベロープの外形が、サブコマンドの種類と、exit code 2 か 130 で終わるかどうかだけから決まることを
確かめる。
[サブコマンドの --json は outturn のエンベロープを出し、既定の text 出力は変えない](../../requirements/json-outturn-envelope.md)
は、`results[]` の要素を 1 つにして `subject.name` を `documents` にすることと、ファイルを書くサブコマンド、
`index` と `model` の `--check`、読むだけのサブコマンドで `dryRun` と `changes[]` の扱いを分けることを定める。
exit code 2 で終わるときは、その例外として、誤りをトップレベルの `errors[]` に outturn の共通コードで置き、
`results[]` を空にすることも定める。`mitodoke verify <item> --json` が人の割り込みで中断され exit code 130 で
終わるときも、同じ例外として、`errors[]` に `E_MITODOKE_INTERRUPTED` を 1 つ置き、`results[]` を空にすると定める。

[結果エンベロープの形がサブコマンドによって食い違う](../../risks/envelope-shape-diverges-across-subcommands.md)
の向きのうち、次の 3 つを拾う。どれも「サブコマンドの種類と、exit code 2 か 130 で終わるかどうかからエンベロープの
外形が決まる」という 1 つの規則に当たる。

- exit code 2 か 130 で終わる実行を除いて、`results[]` の要素が 1 つでないか、`subject.name` が `documents` でない。
  exit code 2 か 130 で終わる実行では、`results[]` が空でないか、誤りがトップレベルの `errors[]` に無い
- `dryRun` の値が、ファイルを書くサブコマンド、`index` と `model` の `--check`、読むだけのサブコマンドの区別と
  合わない
- 読むだけのサブコマンドが `changes[]` を出すか、ファイルを書くサブコマンドが `add` と `modify` を並べない

item の `key` と `label` の向きは
[文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる](item-key-and-label.md)
が持つ。エンベロープが outturn の仕様に適合するかは
[draft の outturn の仕様が変わり、エンベロープが仕様に適合しなくなる](../../risks/outturn-spec-change-breaks-conformance.md)
の側で確かめ、この test_condition は mitodoke が決めた外形だけを持つ。

## テスト設計

技法は `decision_table` にした。外形を決める入力は「ファイルを書くサブコマンドである」「`--check` を
付けた」「入力や環境の誤りで exit code 2 で終わる」「人の割り込みで中断され exit code 130 で終わる」の 4 つの条件で、条件の組ごとに `results[]` と `dryRun` と
`changes[]` の扱いが決まるからである。条件と動作は前記の要件の文面から取った。`--check` を持つのは `index` と
`model` だけなので、読むだけのサブコマンドの規則では `--check` を問わない。exit code 2 の規則では、`results[]`
と `errors[]` の扱いがサブコマンドの種類に依らないので、ファイルを書くかと `--check` を問わない。

規則は次のサブコマンドのすべてで展開する。種類の代表 1 つで済ませると、サブコマンドによる食い違いを拾えない。

- ファイルを書き、`--check` を付けない規則: `new`・`init`・`index`・`model`・`verify`・`keep`。`keep` では、item が書いた据え置きの記録の
  ファイルを表し、渡した下流の item の文書を表さないことも確かめる
- ファイルを書き、`--check` を付けた規則: `index`・`model`
- 読むだけの規則: `check`・`gap`・`fresh`・`matrix`・`export`
- exit code 2 の規則: 11 のサブコマンドのすべて
- exit code 130 の規則: `<item>` を渡した `verify`。`-e` のエディタが 130 で終わる実行と SIGINT で終わる実行、`-e` を付けずに
  コミットの git が 130 で終わる実行と SIGINT で終わる実行で確かめる。コミットの 2 つの実行では、未コミットの変更が残るようにする

`verify` は、どの規則でも `<item>` を渡した実行で確かめる。対話は `--json` と併用できない。
