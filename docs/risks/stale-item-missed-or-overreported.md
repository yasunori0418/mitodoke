---
id: "RISK-7c88c702-81f4-4424-b82a-ff9f3e978a7a"
type: risk
name: "基準時刻、辿る relation、直接の辺、deprecated の扱いを誤り、再確認待ちを見逃すか余分に報告する"
description: "基準時刻、辿る relation、直接の辺、deprecated の扱いを誤り、再確認待ちを見逃すか余分に報告する"
likelihood: medium
impact: medium
level: medium
quality_characteristic: functional_suitability
section: freshness
status: stable
threatens:
  - "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
  - "REQ-73e736ca-7c31-4c0a-9448-80fb29347f1d"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-03T00:03:44+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:02:06+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:42:27+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:02:56+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:29+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:29:00+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:43+09:00"
---
# 基準時刻、辿る relation、直接の辺、deprecated の扱いを誤り、再確認待ちを見逃すか余分に報告する

## リスク

[refines で指す上流の generated.at が下流の基準時刻より新しければ、下流を再確認待ちとして報告する](../requirements/staleness-judgement.md)
が破れ、再確認待ちを見逃すか余分に報告する懸念である。失敗の向きは次の 6 つある。

- 基準時刻に、`generated.at` 以降の `verified[].at` か `human:` 以外の actor の `verified` を数えず、
  余分に報告する
- `refines` を辿らないか、`refines` のほかの組み込みの relation を辿る
- 直接の辺を越えて、上流の上流まで比べる
- `deprecated` の item を上流か下流として数える
- 独自の型の item が張る `refines` の辺を辿らないか、伝播を宣言した独自の relation を辿る
- 再確認待ちの item に添える上流を誤る。基準時刻より新しくない上流か、`refines` でない relation の上流を添えるか、上流と relation の組を
  取りこぼすか、たどった relation の名前か上流の `generated.at` の値を誤るか、上流を ID の順に並べない

[独自の relation は、見直しの候補を伝えるかを設定で宣言する](../requirements/staleness-propagation-declared-for-custom-relations.md)
への辺は、5 つめの向きのうち、伝播を宣言した独自の relation を再確認待ちの判定でも辿る向きを指す。独自の relation の
宣言は、見直しの候補だけを伝える。設定が独自の relation ごとの伝播の宣言を受け付けないか、書かれた宣言を読まない懸念は
[独自の型・relation・フィールドを設定に書けないか、契約と見直しの候補の伝播が独自の定義に及ぶ範囲を誤る](custom-definitions-rejected-or-out-of-scope.md)
が持つ。見直しの候補の側で辿る relation や出力を誤る懸念は
[見直しの候補を見逃すか余分に挙げ、または再確認待ちや exit code に混ぜる](review-candidate-missed-or-mixed-with-stale.md)
が持つ。

最も重い向きは、`refines` の辺を辿らずに再確認待ちを見逃す向きで、この risk は
この向きで採点する。見逃した下流は報告に出ないので、誤りは表に出ない。`deprecated` の上流を
数えて余分に報告する向きは、利用者が読めば誤りと分かる。`gap` の側で `deprecated` の item と辺を数え誤る
懸念は
[gap が deprecated の item や片方の端が deprecated の辺を数え、欠けを見逃すか余分に報告する](gap-miscounts-valid-items-and-edges.md)
が持ち、時刻を文字列として比べる懸念は
[時刻を文字列として比べるか、受け付ける書式を取りこぼし、検査と書き込みで時刻の扱いが食い違う](timestamp-misread-or-compared-as-string.md)
が持つ。

## 実現性

likelihood は medium とした。変わりやすさは低い。採点した向きの規則は、`refines` の辺を辿り、
relation を宣言している item を下流とすることだけで、分岐を持たない。見逃しやすさも低い。写した
`dev/tests/sara-fresh.sh` は、`refines` の下流だけを再確認待ちに、ほかの 6 つの relation の下流を見直しの候補に挙げること、
`justifies` と `depends_on` を辿らないこと、`generated.at` の前後の `verified`、`deprecated` の上流と下流、UTC オフセットの違う時刻を確かめている。
採点していない独自の relation の宣言は確かめていない。両方が低いときは low とする読み替えの規則に当てると
low になる。それでも medium としたのは、同じ判定を `fresh` と `check` が共有し、基準時刻、
直接の辺、`deprecated` の扱いを見直しの候補の判定とも揃えるので、辺を再確認待ちと見直しの候補に振り分ける
処理の変更を、`refines` の辺を辿る処理も受けるためである。

impact は medium とした。誤った再確認待ちの報告は出荷物の誤動作だが、直した版で再実行すれば回復できる。

この採点は CLI のコードが無い時点での読み替えによるもので、実装が進んだら採点し直す。
