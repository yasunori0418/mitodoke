---
id: "TC-efbbcaa3-fb21-41ac-94a3-b8f8127cd058"
type: test_condition
name: "exit code 2 で終わるときの診断の文は、原因のオプション・環境変数・ファイルのパス・ref を名指す"
description: "exit code 2 で終わるときの診断の文は、原因のオプション・環境変数・ファイルのパス・ref を名指す"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-b7954f84-33d6-419f-ab16-ae6313590e36"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:39:51+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T00:57:39+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:56+09:00"
---
# exit code 2 で終わるときの診断の文は、原因のオプション・環境変数・ファイルのパス・ref を名指す

## 検証のテーマ

[1 つの CLI が、サブコマンドごとに入力・出力・exit code を定める](../../requirements/single-cli-subcommand-contracts.md)
の exit code の共通の規則のうち、2 で終わるときの診断の文が原因になった入力を名指すことを確かめる。
名指すのは、オプションの名前、環境変数の名前、ファイルのパス、ref である。

[exit code、--json、--check、英語の text 出力がサブコマンドによって食い違う](../../risks/subcommand-interface-drift.md)
の向きのうち、exit code 2 で終わるときの診断の文が原因になった入力を名指さない向きを拾う。

確かめるのは診断の文に原因の名前かパスか ref が含まれることだけで、文面は確かめない。原因が 2 つ重なる
入力と、`--json` の `errors[]` の中身は、要件が定めないので確かめない。

## テスト設計

技法は同値分割にした。確かめるのは、exit code 2 の原因になった入力の種類という 1 つの因子の扱いで、
要件が名指す 4 つの種類がそのまま class になる。どの class も exit code 2 の原因になる入力なので、
`valid` は false にした。

class ごとに、その種類の入力だけが原因で exit code 2 になる実行を 1 つ選ぶ。オプションの class は、未知の
オプションか、起票を拒む理由になったオプションを渡す。環境変数の class は、起票に要る環境変数を欠いた
実行を選ぶ。ファイルのパスの class は、読めないファイルを持つ入力を選ぶ。ref の class は、解決できない
基準のリビジョンを渡す。これらの実行が exit code 2 で終わること自体は、引数の誤りなら
[どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる](subcommand-common-interface.md)
が確かめ、そのほかの誤りは、その入力を定める要件の test_condition が確かめる。この test_condition は、診断の文が
原因を名指すことだけを確かめる。
