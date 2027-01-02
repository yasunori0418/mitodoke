---
id: "RISK-aef109fb-1e12-4363-948f-c67492e957f5"
type: risk
name: "結果エンベロープの形がサブコマンドによって食い違う"
description: "結果エンベロープの形がサブコマンドによって食い違う"
likelihood: high
impact: medium
level: high
quality_characteristic: compatibility
section: foundation
status: stable
threatens:
  - "REQ-d97dc7f2-36d9-4677-ab39-5cae92843bc5"
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:50:31+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:04:12+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:44:40+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:23:01+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:51:22+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:19:51+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:22:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:29:06+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:46:05+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:41:01+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-30T00:37:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:49+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:28+09:00"
---
# 結果エンベロープの形がサブコマンドによって食い違う

## リスク

`--json` の結果エンベロープの形が、サブコマンドによって
[サブコマンドの --json は outturn のエンベロープを出し、既定の text 出力は変えない](../requirements/json-outturn-envelope.md)
と [check・gap・fresh の item は契約と文書の組を単位とする](../requirements/result-item-unit.md) から外れる
懸念である。食い違う形は次のものを指す。

- exit code 2 か、人の割り込みの exit code 130 で終わる実行を除いて、`results[]` の要素が 1 つでない、または
  `subject.name` が `documents` でない。exit code 2 か 130 で終わる実行では、`results[]` が空でないか、誤りが
  トップレベルの `errors[]` に無い
- `dryRun` の値が、ファイルを書くサブコマンド（false）、`index` と `model` の `--check`（true）、読むだけの
  サブコマンド（true）の区別と合わない
- 読むだけのサブコマンドが `changes[]` を出すか、ファイルを書くサブコマンドが `add` と `modify` を並べない
- 文書を表す item の `label` が文書の `name` でないか、文書の ID を持たない item（品質特性とテスト資産を表す item を
  除く）の `key` と `label` が設定ファイルのあるディレクトリからの相対パスでない
- 文書を表す item が文書のファイルのパスを持たないか、そのパスか、`gap` の情報の節の一覧の行が持つパスが、
  設定ファイルのあるディレクトリからの相対パスでない。有効な risk を持たない品質特性を表す item の `key` と
  `label` が品質特性の値でないか、テスト資産を表す item の `key` と `label` が資産識別子でない
- `gap` と `fresh` の文書を表す item が、節ごとに文書の ID の順に並ばない
- `check` の item が、直す文書を対象にしない。relation を張る側でない文書か、冗長な relation を逆向きの名前で書いた
  側でない文書を指すか、循環に入る文書か ID が重複したファイルの
  一部を落とすか、ID が重複した 2 つのファイルの違反が 1 つの item にまとまるか、対の JSON の違反を、同じ slug の
  test_condition があるのに JSON のファイルで表すか、test_case とテスト資産の 1:1 かテスト資産の重複の違反で、直す場所に当たる
  資産・test_case の文書・設定ファイルのどれかを指さない
- `check` の item が、契約の順と、同じ契約の中の `key` の順（品質特性はモデルの enum の順）に並ばない
- `check` が、`gap` の情報の一覧か到達率を、`result.info` か text 出力に出す

どの向きも、エンベロープを読む外のツールが誤った結果を受け取る点で同じ重さである。outturn の仕様に適合
しないエンベロープでも JSON としては読めるので、受け取る側が形を確かめない限り誤りは表に出ない。
指摘のコードの接頭辞と item の `status` が強さと食い違う懸念は
[指摘のコードの接頭辞、item の status、置き場所が、その実行で働く強さと食い違う](finding-code-and-status-mismatch-strength.md)
が持ち、outturn の仕様そのものが変わる懸念は
[draft の outturn の仕様が変わり、エンベロープが仕様に適合しなくなる](outturn-spec-change-breaks-conformance.md)
が持つ。

[結果エンベロープを outturn のモジュールで組み立てる](../design/result-envelope-assembly.md) への辺は、
text 出力もエンベロープから作る設計に固有の面を指す。エンベロープの組み立ての誤りが text 出力にも及び、
サブコマンドごとに出力を組み立てる設計へ差し替えれば、この連鎖は消える。

## 実現性

likelihood は high とした。変わりやすさは高い。11 のサブコマンドが同じ形を共有し、ファイルを書くもの、
`--check`、読むだけのもので `dryRun` と `changes[]` の扱いが分かれる。見逃しやすさも高い。写した契約
テストは outturn のエンベロープを出さないので、この形をどれも確かめていない。

impact は medium とした。誤った形のエンベロープは出荷物の誤動作だが、直した版で再実行すれば回復できる。

この採点は CLI のコードが無い時点での読み替えによるもので、実装が進んだら採点し直す。
