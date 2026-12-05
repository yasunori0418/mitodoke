---
id: "TC-1ee1d475-3141-40e5-a3d4-23939910c880"
type: test_condition
name: "verify は solution と use_case に人の確認を記録する前に、その型を指す quality の確認の問いをすべて表示し、答えをグラフに書かない"
description: "verify は solution と use_case に人の確認を記録する前に、その型を指す quality の確認の問いをすべて表示し、答えをグラフに書かない"
technique: combinatorial
status: stable
mitigates:
  - "RISK-59e34329-93d8-4f98-bc15-b90fa3c3633c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:43:46+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:42:46+09:00"
---
# verify は solution と use_case に人の確認を記録する前に、その型を指す quality の確認の問いをすべて表示し、答えをグラフに書かない

## 検証のテーマ

[verify は、solution と use_case の確認を記録する前に確認の問いを表示する](../../requirements/verify-shows-review-questions.md)
のとおり、`verify` が `solution` と `use_case` に人の確認を記録する前に、`review_question_for` がその型を
指す `quality` の確認の問いを、適用先の製品が足した問いも含めてすべて表示し、答えをグラフに書かないことを
確かめる。

拾う失敗の向きは、
[verify が確認の問いを表示せずに記録するか、枝を上流から順にたどらない](../../risks/verify-skips-review-questions-or-walk-order.md)
の 1 つめ（問いを表示せずに記録するか、適用先の製品が足した問いを表示しない）と 2 つめ（問いの答えを
グラフに書く）である。risk はこの 1 つめの向きで採点している。

## テスト設計

技法は組み合わせテストにする。問いの表示は、記録する item の型、実行の経路、solution と use_case のそれぞれを指す確認の問いの数の
3 つの因子で決まり、どの 2 つの因子の組み合わせでも表示の漏れが起きうるので、ペアワイズで組み合わせを選ぶ。

- 記録する item の型: 要件の仕様の 1 つめの項目から取った。問いを表示しない側の代表に「それ以外の型」を置く。
  `review_question_for` が指せるのは `solution` と `use_case` だけなので、「それ以外の型」では、グラフに
  `solution` と `use_case` を指す問いがあっても表示しないことを確かめる
- 実行の経路:
  [サブコマンドは init・new・gap・fresh・index・matrix・model・verify・export・check とする](../../requirements/subcommand-set.md)
  の verify と、
  [item を指定しない verify は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../../requirements/interactive-verification-walk.md)
  から取った
- solution と use_case のそれぞれを指す確認の問いの数: 要件の「適用先の製品が足した問いも表示する」から取った
