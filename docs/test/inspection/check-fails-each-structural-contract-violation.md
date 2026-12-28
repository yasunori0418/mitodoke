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
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T12:27:39+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:03+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:36+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:44+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:41:11+09:00"
---

# check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない

## 検証のテーマ

`check` が、構造の契約の列挙の各項目の違反を、既定の強さで失敗の指摘にすることを確かめる。あわせて、
要件が違反でないと定めた形を違反にしないことを確かめる。

拾う失敗の向きは、[check が構造の契約の違反を見逃すか、deprecated の item に構造の契約を働かせない](../../risks/structural-violation-passes-check.md) が構造の契約の 14 項目ごとに挙げる見逃しである。項目は、
`sara check`（`solution` の空の文字列の `stale_after` を含む）、frontmatter の形、ID の置き場所、risk の `level` の導出、
`supersedes` の先、test_case の `covers` と `follows`（片方だけを持つ test_case）、宣言の無い frontmatter のキー、
OKF のキーの形と値（未来の時刻を含む）、OKF に重ねる制約（1 つの mapping の `verified`、`generated` の
欠け、`generated` か `verified` の要素の `by` か `at` が null かキーが欠けた item）、型と置き場所の一致、テスト設計の対の JSON（5 つの違反）
である。risk がほかの risk への参照で書く項目（`index.md` の差分、test_case とテスト資産の
1:1、テスト資産の重複）は、失敗の指摘にすることだけを 1 クラスずつ確かめる。拒む値の `generated.by` は
「OKF に重ねる制約」の項目に数えるが、値ごとのクラスは
[generated.by は空の値と二重引用符・バックスラッシュ・改行を含む値だけを、new の入力と check の既存の item で同じく拒む](../authoring/generated-by-rejects-only-empty-quote-backslash-newline.md)
が持つ。

## テスト設計

違反のそれぞれが独立した 1 つの判定で、違反の種類ごとに代表の item を 1 つ置けば足りるので、
equivalence_partitioning を選んだ。因子は、item の frontmatter と置き場所と、テスト設計の対の JSON の 2 つに
分けた。対の JSON は item でないファイルの違反なので、別の因子にした。違反のクラスは [検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md) の
列挙と、[OKF のキーは型を問わず受け付け、OKF v0.2 の形と値を検査する](../../requirements/okf-key-inspection.md)、[OKF の定義に重ねて 5 つの制約を持つ](../../requirements/constraints-on-top-of-okf.md)、[宣言の無い frontmatter のキーは構造の契約の違反とする](../../requirements/undeclared-frontmatter-keys.md)、[test_case は covers と follows をそれぞれ 1 本以上持たなければならない](../../requirements/test-case-link-contract.md)、[item の置き場所は、設定に持つ型ごとの置き場所と一致しなければならない](../../requirements/type-locations-in-config.md)、[level の導出表は設定で変えられ、設定が無ければ既定の表を使う](../../requirements/risk-matrix-configuration.md)、
[テスト設計の対の JSON は、test_condition との対と Schema への適合を構造の契約として検査する](../../requirements/test-design-json-pair.md) から取った。ID の置き場所の違反は、frontmatter の `id` と relation と `item_ref` のフィールドの値の外に書いたフル ID、H1 見出しに書いた
フル ID、コードスパンかコードブロックの中に書いたフル ID、リンク文字列かリンク先のパスに書いたフル ID、8 文字の省略形、
独自の型の接頭辞のフル ID、UUIDv7 の ID の形を持つ独自の型の ID、YAML のコメントに書いたフル ID の 8 つのクラスに分けた。

違反でないクラスは、要件が違反にしないと定めた形から取った。既存の item の `description` の欠け、`generated.at` より前の
`verified` の要素、逆向きの名前のキー、文字列 1 つの relation、反対の側にだけ書いた `covers` と `follows`、任意のキーの null、
OKF のキーの中の定義に無いキーなどである。

