---
id: "RISK-59e34329-93d8-4f98-bc15-b90fa3c3633c"
type: risk
name: "verify が確認の問いを表示せずに記録するか、枝を上流から順にたどらない"
description: "verify が確認の問いを表示せずに記録するか、枝を上流から順にたどらない"
likelihood: medium
impact: medium
level: medium
quality_characteristic: functional_suitability
section: freshness
status: stable
threatens:
  - "REQ-73949e27-20a9-4df4-9265-a7d7048d22fe"
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
  - "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T15:14:45+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:01:56+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:52:21+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:02:34+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:57+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:24+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T15:17:16+09:00"
---
# verify が確認の問いを表示せずに記録するか、枝を上流から順にたどらない

## リスク

`verify` が、人が確認するときに見るべきものを見せないまま記録させる懸念である。失敗の向きは次の 6 つある。

- [verify は、solution と use_case の確認を記録する前に確認の問いを表示する](../requirements/verify-shows-review-questions.md)
  が破れ、確認の問いを表示せずに記録するか、適用先の製品が足した問いを表示しないか、問いとして表示する範囲や並びを
  誤るか、`status` が `deprecated` の `quality` の問いを表示する。`mitodoke verify <item>` には入力待ちが無いので、
  人が問いを読んだかは確かめない
- 同じ要件が破れ、問いの答えをグラフに書く
- [verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md)
  が破れ、選んだ枝の item を上流から順に表示しない
- 同じ要件が破れ、起点の型、起点の一覧、枝の範囲を誤る。起点に 3 つの型を出さないか、確認の対象が残る
  `solution` を根の候補に出さないか、`adr` と
  `ubiquitous_term` の一覧をファイル名の順に並べないか、根から選んだ item までの経路と下流のすべてを対象に
  しないか、`deprecated` の item を経由してしか届かない item を対象や候補にする
- 同じ要件が破れ、確認済みの item を表示するか一覧に出すか、下に確認の対象が残る確認済みの item を枝の候補に
  出さないか、`deprecated` の item を出すか、確認済みの印を付け誤る。
  [verify は端末での人の入力があるときだけ人の確認を記録する](../requirements/human-verification-recording.md)
  の拒む条件が破れ、時刻を読めない有効な item があるのに止まらず、確認済みかを誤って判定したまま続ける向きを含む
- [verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md)
  が破れ、ビューアの設定が無いときに item の中身を表示しないか、エディタの設定が無いときに記録できないか、
  設定が無いことを対話の前に警告しない

最も重い向きは、確認の問いを表示せずに記録する向きで、この risk はこの向きで採点する。記録は人の確認と
して残るが、確認の問いに照らした確認ではないので、記録の重みが下がったことは表に出ない。下流を先に
表示する向きは、上流の確認を前提にできないまま下流を確認させる。誤った item に確認を書く懸念は
[verify が frontmatter を壊すか、不正な識別子や誤った item に確認を書く](verify-corrupts-item-or-writes-wrong-record.md)
が持つ。

## 実現性

likelihood は medium とした。変わりやすさは高い。問いは型ごとに `quality` の `review_question_for` から
読み、適用先の製品が足した問いを含め、表示は solution と use_case に限る。記録は item を指定する実行と
対話の実行の 2 つの経路を持つ。見逃しやすさは低い。`verify` の受け入れテストが 2 つの経路のどちらでも、
solution と use_case の問いを記録の前に出し、ほかの型では出さないことを確かめている。問いとして表示する範囲、
同じ型を指す複数の問いの ID の順の並び、`deprecated` の `quality` の問いを出さないこと、問いを持つ `quality` が
無い型の記録、エディタに載せる問いも、2 つの経路で確かめている。対話では、選んだ枝の経路と下流を、根からの最も長い
経路の長さの順に表示すること、起点の型の選択と一覧、`deprecated` を経由してしか届かない item を外すこと、
確認済みの item の扱いと印、ビューアとエディタの設定が無いときの動作と警告を確かめている。

impact は medium とした。問いを見ずに書かれた確認は確認の質を下げるが、問いを見て確認し直せば記録を
足せる。

`verify` ができたあとに採点を見直し、likelihood は medium のままとした。見逃しやすさは受け入れテストで下がったが、
問いの読み取りと 2 つの記録の経路に分岐が多く、変わりやすさは高いままのためである。
