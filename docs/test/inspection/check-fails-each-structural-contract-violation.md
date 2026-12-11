---
id: "TC-4b172d22-ab28-4310-8132-e794eaac2dd3"
type: test_condition
name: "check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない"
description: "check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-ebcb52c9-5184-4b17-b952-d92b097a5c54"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:03:52+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:03+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:36+09:00"
---

# check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない

## 検証のテーマ

`check` が、構造の契約の列挙の各項目の違反を、既定の強さで失敗の指摘にすることを確かめる。あわせて、
要件が違反でないと定めた形を違反にしないことを確かめる。

拾う失敗の向きは、[check が構造の契約の違反を見逃すか、deprecated の item に構造の契約を働かせない](../../risks/structural-violation-passes-check.md) が構造の契約の 14 項目ごとに挙げる見逃しである。項目は、
`sara check`（`solution` の `stale_after` の欠けを含む）、frontmatter の形、ID の置き場所、risk の `level` の導出、
`supersedes` の先、test_case の `covers` と `follows`（片方だけを持つ test_case）、宣言の無い frontmatter のキー、
OKF のキーの形と値（未来の時刻を含む）、OKF に重ねる制約（1 つの mapping の `verified`、`generated` と `status`
の欠け、`generated.by` が null かキーが欠けた item）、型と置き場所の一致、テスト設計の対の JSON（5 つの違反）
である。risk がほかの risk への参照で書く項目（`index.md` の差分、test_case とテスト資産の
1:1、テスト資産の重複）は、失敗の指摘にすることだけを 1 クラスずつ確かめる。拒む値の `generated.by` は
「OKF に重ねる制約」の項目に数えるが、値ごとのクラスは
[generated.by は空の値と二重引用符・バックスラッシュ・改行を含む値だけを、new の入力と check の既存の item で同じく拒む](../authoring/generated-by-rejects-only-empty-quote-backslash-newline.md)
が持つ。

## テスト設計

違反のそれぞれが独立した 1 つの判定で、違反の種類ごとに代表の item を 1 つ置けば足りるので、
equivalence_partitioning を選んだ。因子は、item の frontmatter と置き場所と、テスト設計の対の JSON の 2 つに
分けた。対の JSON は item でないファイルの違反なので、別の因子にした。違反のクラスは [検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md) の
列挙と、[OKF のキーは型を問わず受け付け、OKF v0.2 の形と値を検査する](../../requirements/okf-key-inspection.md)、[OKF の定義に重ねて、verified のリスト限定など 5 つの制約を検査する](../../requirements/constraints-on-top-of-okf.md)、[宣言の無い frontmatter のキーは構造の契約の違反とする](../../requirements/undeclared-frontmatter-keys.md)、[test_case は covers と follows をそれぞれ 1 本以上持たなければならない](../../requirements/test-case-link-contract.md)、[item の置き場所は、設定に持つ型ごとの置き場所と一致しなければならない](../../requirements/type-locations-in-config.md)、[level の導出表は設定で変えられ、設定が無ければ既定の表を使う](../../requirements/risk-matrix-configuration.md)、
[テスト設計の対の JSON は、test_condition との対と Schema への適合を構造の契約として検査する](../../requirements/test-design-json-pair.md) から取った。ID の置き場所の違反は、frontmatter の `id` と relation のリストの外に書いたフル ID、H1 見出しに書いたフル ID、
コードスパンかコードブロックの中に書いたフル ID、リンク文字列かリンク先のパスに書いたフル ID、8 文字の省略形、
独自の型の接頭辞のフル ID の 6 つのクラスに分けた。違反でないクラスは、既存の item の `description` の欠け、`generated.at` より前の
`verified` の要素、小数の秒か Z を持つ時刻、その型が宣言していない OKF のキー、省略形の形に当たらない ID に似た文字列、item でないファイルに書いた ID のように、要件が違反にしないと定めた形から取った。
`generated.by` が null かキーが欠けた item のクラスは、[OKF の定義に重ねて、verified のリスト限定など 5 つの制約を検査する](../../requirements/constraints-on-top-of-okf.md) の「`generated` は `by` と `at` を持つ」から
取り、この要件の違反として 1 件だけ数える。
