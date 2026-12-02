---
id: "TC-46170d68-29a0-4aeb-9d34-b3b6097d09fe"
type: test_condition
name: "item を指定しない verify は、選んだ枝の item を上流から順に表示する"
description: "item を指定しない verify は、選んだ枝の item を上流から順に表示する"
status: stable
mitigates:
  - "RISK-59e34329-93d8-4f98-bc15-b90fa3c3633c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:26:24+09:00"
---
# item を指定しない verify は、選んだ枝の item を上流から順に表示する

## 検証のテーマ

[item を指定しない verify は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../../requirements/interactive-verification-walk.md)
のとおり、item を指定しない `verify` が、人が選んだ枝の item を上流から順に表示し、下流の item を
その上流より先に表示しないことを確かめる。

拾う失敗の向きは、
[verify が確認の問いを表示せずに記録するか、枝を上流から順にたどらない](../../risks/verify-skips-review-questions-or-walk-order.md)
の 3 つめの、選んだ枝の item を上流から順に表示しない向きである。上流と下流の関係に無い item どうしの順と、
複数の経路で届く item の位置は要件が決めていないので、この test_condition では確かめない。
