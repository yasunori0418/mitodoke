---
id: "RISK-d540e9a3-d52e-48b4-905b-fd6fe7311d8d"
type: risk
name: "見直しの候補を見逃すか余分に挙げ、または再確認待ちや exit code に混ぜる"
description: "見直しの候補を見逃すか余分に挙げ、または再確認待ちや exit code に混ぜる"
likelihood: medium
impact: medium
level: medium
quality_characteristic: functional_suitability
section: freshness
status: stable
threatens:
  - "REQ-80056465-11e5-4d3c-8b1c-03c6a45d24dd"
  - "REQ-73e736ca-7c31-4c0a-9448-80fb29347f1d"
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:45:44+09:00"
---
# 見直しの候補を見逃すか余分に挙げ、または再確認待ちや exit code に混ぜる

## リスク

[fresh は、refines のほかの伝播する relation で上流が新しくなった下流を、見直しの候補として列挙する](../requirements/review-candidates-listed-by-fresh.md)
が破れ、見直しの候補を見逃すか余分に挙げるか、必須の確認と取り違えさせる懸念である。失敗の向きは次の 7 つある。

- `refines` のほかの組み込みの 6 つの relation か、伝播を宣言した独自の relation を辿らないか、`justifies`・peer の relation・
  宣言していない独自の relation を辿る
- `deprecated` の item を上流か下流として数える
- 直接の辺を越えて、上流の上流まで比べる
- 基準時刻を、再確認待ちの判定と違う規則で決める
- `refines` の上流だけが新しい item を候補に入れるか、`refines` のほかの上流だけが新しい item を再確認待ちに入れる
- 候補を item にするか、候補の有無で `fresh` の exit code を変えるか、`check` の結果に出す
- 候補の出力の形を誤る。下流の item の ID の順に並べないか、上流と relation の組を取りこぼすか、基準時刻より新しくない上流や
  `refines` の上流を並べるか、`file` を設定ファイルのあるディレクトリからの相対パスにしないか、候補が 0 件のときにキーか見出しを省く

[独自の relation は、見直しの候補を伝えるかを設定で宣言する](../requirements/staleness-propagation-declared-for-custom-relations.md)
への辺は、1 つめの向きのうち、独自の relation の側を指す。設定が宣言を受け付けないか、書かれた宣言を読まない懸念は
[独自の型・relation・フィールドを設定に書けないか、契約と見直しの候補の伝播が独自の定義に及ぶ範囲を誤る](custom-definitions-rejected-or-out-of-scope.md)
が持つ。[check・gap・fresh の item は契約と文書の組を単位とする](../requirements/result-item-unit.md) への辺は、6 つめの向きを指す。
再確認待ちの側で辿る relation や基準時刻を誤る懸念は
[基準時刻、辿る relation、直接の辺、deprecated の扱いを誤り、再確認待ちを見逃すか余分に報告する](stale-item-missed-or-overreported.md)
が持つ。

最も重い向きは、辿る relation を落として候補を見逃す向きで、この risk はこの向きで採点する。見逃した下流は一覧に出ないので、
誤りは表に出ない。候補を exit code に混ぜる向きは、`fresh` を使う CI が止まるので、利用者が気づく。

## 実現性

likelihood は medium とした。変わりやすさは低い。判定の規則は再確認待ちと同じで、違いは辿る relation の集合と、結果の置き場所
だけである。見逃しやすさは高い。見直しの候補を再確認待ちと分けて挙げることを確かめる CLI のテストは、まだ無い。

impact は medium とした。候補の見逃しは出荷物の誤動作だが、直した版で再実行すれば、候補は frontmatter の時刻から導き直される。

この採点は、`fresh` が見直しの候補を挙げるコードの無い時点のもので、実装が進んだら採点し直す。
