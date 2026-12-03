---
id: "TC-6e804e8e-bd0f-4bfc-b526-23573005050e"
type: test_condition
name: "どのサブコマンドも --json を受け付けて exit code の 0・1・2 を同じ意味で使い、index と model の --check は差分があれば exit code 1 で終わる"
description: "どのサブコマンドも --json を受け付けて exit code の 0・1・2 を同じ意味で使い、index と model の --check は差分があれば exit code 1 で終わる"
status: stable
mitigates:
  - "RISK-b7954f84-33d6-419f-ab16-ae6313590e36"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:24:24+09:00"
---

# どのサブコマンドも --json を受け付けて exit code の 0・1・2 を同じ意味で使い、index と model の --check は差分があれば exit code 1 で終わる

## 検証のテーマ

10 のサブコマンドの外から見える約束が揃っていることを確かめる。
[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・export・check とする](../../requirements/subcommand-set.md)
と [1 つの CLI が、サブコマンドごとに入力・出力・exit code を定める](../../requirements/single-cli-subcommand-contracts.md)
は、すべてのサブコマンドが `--json` を持つことと、`index` と `model` の `--check` が差分があれば exit code 1 で
終わることを定める。確かめる範囲は次のとおりである。

- 10 のサブコマンドのすべてが `--json` を受け付ける
- exit code 0 は該当なし、1 は該当あり（`status` が failed の item を伴う）、2 は入力や環境の誤りを表す
- `index` と `model` の `--check` は、差分があれば exit code 1 で終わる
- item が 0 件のグラフでは exit code 0 で終わる

exit code の 0・1・2 の意味は
[CLI の受け入れは、写した契約テストで確かめる](../../test-plan/acceptance-by-copied-contract-tests.md) が揃える対象に
挙げる。item が 0 件の点は
[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md)
の「読めない入力」の規則が定める。

[exit code、--json、--check、英語の text 出力がサブコマンドによって食い違う](../../risks/subcommand-interface-drift.md)
の向きのうち、exit code の 0・1・2 の意味がサブコマンドによって違う向き、`--json` を持たないサブコマンドがある向き、
`index` と `model` の `--check` が差分があっても exit code 1 で終わらない向きを拾う。

`technique` は付けない。どのサブコマンドが exit code 1 を返しうるかは各サブコマンドの要件に散っていて、要件の
文面から 1 つの因子の表に起こせない。
