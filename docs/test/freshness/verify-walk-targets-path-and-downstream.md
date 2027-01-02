---
id: "TC-93c915de-0db0-4496-b9cc-59217054a27a"
type: test_condition
name: "verify の確認の対象は根から選んだ item までの経路と下流のすべてで、伝播する relation のすべてをたどり、deprecated の item を経由してしか届かない item を外す"
description: "verify の確認の対象は根から選んだ item までの経路と下流のすべてで、伝播する relation のすべてをたどり、deprecated の item を経由してしか届かない item を外す"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-59e34329-93d8-4f98-bc15-b90fa3c3633c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T02:50:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:15+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:46+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T15:17:48+09:00"
---
# verify の確認の対象は根から選んだ item までの経路と下流のすべてで、伝播する relation のすべてをたどり、deprecated の item を経由してしか届かない item を外す

## 検証のテーマ

[verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../../requirements/interactive-verification-walk.md)
のとおり、`verify` の対話が、根の `solution` から子の item を 1 段ずつ選ばせ、どの段でも枝を決められる
ことを確かめる。確認の対象が根から選んだ item までの経路の item と、選んだ item の下流のすべての item であること、
子の item を伝播する relation のすべて（組み込みの 7 つと、設定で伝播を宣言した独自の relation）でたどること、`status` が `deprecated` の item を経由してしか届かない
item を確認の対象にも候補にもしないことも確かめる。

拾う失敗の向きは、
[verify が確認の問いを表示せずに記録するか、枝を上流から順にたどらない](../../risks/verify-skips-review-questions-or-walk-order.md)
の 4 つめの、起点の型、起点の一覧、枝の範囲を誤る向きのうち、枝の範囲に当たる部分である。

## テスト設計

技法は同値分割にする。確認の対象は要件の規則から 1 つに決まるので、規則の分かれ目を class に分け、class ごとに
test_case を起こせば足りる。どの class も入力として有効なので、class はすべて有効にする。

因子は 3 つある。1 つは枝を決める段で、根で決める、途中の段で決める、子の無い item まで降りるに分ける。1 つは
子の item をたどる relation で、組み込みの relation と、設定で伝播を宣言した独自の relation に分ける。再確認待ちの
判定は `refines` だけを辿るので、組み込みの relation の class では `refines` のほかの relation も選び、判定に使う relation と
取り違えていないことを確かめる。もう 1 つは
item への届き方で、有効な item だけを経由して届く、`deprecated` の item を経由してしか届かない、`deprecated` の
item を経由する経路と有効な item だけの経路の両方で届くに分ける。両方で届く item は確認の対象に含まれる。
途中の段で決める test_case では、経路の上の item が、選んだ item の下流でない子を持つように選び、その子が
確認の対象に入らないことを確かめる。
