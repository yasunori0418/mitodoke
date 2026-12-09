---
id: "TC-6e804e8e-bd0f-4bfc-b526-23573005050e"
type: test_condition
name: "どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる"
description: "どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる"
technique: decision_table
status: stable
mitigates:
  - "RISK-b7954f84-33d6-419f-ab16-ae6313590e36"
  - "RISK-ee97fa9f-4bf7-453f-8167-a97062282a62"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:40:39+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:25+09:00"
---

# どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる

## 検証のテーマ

10 のサブコマンドの外から見える約束が揃っていることを確かめる。
[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・export・check とする](../../requirements/subcommand-set.md)
と [1 つの CLI が、サブコマンドごとに入力・出力・exit code を定める](../../requirements/single-cli-subcommand-contracts.md)
は、すべてのサブコマンドが `--json` を持つことと、exit code のすべてのサブコマンドに共通の規則を定める。
確かめる範囲は次のとおりである。

- 10 のサブコマンドのすべてが `--json` と `--help` を受け付ける
- exit code 0 は該当なしか書き込みの成功か使い方の表示、1 は該当あり（`status` が failed の item を伴う）、2 は入力や環境の誤り、130 は `verify` の対話の人による割り込みの中断を表す
- `--help` は使い方を標準出力に出して exit code 0 で終わり、設定ファイルもグラフも読まず、ほかの入力が欠けていても誤りにしない
- 未知のオプション、余分な引数、足りない引数、値の無いオプションは、入力の誤りとして exit code 2 で終わる
- exit code 1 を返すのは、`gap` と `fresh` に該当があるとき、`check` に失敗の強さの指摘か読み飛ばしがあるとき、
  `index` と `model` の `--check` に差分があるときの 3 つだけで、ほかのサブコマンドは 1 を返さない
- exit code 2 で終わるときは、検査や報告の結果を出さず、ファイルを書かない。ただし、`verify` の対話の途中でビューアが失敗したときは、それまでの記録を残して exit code 2 で終わる
- `verify` の対話を人が割り込みで中断したときは、そこまでの記録を残して exit code 130 で終わる。ビューアが 130 で終わったときも中断に数える
- item が 0 件のグラフでは exit code 0 で終わる

exit code の意味と 1 を返す場合は、前記の
[1 つの CLI が、サブコマンドごとに入力・出力・exit code を定める](../../requirements/single-cli-subcommand-contracts.md)
の共通の規則が定める。
[CLI の受け入れは、写した契約テストで確かめる](../../test-plan/acceptance-by-copied-contract-tests.md) も、この意味を
揃える対象に挙げる。item が 0 件の点は
[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md)
の「読めない入力」の規則が定める。

[exit code、--json、--check、英語の text 出力がサブコマンドによって食い違う](../../risks/subcommand-interface-drift.md)
の向きのうち、exit code の 0・1・2 の意味がサブコマンドによって違う向き、`--json` を持たないサブコマンドがある向き、
`index` と `model` の `--check` が差分があっても exit code 1 で終わらない向き、引数の誤りと `--help` の扱いがサブコマンドによって
違う向き、割り込みの中断が exit code 130 で終わらないか、割り込みかビューアの失敗でそれまでの記録を捨てる向きを拾う。
[読み飛ばされたファイルやモデルを読めないことを見逃し、欠けたグラフのまま検査や書き込みを続ける](../../risks/partial-graph-treated-as-complete.md)
の向きのうち、item が 0 件のグラフを誤りか該当にして、exit code 0 以外で終わる向きも拾う。

## テスト設計

技法は `decision_table` にした。exit code は、サブコマンドの種類と、`--help` を渡したかと、該当・失敗の強さの指摘・
読み飛ばし・差分があるかと、入力や環境の誤りがあるかと、`verify` の対話の終わり方の組で決まり、同じ該当でも
サブコマンドの種類で 1 を返すかが分かれるからである。条件と動作は、前記の要件の exit code の共通の規則から取った。
「該当、失敗の強さの指摘、読み飛ばし、差分のいずれかがある」は、そのサブコマンドで 1 に当たるものだけを数える。
`check` のほかのサブコマンドでの読み飛ばしは、入力や環境の誤りの条件に当たる。

サブコマンドの種類の 3 つの条件は互いに排他で、どれも N の規則は、`--check` の無い `init`・`new`・`index`・
`model`・`verify` と、`matrix`・`export` のすべてで展開する。この規則で 1 を返さないことを確かめる。入力や環境の
誤りの規則は、10 のサブコマンドのすべてで展開し、展開には未知のオプション、余分な引数、足りない引数、値の無い
オプションの 4 つの引数の誤りを含める。誤りの個別の種類は、その入力を定める要件の test_condition が確かめる。

`--help` の規則は、10 のサブコマンドのすべてで、設定ファイルとグラフを置かず、ほかの入力を欠いた状態で展開する。
`--help` を渡したときは、これらの欠けは入力や環境の誤りに当たらない。引数の誤りと `--help` を一緒に渡す組は、
要件が定めないので表に入れず、確かめない。割り込みの中断とビューアの失敗の規則は
`verify` だけで展開する。割り込みの中断は、選ぶ画面での中断の操作、中断の信号、ビューアが 130 で終わることの
3 つで展開し、どれもそこまでの記録が残ることを確かめる。

該当なしの規則（該当も誤りも無い規則）の展開には、item が 0 件のグラフの fixture を含める。`--json` の受け付けは
exit code に依らないので、表に入れず、すべての規則の展開で `--json` を付けた実行を併せて確かめる。入力や環境の
誤りの規則では、誤りを載せたエンベロープが出ることも確かめる。
