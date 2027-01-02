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
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T06:23:38+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:42:46+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:21+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:33+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T15:17:22+09:00"
---
# verify は solution と use_case に人の確認を記録する前に、その型を指す quality の確認の問いをすべて表示し、答えをグラフに書かない

## 検証のテーマ

[verify は、solution と use_case の確認を記録する前に確認の問いを表示する](../../requirements/verify-shows-review-questions.md)
のとおり、`verify` が `solution` と `use_case` に人の確認を記録する前に、`review_question_for` がその型を
指す `quality` の確認の問いを、適用先の製品が足した問いも含めてすべて表示し、答えをグラフに書かないことを
確かめる。問いとして表示する範囲が `quality` の本文の最初の「## 仕様」節の中身（節が無ければ H1 を含む本文の全体）
であること、複数の問いを `quality` の ID の順に続けること、その型を指す `quality` が無ければ問いを表示せずに
記録できること、`status` が `deprecated` の `quality` の問いを表示しないこと、問いを対話では標準出力に、`<item>` を渡した実行では
標準エラーに出すこと、コメントのエディタの初期の文面に表示した問いを `#` で始まる行として載せることも確かめる。

拾う失敗の向きは、
[verify が確認の問いを表示せずに記録するか、枝を上流から順にたどらない](../../risks/verify-skips-review-questions-or-walk-order.md)
の 1 つめ（問いを表示せずに記録するか、適用先の製品が足した問いを表示しないか、問いとして表示する範囲や並びを
誤る）と 2 つめ（問いの答えをグラフに書く）である。risk はこの 1 つめの向きで採点している。

## テスト設計

技法は組み合わせテストにする。問いの表示は、記録する item の型、実行の経路、solution と use_case のそれぞれを指す確認の問いの数、
問いの `quality` の本文の形の 4 つの因子で決まり、どの 2 つの因子の組み合わせでも表示の漏れが起きうるので、ペアワイズで組み合わせを選ぶ。

- 記録する item の型: 要件の仕様の 1 つめの項目から取った。問いを表示しない側の代表に「それ以外の型」を置く。
  `review_question_for` が指せるのは `solution` と `use_case` だけなので、「それ以外の型」では、問いの数が 1 つ以上の
  組み合わせで、グラフに `solution` と `use_case` を指す問いがあっても表示しないことを確かめる
- 実行の経路:
  [サブコマンドは init・new・gap・fresh・index・matrix・model・verify・keep・export・check とする](../../requirements/subcommand-set.md)
  の verify と、
  [verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../../requirements/interactive-verification-walk.md)
  から取った
- solution と use_case のそれぞれを指す確認の問いの数: 要件の「適用先の製品が足した問いも表示する」と、
  問いの並びと問いが無いときの項目から取った。複数の水準の test_case には、`quality` の ID の順が、`.md` を含めた
  ファイル名のバイト順とも、`.md` を除いた slug の順とも食い違う 2 本を選ぶ。0 の水準では、問いを表示せずに記録できることを確かめる。
  0 と複数の水準には、その型を指す `deprecated` の `quality` もあるグラフを含め、その問いを表示しないことを確かめる
- 問いの `quality` の本文の形: 要件の問いとして表示する範囲の 2 つの項目から取った。「## 仕様」節が 1 つで後ろに
  別の `##` の節がある、「## 仕様」節が 2 つある、「## 仕様」節が本文の末尾まで続く、「## 仕様」節が無いの 4 つに
  分ける。節を持つ水準の test_case には、節の中に小節と前後の空行を持つ `quality` を選ぶ。本文の形と、記録する
  item の型・実行の経路・問いの数の各水準との組は、型が `solution` か `use_case` で問いの数が 1 つか複数の
  組み合わせ（問いを表示する組み合わせ）の中で選ぶ。それ以外の組み合わせでは本文の形を問わない

コメントのエディタの初期の文面には、どの組み合わせでも、item のパスが `#` で始まる行として載ることを期待にする。
文面は、`editor_command` のある設定で、対話で記録すると選んだ item と、
`-e` を付けて渡した item で確かめる。問いを表示する
組み合わせでは、表示した問いが `#` で始まる行として載ることを期待にする。問いを表示しない組み合わせ（それ以外の型と、
問いの数が 0 の水準）では、エディタに問いの行を載せないことを期待にする。
