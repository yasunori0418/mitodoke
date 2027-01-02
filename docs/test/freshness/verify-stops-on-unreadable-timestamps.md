---
id: "TC-6973a558-339b-4427-b189-355661aaf09a"
type: test_condition
name: "verify は有効な item の時刻を読めないとき、generated が無いとき、verified がリストでないときに、item を表示せず何も書かずに exit code 2 で終わる"
description: "verify は有効な item の時刻を読めないとき、generated が無いとき、verified がリストでないときに、item を表示せず何も書かずに exit code 2 で終わる"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-59e34329-93d8-4f98-bc15-b90fa3c3633c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T02:50:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:41+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T15:17:40+09:00"
---
# verify は有効な item の時刻を読めないとき、generated が無いとき、verified がリストでないときに、item を表示せず何も書かずに exit code 2 で終わる

## 検証のテーマ

[verify は端末での人の入力があるときだけ人の確認を記録する](../../requirements/human-verification-recording.md)
の拒む条件のとおり、有効な item のどれかが `generated.at`・`verified[].at`・`stale_after` のどれかを時刻として読めないか、
`generated` を持たないか、`verified` がリストでないとき、`verify` が item を表示する前に、何も書かずに exit code 2 で終わる
ことを確かめる。`deprecated` の item がこれらの値を持っても止まらないことも確かめる。

拾う失敗の向きは、
[verify が確認の問いを表示せずに記録するか、枝を上流から順にたどらない](../../risks/verify-skips-review-questions-or-walk-order.md)
の 5 つめのうち、時刻を読めない有効な item があるのに止まらず、確認済みかを誤って判定したまま続ける向きである。

## テスト設計

技法は同値分割にする。結果は、実行の経路、判定に使う値の形、その値を持つ item の 3 つの因子で決まる。止める範囲は `fresh` と
同じなので、値の形の class は
[fresh は有効な item の判定に使う時刻を読めないとき、generated が無いとき、verified がリストでないときに、結果を出さずに exit code 2 で終わる](fresh-stops-on-unreadable-timestamps.md)
と揃えた。

読めない形の 5 つの class は、実行の経路の 2 つの class のそれぞれで、確認の対象でない有効な item に 1 つずつ持たせて展開する。
少なくとも 1 つは `draft` の item に持たせ、少なくとも 1 つは確認の対象の item でも展開する。読めない形の item を 2 本以上
置いた実行では、当たる item がすべて `errors[]` に並ぶことを、`<item>` を渡した `--json` の実行で確かめる。`deprecated` の
class は、読めない形の 1 つと組み、止まらずに記録できることを確かめる。
