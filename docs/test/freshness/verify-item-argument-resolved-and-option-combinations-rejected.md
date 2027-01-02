---
id: "TC-d63883ab-1290-479b-9333-9c763599dcd7"
type: test_condition
name: "verify は渡された item を ID の完全一致、パスの順に決め、決まらない指し方と、引数の形やオプションの併用の誤りを、何も書かずに exit code 2 で拒む"
description: "verify は渡された item を ID の完全一致、パスの順に決め、決まらない指し方と、引数の形やオプションの併用の誤りを、何も書かずに exit code 2 で拒む"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-4a3f5500-55ca-4930-9bc9-34bfa416b055"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:03:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:49+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T15:17:52+09:00"
---
# verify は渡された item を ID の完全一致、パスの順に決め、決まらない指し方と、引数の形やオプションの併用の誤りを、何も書かずに exit code 2 で拒む

## 検証のテーマ

`mitodoke verify` が、渡された `<item>` から記録する item を正しく決め、定めていない引数の形とオプションの併用を拒むことを
確かめる。`<item>` の指し方とコメントのオプションは
[verify は端末での人の入力があるときだけ人の確認を記録する](../../requirements/human-verification-recording.md)、
引数の形は
[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・keep・export・check とする](../../requirements/subcommand-set.md)
が定める。

拾う失敗の向きは、
[verify が frontmatter を壊すか、不正な識別子や誤った item に確認を書く](../../risks/verify-corrupts-item-or-writes-wrong-record.md)
の 3 つめのうち、`<item>` が指す item の解決を誤る向きと、引数の形やオプションの併用の誤りを拒まずに記録する向きである。

## テスト設計

技法は同値分割にする。引数の形、`<item>` の指し方、コメントのオプション、渡した item の状態の 4 つの因子は互いに独立して
いて、因子ごとの class で結果が決まる。class は前記の 2 つの要件の項目から取った。
`-f` に無いか読めないファイルを渡す class は、
[1 つの CLI が、サブコマンドごとに入力・出力・exit code を定める](../../requirements/single-cli-subcommand-contracts.md)
の、読むべきファイルが無いことを入力の誤りとする共通の規則から、`-m` に `-` で始まる値を渡す class は、同じ要件の、
値の無いオプションと未知のオプションを入力の誤りとする共通の規則から取った。

有効でない class は、ほかの因子を有効な class にして 1 つずつ確かめる。どれも exit code 2 で終わり、どのファイルも変わらず、
コミットもできず、item も確認の問いも出ないことを確かめる。
`-f` に無いか読めないファイルを渡す class では、確認の問いを持つ `solution` か `use_case` の item を渡し、確認の問いが
標準エラーに出ないことを確かめる。

- 引数の形: `-i` の class は、短い形と `--interactive` の両方で確かめる。`-i` と `--json` の併用では、誤りを載せた
  エンベロープが出ることも確かめる
- `<item>` の指し方: `mitodoke` を実行するディレクトリからの相対パスは、設定ファイルをほかのディレクトリに置いて
  `--config` で指し、設定ファイルのあるディレクトリからの相対パスと見分ける。ID と同じ名前のファイルがある class では、
  実行したディレクトリに ID と同じ名前の item でないファイルを置き、ID の一致する item に記録することを確かめる
- コメントのオプション: 短い形と長い形の両方で確かめる。2 つ以上の併用は `-m`・`-f`・`-e` の 3 つの組のすべてで、
  2 回書くことは 3 つのオプションのそれぞれで、短い形と長い形を 1 回ずつ書く組も含めて確かめる。無いファイルと
  読めないファイルは、それぞれ `-f` に渡して確かめる。`-` で始まる値は、`-m "-x"` のように値を分けて書く形で確かめる
- 渡した item の状態: 確認済みの item にも記録することを確かめる

コメントの本文は
[verify は記録した item をどの終わり方でもファイルごとにコミットし、確認の対象のファイルに未コミットの変更があれば表示の前に拒む](verify-commits-recorded-items-per-file.md)、
`editor_command` が無いときの `-e` は
[verify の対話はビューアとエディタの設定が無くても警告を 1 回ずつ出して記録でき、item を渡した実行はエディタの設定が要るときだけ拒む](verify-dialogue-falls-back-with-warnings-without-viewer-or-editor.md)
が確かめる。
