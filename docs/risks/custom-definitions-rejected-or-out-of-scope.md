---
id: "RISK-a13b5a14-d002-403c-8aed-fd1409fd6350"
type: risk
name: "独自の型・relation・フィールドを設定に書けないか、契約と見直しの候補の伝播が独自の定義に及ぶ範囲を誤る"
description: "独自の型・relation・フィールドを設定に書けないか、契約と見直しの候補の伝播が独自の定義に及ぶ範囲を誤る"
likelihood: high
impact: medium
level: high
quality_characteristic: flexibility
section: config-model
status: stable
threatens:
  - "REQ-26df91d3-8166-4192-9b78-7b4b82c306c8"
  - "REQ-fe865691-be47-4ddf-b878-01fc88c0a549"
  - "REQ-73e736ca-7c31-4c0a-9448-80fb29347f1d"
  - "REQ-5c52b41a-9015-4c68-8143-b813f13064fa"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:50:31+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:52:03+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:28:31+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:34+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:33:26+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:29:05+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:13+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:48+09:00"
---
# 独自の型・relation・フィールドを設定に書けないか、契約と見直しの候補の伝播が独自の定義に及ぶ範囲を誤る

## リスク

適用先の製品が独自の型・relation・フィールドを定義したときに、mitodoke がそれを受け付けないか、扱う範囲を
誤る懸念である。失敗の向きは次の 4 つある。

- [設定ファイルは YAML の mitodoke.yaml とする](../requirements/config-file-format.md): 組み込む版の sara-core が
  model.yaml として受け付ける書き方（YAML のタグ、アンカー、エイリアスを含む）の一部を `mitodoke.yaml` に書けない。
  文字列の欄に引用符の無い数値・真偽値・null を書けないことは、要件が定めた規則なので、この向きに含めない
- [検査が独自の型に及ぶ範囲を、全型に働く契約と組み込みの型だけに働く契約に分ける](../requirements/inspection-scope-for-custom-types.md):
  組み込みの名前を条件に持つ契約を独自の型に働かせるか、それ以外の契約を独自の型に働かせない。生成したモデルの
  独自の型に `status` か `stale_after` のフィールドが無く、これらを条件に持つ契約が働かない場合を含む。
  UUIDv4 でない ID の形の独自の型で、UUIDv7 の ID の置き場所を見逃すか、連番や日付の形の正しい `id` を違反にする場合も含む
- [独自の relation は、見直しの候補を伝えるかを設定で宣言する](../requirements/staleness-propagation-declared-for-custom-relations.md):
  設定が独自の relation ごとの伝播の宣言を受け付けないか、書かれた宣言を読まない
- [item の置き場所は、設定に持つ型ごとの置き場所と一致しなければならない](../requirements/type-locations-in-config.md):
  独自の型の置き場所を設定から読まず、一致の検査や index の見出しから漏らす。置き場所を設定に持たない独自の型の item を、
  `new` が拒む場所にあっても違反にしないか、`new` が書ける場所にあるのに違反にする場合を含む

最も重い向きは、独自の定義に契約が働かず、違反や見直しの候補を見逃す向きで、この risk はこの向きで採点する。
働かない契約は何も報告しないので、誤りは表に出ない。

## 実現性

likelihood は high とした。変わりやすさは高い。YAML のタグを含む書き方のすべて、契約ごとの範囲の振り分け、
relation ごとの伝播の宣言、型ごとの置き場所と、独自の定義に関わる分岐が多い。見逃しやすさも高い。
独自の定義の書き方、伝播の宣言と型ごとの置き場所の読み取り、独自の型の `status` と `stale_after` の生成は、単体の
テストが確かめている。採点の基準にした向きは、契約が独自の型に及ぶ範囲を `check` の受け入れテストが代表の契約で、
再確認待ちの伝播を `fresh` の受け入れテストが伝播を宣言した独自の relation と宣言していないもので、確かめている。

impact は medium とした。独自の定義での見逃しは出荷物の誤動作だが、直した版で再実行すれば回復できる。

`check` と `fresh` ができたあとに採点を見直し、likelihood は high のままとした。`check` の受け入れテストが確かめるのは
代表の契約で、独自の型に及ぶ契約のすべてではないためである。