`status` の欠けは読み飛ばしになるので、クラスにしない。[ファイルの読み飛ばしとモデルを読めないことは強さの設定に依らず読み込みの前提として扱われ、sara check の項目の違反は gap・fresh・verify を止め、欠けたグラフのまま検査も書き込みも進まない](../foundation/unreadable-input-stops-processing.md) が持つ。

次の形は、クラスにせずに、当たるクラスの展開で選ぶ。

- 「OKF のキーの形の違反」では、`sources` の要素の `resource` の欠けを選ぶ
- 「generated か generated.at の欠け」と「by か at が欠けた verified の要素」では、キーの欠けに加えて、値が null のものを選ぶ
- 「OKF のキーの値の違反」では、`verified` の要素の空の `by` と、`sources` の時刻の書式の誤りと、`solution` でない型の空の文字列の
  `stale_after` を選ぶ
- 「宣言の型と合わないフィールドか relation の値」では、任意のフィールドの値から選び、列の中の null も選ぶ。必須のフィールドの型違いと
  enum の一覧に無い値は、読み飛ばしになるので選ばない
- 「ほかの型だけで宣言されたフィールドか relation」では、`requirement` に書いた `supersedes` のように、sara-core が受け付けて辺を
  作る relation も選ぶ。`requirement` に書いた `covers` も選び、宣言の無いキーと不正な relation の両方の契約に違反が出て、
  その値のフル ID が ID の置き場所の違反にならないことを確かめる
- 「宣言の無いキー」では、値が null のキー（`foo: ~` と、値を書かない `foo:`）も選ぶ
- 「型ごとの置き場所の直下に無い item」では、置き場所の下のサブディレクトリにある item を選ぶ
- 「deprecated でない supersedes の先」では、古い ADR の側に `superseded_by` で書いた辺を選ぶ
- 「違反の無い item」では、どの ADR からも `supersedes` で指されない `deprecated` の ADR を選ぶ
- 「frontmatter の id と relation と item_ref のフィールドの値の外に書いたフル ID」では、前に文字が続くフル ID を選ぶ
- 「8 文字の省略形」では、relation の値と `item_ref` のフィールドの値の中に書いたものも選ぶ
- 「対が揃い、Schema に合って重なるキーの無い JSON」では、区分の外に置いた test_condition と隣の JSON を選ぶ。区分の
  ディレクトリの下の、test_condition が 1 つも無いサブディレクトリに置いた JSON が、違反にならないことも確かめる
- 「JSON として読めないファイル」では、同じ slug の test_condition が無いファイルも選び、読めないことの違反だけが出ることを確かめる
- 「Schema に合わない JSON」では、オブジェクトを配列で書いた JSON、`guard` の null、選択肢の値を対応で書いた JSON と、
  `technique` の不一致も持つ JSON を選び、当たる違反がすべて出ることを確かめる
- 同じキーが 2 回ある JSON は、規則の条件の中に重なりがあるものも選ぶ

`covers` と `follows` の両方を持ち、`covers` の先の item がどれも存在しない test_case は、壊れた参照の違反だけが出て、`covers` の欠けが
出ないことを確かめる。`follows` の先の item がどれも存在しない test_case も、同じように選ぶ。
OKF のキーの誤りのクラスでは、「frontmatter の形」「OKF のキーの形と値」「OKF に重ねる制約」のうち、要件が割り当てた 1 つの項目
だけに違反が出ることを確かめる。`solution` の空の文字列の `stale_after` は、「`sara check`」の項目だけに出る。

`generated.by` が null かキーが欠けた item のクラスは、[OKF の定義に重ねて 5 つの制約を持つ](../../requirements/constraints-on-top-of-okf.md) の「`generated` は `by` と `at` を持つ」から
取り、この要件の違反として 1 件だけ数える。

`index.md` か対の JSON を、権限が無いなどの入出力の失敗で読めないときは、違反にせず exit code 2 で終わることも確かめる。
