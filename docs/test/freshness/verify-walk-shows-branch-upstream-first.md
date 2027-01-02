---
id: "TC-46170d68-29a0-4aeb-9d34-b3b6097d09fe"
type: test_condition
name: "verify の対話は、選んだ枝の item を上流から順に表示する"
description: "verify の対話は、選んだ枝の item を上流から順に表示する"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-59e34329-93d8-4f98-bc15-b90fa3c3633c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T02:50:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:42:56+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:31+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:38+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T15:17:32+09:00"
---
# verify の対話は、選んだ枝の item を上流から順に表示する

## 検証のテーマ

[verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../../requirements/interactive-verification-walk.md)
のとおり、`verify` の対話が、人が選んだ枝の item を上流から順に表示し、下流の item を
その上流より先に表示しないことを確かめる。item の層は枝の根からたどる最も長い経路の長さで決まり、複数の
経路で届く item は 1 度だけ最も深い層で表示され、同じ層の中は ID の順に並ぶことも確かめる。

拾う失敗の向きは、
[verify が確認の問いを表示せずに記録するか、枝を上流から順にたどらない](../../risks/verify-skips-review-questions-or-walk-order.md)
の 3 つめの、選んだ枝の item を上流から順に表示しない向きである。

## テスト設計

技法は同値分割にする。表示の並びは要件の規則から 1 つに決まるので、規則の分かれ目になる枝の形を class に
分け、class ごとに test_case を起こせば足りる。どの枝の形も入力として有効なので、class はすべて有効にする。

因子の class は要件の仕様の 2 つめから 4 つめの項目から取った。因子は 2 つある。1 つは item への届き方で、
枝の根、1 本の経路、長さの等しい複数の経路、長さの違う複数の経路に分ける。長さの違う複数の経路で届く item は、
最も深い層で 1 度だけ表示されることを確かめる。もう 1 つは同じ層の item の数で、1 つと複数に分ける。複数の
ときは ID の順に並ぶことを確かめる。この class の test_case には、ID の順が name やパスの順と食い違う item を
選ぶ。
