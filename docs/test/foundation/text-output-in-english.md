---
id: "TC-60c61199-5d73-4bc4-9387-87521c61a288"
type: test_condition
name: "既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る"
description: "既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-b7954f84-33d6-419f-ab16-ae6313590e36"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:03:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:56:51+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:20:32+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:35+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:40+09:00"
---

# 既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る

## 検証のテーマ

既定の text 出力の見出しと診断の文が、実行環境の言語の設定に依らず英語で出て、item の `name` と `description` は
書かれた言語のまま出ることを確かめる。
[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・keep・export・check とする](../../requirements/subcommand-set.md)
は、見出しと診断の文を英語にし、言語を切り替える仕組みを持たないことを定める。出し方は
[結果エンベロープを outturn のモジュールで組み立てる](../../design/result-envelope-assembly.md) の「text 出力の言語」
の節が持つ。

[exit code、--json、--check、英語の text 出力がサブコマンドによって食い違う](../../risks/subcommand-interface-drift.md)
の向きのうち、既定の text 出力の見出しや診断の文が英語でないか、言語を切り替える仕組みを持つ向きを拾う。

## テスト設計

技法は `equivalence_partitioning` にした。確かめるのは、実行環境の言語の設定を変えても出力が変わらないことで、
因子は「実行環境の言語の設定」の 1 つである。水準は、言語を設定しない `LC_ALL=C` と、日本語の
`LC_ALL=ja_JP.UTF-8` の 2 つのクラスにした。英語のほかの言語に切り替わる誤りは、日本語の設定で表に出る。

どちらのクラスでも、日本語の `name` と `description` を持つ fixture を流す。「英語である」は、2 つのクラスで出力が
一致することと、出力から item の `name` と `description` と、使い方の表示の省略の記号「…」（U+2026）と、`verify` が
表示した item のファイルの中身と確認の問いを除いた部分が ASCII の文字だけであることで判定する。
