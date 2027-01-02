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
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T02:50:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:05:05+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:58+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T15:18:14+09:00"
---
# verify は起点の型を solution・adr・ubiquitous_term から選ばせ、adr と用語はファイル名の順の一覧から選ばせる

## 検証のテーマ

[verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../../requirements/interactive-verification-walk.md)
のとおり、`verify` の対話が、はじめに確認を始める型を `solution`・`adr`・`ubiquitous_term` から選ばせる
ことを確かめる。`adr` と `ubiquitous_term` では、その型の確認の対象の item をファイル名の順（バイト順）に並べた一覧
から選ばせ、すべてを選べば一覧の順に、1 本を選べばその item だけを表示し、一覧にほかの型の item と表示しない item
を出さないことも確かめる。`solution` では、確認の対象が自分か下流に残る `solution` を根の候補とし、1 本なら選ばせずに
根にし、2 本以上なら ID の順の一覧から選ばせることと、候補か一覧が空なら exit code 0 で終わることも確かめる。

拾う失敗の向きは、
[verify が確認の問いを表示せずに記録するか、枝を上流から順にたどらない](../../risks/verify-skips-review-questions-or-walk-order.md)
の 4 つめの、起点の型、起点の一覧、枝の範囲を誤る向きのうち、起点の型と一覧に当たる部分である。

## テスト設計

技法は同値分割にする。起点の選び方は要件の規則から 1 つに決まるので、規則の分かれ目を class に分け、class ごとに
test_case を起こせば足りる。番号の入力で訊き直される class のほかは、
どの class も有効にする。

因子は 4 つある。1 つは起点の型で、`solution`・`adr`・`ubiquitous_term` に分ける。1 つは一覧での選び方で、
すべてと 1 本に分ける。一覧での選び方は `adr` と `ubiquitous_term` にだけ当てる。一覧の順を確かめる test_case には、
ID の順とファイル名の順が食い違う item と、大文字と小文字や記号でバイト順と辞書順が食い違うファイル名の
item を選ぶ。

1 つは根か一覧の候補の数で、0 本、1 本、2 本以上に分け、起点の 3 つの型のそれぞれで選ぶ。`solution` の 1 本の test_case には、
確認の対象が残らない `solution` をほかに置き、それを数えずに根が決まることを確かめる。2 本以上では、ID の順がファイル名の
順と食い違う `solution` を選ぶ。もう 1 つは番号の入力で、候補の番号と、候補に無い番号・数字でない文字・空の行に分ける。
候補の番号でない入力では、終わらずに訊き直し、そのあとの正しい入力で続けられることを確かめる。
