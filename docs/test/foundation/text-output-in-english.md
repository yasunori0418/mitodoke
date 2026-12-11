---
id: "TC-60c61199-5d73-4bc4-9387-87521c61a288"
type: test_condition
name: "既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る"
description: "既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る"
status: stable
mitigates:
  - "RISK-b7954f84-33d6-419f-ab16-ae6313590e36"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:24:24+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:56:51+09:00"
---

# 既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る

## 検証のテーマ

既定の text 出力の見出しと診断の文が、実行環境の言語の設定に依らず英語で出て、item の `name` と `description` は
書かれた言語のまま出ることを確かめる。
[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・export・check とする](../../requirements/subcommand-set.md)
は、見出しと診断の文を英語にし、言語を切り替える仕組みを持たないことを定める。出し方は
[結果エンベロープを outturn のモジュールで組み立てる](../../design/result-envelope-assembly.md) の「text 出力の言語」
の節が持つ。

[exit code、--json、--check、英語の text 出力がサブコマンドによって食い違う](../../risks/subcommand-interface-drift.md)
の向きのうち、既定の text 出力の見出しや診断の文が英語でないか、言語を切り替える仕組みを持つ向きを拾う。

確かめ方は、日本語の `name` を持つ fixture を、実行環境の言語の設定を変えて流し、出力が一致することと、`name` と
`description` 以外の行が英語であることを比べる。

`technique` は付けない。確かめるのは言語の設定を変えても出力が変わらないことで、因子の水準に当たる値を要件が
決めていない。
