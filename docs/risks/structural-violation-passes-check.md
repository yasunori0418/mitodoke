---
id: "RISK-ebcb52c9-5184-4b17-b952-d92b097a5c54"
type: risk
name: "check が構造の契約の違反を見逃すか、deprecated の item に構造の契約を働かせない"
description: "check が構造の契約の違反を見逃すか、deprecated の item に構造の契約を働かせない"
likelihood: high
impact: medium
level: high
quality_characteristic: functional_suitability
section: inspection
status: stable
threatens:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-3fbd69bb-e638-40c2-b586-521e702b31d3"
  - "REQ-d740fa25-bd04-4f84-847f-1f9c842f72d4"
  - "REQ-9c54aa84-e2db-42d7-87af-f1fec5c64a63"
  - "REQ-3f258649-995e-404f-8bda-52fba8c0281d"
  - "REQ-5c52b41a-9015-4c68-8143-b813f13064fa"
  - "REQ-a69187a5-ad91-4cee-bf29-efa34e79f812"
  - "REQ-cfa09935-9066-433a-a3ef-05ca83ad9a22"
  - "REQ-98f5e2b0-42ca-42b6-a52c-d29c60d0a436"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T20:24:26+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:52:59+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T22:03:13+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:28:43+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:20:30+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:20:12+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:56:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:34:39+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:05+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:29:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:27+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:41:05+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:58+09:00"
---
# check が構造の契約の違反を見逃すか、deprecated の item に構造の契約を働かせない

## リスク

`check` が構造の契約の違反を見逃し、違反を持つ item を通す懸念である。
[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../requirements/default-inspection-strength.md)
は構造の契約を閉じた列挙で定め、test_case とテスト資産の 1:1 を除いて `deprecated` の item にも働かせることを
求める。見逃しの向きは、列挙の 14 項目のそれぞれにある。

- `sara check`: sara の検査が報告する違反と、`solution` の空の文字列の `stale_after` を通す
- frontmatter の形: 形の違う `generated` か `verified` の要素と、宣言の型と合わないフィールドか relation の値を通す
- ID の置き場所: frontmatter の `id`、relation、item を指すフィールドの値の外に書いたフル ID（H1 見出しと YAML のコメントを
  含む）、8 文字の省略形、独自の型の接頭辞の ID（UUIDv7 の ID を含む）を通す
- test_case とテスト資産の 1:1: 主に
  [テスト資産の一覧の重複、除外、種別を読み誤り、test_case との 1:1 と対応表が狂う](test-asset-inventory-misread.md)
  が受け持つ
- risk の `level` の導出: [level の導出表は設定で変えられ、設定が無ければ既定の表を使う](../requirements/risk-matrix-configuration.md)
  の導出表と合わない `level` と、追加した軸の値を持たない risk を通す
- `supersedes` の先が `deprecated` であること: `deprecated` でない ADR を指す `supersedes` を、古い ADR の側に
  `superseded_by` で書いたものを含めて通す
- `index.md` の差分: 主に
  [index の見出しと並びが置き場所と区分の表と食い違うか、--check が差分を見逃す](index-generation-or-check-wrong.md)
  が受け持つ
- test_case の `covers` と `follows`: [test_case は covers と follows をそれぞれ 1 本以上持たなければならない](../requirements/test-case-link-contract.md)
  に反し、sara の検査が通す、どちらか 1 本だけの test_case を通す
- 宣言の無い frontmatter のキー: [宣言の無い frontmatter のキーは構造の契約の違反とする](../requirements/undeclared-frontmatter-keys.md)
  に反し、ほかの型だけで宣言されたフィールドと relation を含む、宣言の無いキーを通す。値が null のもの（値を書かないキーを含む）を
  キーが無いのと同じに扱って通す向きを含む
- OKF のキーの形と値: [OKF のキーは型を問わず受け付け、OKF v0.2 の形と値を検査する](../requirements/okf-key-inspection.md)
  に反し、`sources` の `resource` の欠けと空の `verified` の `by` を含む、OKF のキーの形と値の違反と、未来の時刻を通す
- OKF に重ねる制約のうち構造の契約として検査するもの:
  [OKF の定義に重ねて 5 つの制約を持つ](../requirements/constraints-on-top-of-okf.md)
  に反し、1 つの mapping の `verified`、`generated` の欠け、`generated` か `verified` の要素の `by` か `at` が null か
  キーが欠けた item を通す。`status` の欠けは読み飛ばしになるので含めない。この項目に数える
  [generated.by は自由な文字列とし、空の値と引用符・バックスラッシュ・改行を含む値だけを拒む](../requirements/generated-by-format.md)
  の、既存の item の拒む値も通す
- 型と置き場所の一致: [item の置き場所は、設定に持つ型ごとの置き場所と一致しなければならない](../requirements/type-locations-in-config.md)
  に反し、型と置き場所の不一致を通す。置き場所の下のサブディレクトリにある item を含む
- テスト資産の重複: 主に
  [テスト資産の一覧の重複、除外、種別を読み誤り、test_case との 1:1 と対応表が狂う](test-asset-inventory-misread.md)
  が受け持つ
- テスト設計の対の JSON: [テスト設計の対の JSON は、test_condition との対と Schema への適合を構造の契約として検査する](../requirements/test-design-json-pair.md)
  に反し、孤立した JSON、JSON の欠け、`technique` の不一致、JSON として読めないファイル、Schema に合わない
  JSON（同じキーが 2 回ある JSON を含む）を通す

逆に、違反でないと定めた形を違反にする向きもある。逆向きの名前や文字列 1 つで書いた relation、反対の側にだけ書いた `covers` と
`follows`、任意のキーの null、item を指すフィールドのフル ID、UUID を持たない ID の形の型の `id` などである。sara-core と `new` が
受け付けた item で `check` が失敗し、適用先の CI が止まる。

最も重い向きは、`deprecated` の item に構造の契約を働かせない向きで、この risk はこの向きで採点する。
`gap` と `fresh` が `deprecated` の item を数えないことに引きずられて、`check` も外すと、`deprecated` の
item の壊れた frontmatter はどの検査にも掛からない。違反を見逃した `check` は exit code 0 で終わるので、
誤りは表に出ない。

## 実現性

likelihood は high とした。変わりやすさは高い。構造の契約は 14 項目あり、`deprecated` を外す `gap` と
`fresh` とは逆の扱いをし、拒む値の判定を `new` と共有する。見逃しやすさも高い。写した契約テストのうち
`dev/tests/okf-frontmatter.sh` は OKF のキーの形・未来の時刻・リストでない `verified`・`generated` の欠けを、
`dev/tests/risk-matrix.sh` は `level` の導出を確かめている。宣言の無いキー、`covers` と `follows` の両方、
型と置き場所の一致は、どの契約テストも確かめていない。`deprecated` の item を違反の側に置いたフィクスチャも
無い。

impact は medium とした。見逃した違反は出荷物の誤動作だが、検査を直して再実行すれば見つかる。

この採点は CLI のコードが無い時点での読み替えによるもので、実装が進んだら採点し直す。
