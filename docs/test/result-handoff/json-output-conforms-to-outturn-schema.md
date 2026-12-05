---
id: "TC-d724e538-008d-4a63-9c74-3b9d511d8d27"
type: test_condition
name: "すべてのサブコマンドの --json の出力のサンプルは、依存する outturn の schema に適合する"
description: "すべてのサブコマンドの --json の出力のサンプルは、依存する outturn の schema に適合する"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-34528968-f847-44ef-ad02-eddbaba6d254"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T07:05:52+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:45:22+09:00"
---

# すべてのサブコマンドの --json の出力のサンプルは、依存する outturn の schema に適合する

## 検証のテーマ

すべてのサブコマンドの `--json` の出力のサンプルが、mitodoke が依存する版の outturn の schema に適合することを
確かめる。
[サブコマンドの --json は outturn のエンベロープを出し、既定の text 出力は変えない](../../requirements/json-outturn-envelope.md)
の求める適合のうち、schema の検証とリントに当たる部分である。確かめ方は
[outturn への適合は受け入れテストで --json の出力のサンプルを schema に照らして確かめる](../../test-plan/outturn-conformance-by-schema-check.md)
のとおりで、サンプルを、schema の検証とリントの両方を確かめる outturn の flake の `lib.mkSchemaCheck` に照らす。item の `id` の導出は確かめない。

[draft の outturn の仕様が変わり、エンベロープが仕様に適合しなくなる](../../risks/outturn-spec-change-breaks-conformance.md)
の 2 つの失敗の向きを拾う。

- 仕様が変わり、変わる前の形のままのエンベロープが適合しなくなる
- 仕様に追随したときに、要件が決めた形が新しい仕様と両立しなくなる

どちらの向きも、出力のサンプルが依存した版の schema に合うかで表に出るので、1 つのテーマにまとめた。
`results[]` の数や `dryRun` の値のような mitodoke が決めた形は schema では決まらないので、ここでは確かめない。

## テスト設計

技法は `equivalence_partitioning` にした。エンベロープの書き方は、サブコマンドの組と終わり方で決まるので、
類は、組ごとに要件がその組に定める終わり方を漏れなく揃えるために使う。組の中の 1 つのサブコマンドだけが schema に
合わない誤りを見逃さないよう、サンプルはどのサブコマンドからも少なくとも 1 つ取る。

- サブコマンドの書き方の組: 要件の「エンベロープの形」の箇条が分ける 3 つの組（ファイルを書くサブコマンド、
  `index` と `model` の `--check`、読むだけのサブコマンド）から取った
- 終わり方: 要件の exit code 1 と `failed` の item の文と、
  [CLI の受け入れは、写した契約テストで確かめる](../../test-plan/acceptance-by-copied-contract-tests.md)
  の exit code の 3 値から取った。入力や環境の誤りで終わる exit code 2 は、有効でない入力で起きるので無効の類に
  した。要件は exit code 2 で終わるときも `--json` ならエンベロープを出すと定めるので、この類からもサンプルを取る
