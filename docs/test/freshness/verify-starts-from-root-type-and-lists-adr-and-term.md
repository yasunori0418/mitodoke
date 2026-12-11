---
id: "TC-fcb96894-b693-45db-a4bc-0f226c324c67"
type: test_condition
name: "verify は起点の型を solution・adr・ubiquitous_term から選ばせ、adr と用語はファイル名の順の一覧から選ばせる"
description: "verify は起点の型を solution・adr・ubiquitous_term から選ばせ、adr と用語はファイル名の順の一覧から選ばせる"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-59e34329-93d8-4f98-bc15-b90fa3c3633c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:39:10+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:05:05+09:00"
---
# verify は起点の型を solution・adr・ubiquitous_term から選ばせ、adr と用語はファイル名の順の一覧から選ばせる

## 検証のテーマ

[item を指定しない verify は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../../requirements/interactive-verification-walk.md)
のとおり、item を指定しない `verify` が、はじめに確認を始める型を `solution`・`adr`・`ubiquitous_term` から選ばせる
ことを確かめる。`adr` と `ubiquitous_term` では、その型の確認の対象の item をファイル名の順（バイト順）に並べた一覧
から選ばせ、すべてを選べば一覧の順に、1 本を選べばその item だけを表示し、一覧にほかの型の item と表示しない item
を出さないことも確かめる。

拾う失敗の向きは、
[verify が確認の問いを表示せずに記録するか、枝を上流から順にたどらない](../../risks/verify-skips-review-questions-or-walk-order.md)
の 4 つめの、起点の型、起点の一覧、枝の範囲を誤る向きのうち、起点の型と一覧に当たる部分である。

## テスト設計

技法は同値分割にする。起点の選び方は要件の規則から 1 つに決まるので、規則の分かれ目を class に分け、class ごとに
test_case を起こせば足りる。どの class も入力として有効なので、class はすべて有効にする。

因子は 2 つある。1 つは起点の型で、`solution`・`adr`・`ubiquitous_term` に分ける。もう 1 つは一覧での選び方で、
すべてと 1 本に分ける。一覧での選び方は `adr` と `ubiquitous_term` にだけ当てる。一覧の順を確かめる test_case には、
ID の順とファイル名の順が食い違う item と、大文字と小文字や記号でバイト順と辞書順が食い違うファイル名の
item を選ぶ。
