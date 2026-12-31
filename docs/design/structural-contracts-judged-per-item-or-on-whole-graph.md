---
id: "DSG-c2ad7066-d676-4231-b4dd-9e00f3db2892"
type: design
name: "構造の契約を契約のモジュールに置き、item 1 つで判定できる契約と、ほかの item かファイルが要る契約に分ける"
description: "構造の契約の 13 個の契約名と置くファイル、契約ごとの違反の条件と指摘の英語の文、ID の走査と level の導出の手順、契約の関数の入力、外へ公開する関数と型、単体のテストの方法を決める"
section: product-scope
status: stable
satisfies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-d740fa25-bd04-4f84-847f-1f9c842f72d4"
  - "REQ-3fbd69bb-e638-40c2-b586-521e702b31d3"
  - "REQ-9c54aa84-e2db-42d7-87af-f1fec5c64a63"
  - "REQ-5c52b41a-9015-4c68-8143-b813f13064fa"
  - "REQ-3f258649-995e-404f-8bda-52fba8c0281d"
  - "REQ-cfa09935-9066-433a-a3ef-05ca83ad9a22"
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
depends_on:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-9a4e8702-51dc-4336-8444-772f9c3c0d54"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
  - "DSG-4e5433cd-56bb-4008-a16b-f42f236f19c4"
  - "DSG-9b364233-91e6-4230-a7a4-f67ea532dfb5"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T20:35:47+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-30T00:37:07+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:30+09:00"
---
# 構造の契約を契約のモジュールに置き、item 1 つで判定できる契約と、ほかの item かファイルが要る契約に分ける

## 設計

構造の契約のうち、「`sara check`」の項目のほかの 13 の契約の、契約名、違反の条件、指摘の文を決める。契約のモジュールの形と、契約の
関数が強さを持たないことは [つながりの欠けの契約と到達率を契約のモジュールに置き、強さを持たない指摘を check と gap に返す](connection-contracts-shared-by-check-and-gap.md) が、どの契約を働かせるか、強さ、item の並びは
[check は読み込みの結果から働かせる契約を決め、設定の強さを付けた指摘を契約の順の item にする](check-selects-contracts-then-applies-configured-strengths.md) が持つ。「`sara check`」の項目の 8 つの契約名は
[sara-core を呼ぶモジュールが包む関数と外へ渡す型](sara-core-module-surface.md) が持ち、その指摘の文は sara-core の文のままにする。この設計の表に無い関数と型は、モジュールの外へ
公開しない。

### 契約の一覧

順は要件の列挙の順で、`check` の item の並びと、働かせなかった契約の名前の並びに使う。

| 順 | 契約名 | 要件の項目 | 判定に要るもの | 置くファイル |
|---|---|---|---|---|
| 1 | `malformed_frontmatter` | frontmatter の形 | item 1 つ | `src/contract/frontmatter.rs` |
| 2 | `misplaced_id` | ID の置き場所 | item 1 つ | `src/contract/item.rs` |
| 3 | `test_asset_not_one_to_one` | test_case とテスト資産の 1:1 | ほかの item と設定とテスト資産の一覧 | `src/contract/test_asset.rs` |
| 4 | `mismatched_risk_level` | risk の `level` の導出 | item 1 つ | `src/contract/item.rs` |
| 5 | `supersedes_non_deprecated_adr` | `supersedes` の先が `deprecated` であること | 辺とほかの item | `src/contract/link.rs` |
| 6 | `outdated_file` | `index.md` の差分 | すべての item と `index.md` のファイル | `src/index.rs` |
| 7 | `test_case_without_covers_or_follows` | test_case の `covers` と `follows` | 辺 | `src/contract/link.rs` |
| 8 | `undeclared_frontmatter_key` | 宣言の無い frontmatter のキー | item 1 つ | `src/contract/frontmatter.rs` |
| 9 | `invalid_okf_key` | OKF のキーの形と値 | item 1 つと現在時刻 | `src/contract/frontmatter.rs` |
| 10 | `okf_constraint_violation` | OKF に重ねる制約 | item 1 つ | `src/contract/frontmatter.rs` |
| 11 | `misplaced_item` | 型と置き場所の一致 | item 1 つと設定 | `src/contract/item.rs` |
| 12 | `duplicate_test_asset` | テスト資産の重複 | テスト資産の一覧 | `src/contract/test_asset.rs` |
| 13 | `inconsistent_test_design_json` | テスト設計の対の JSON | ほかの item と対の JSON のファイル | `src/contract/test_design.rs` |

「item 1 つ」で判定できるのは 7 つである。この 7 つの関数は、グラフもほかの item も受けない。残りの 6 つは、欠けたグラフでは
働かせない。`duplicate_test_asset` は item を見ないが、1:1 と同じ一覧に依るので、残りの 6 つに入れる。

### 契約の関数

- 入力が同じ契約を 1 つのファイルにまとめる。契約 1 つを非公開の関数 1 つで持ち、ファイルごとに公開の `violations` を 1 つ置く。
  `violations` は契約ごとに、渡された文書の順で違反を返す。同じ文書の同じ契約の違反は、契約の節に順の定めが無ければ、指摘の文の表の
  行の順に、同じ行の中はキーと要素を書かれた順に並べる。欠けたキーは `by`、`at` の順、`supersedes` の違反は先の ID の順にする。
  item の並びは呼ぶ側が決める
- `outdated_file` は契約のモジュールに置かない。`index` のモジュールの `differences` が、`index --check` と同じ item を返す
- 型とフィールドと relation の定義は、`ModelSchema` を引数で受ける。契約の関数は、モデルの install に依らない
- 違反 1 か所を `Violation` 1 つにする。同じ文書の同じ契約の違反は、outturn のモジュールが 1 つの item にまとめる
- frontmatter を読めなかった文書は、読み飛ばしとして報告されるので、どの契約でも調べない。この除外は、文書ごとの指摘を違反に
  する共通の非公開の関数が持つ
- `status` が `deprecated` の item も調べる。例外は `test_asset_not_one_to_one` で、有効な test_case だけを数える
- 3 番目・4 番目・5 番目・7 番目・13 番目は組み込みの型の item だけを調べる。12 番目は item を見ない。ほかは独自の型の item も調べる

指摘の文は次の表に固定する。`<…>` は値を埋める所、`<n>` は 0 から数える要素の番号である。ただし `docs/test/<category>` の
`<category>` は、そのまま出す文字である。

### frontmatter の 4 つの契約

null の扱い（宣言の無いキーの null を除く）と、OKF のキーの誤りをどの契約に数えるかは [OKF のキーは型を問わず受け付け、OKF v0.2 の形と値を検査する](../requirements/okf-key-inspection.md) の表のとおりにする。
宣言の無いキーの null は、[宣言の無い frontmatter のキーは構造の契約の違反とする](../requirements/undeclared-frontmatter-keys.md) のとおり違反にする。

| 契約名 | 違反 | 指摘の文 |
|---|---|---|
| `malformed_frontmatter` | `generated` が mapping でない | `has a generated that is not a mapping` |
| | `verified` の要素が mapping でない | `has a verified[<n>] that is not a mapping` |
| | `by` か `at` が文字列でない | `has a generated.<by か at> that is not a string`、`has a verified[<n>].<by か at> that is not a string` |
| | 値が 1 つのフィールドの値が、文字列でない | `has a <キー> that is not a string` |
| | リストのフィールドの値が、文字列だけの列でない | `has a <キー> that is not a list of strings` |
| | relation の値が、文字列でも、文字列だけの列でもない | `has a <キー> that is not an item ID or a list of item IDs` |
| `undeclared_frontmatter_key` | 受け付けるキーのどれでもない。値が null のキー（値を書かないキーを含む）も違反にする | `has the undeclared key <キー>` |
| `invalid_okf_key` | `generated` か `verified` の要素の `at` が、受け付けない書式か、存在しない日時 | `has a generated.at that is <時刻の誤りの文>`、`has a verified[<n>].at that is <時刻の誤りの文>` |
| | 同じ `at` が、現在時刻より後 | `has a generated.at later than the current time`、`has a verified[<n>].at later than the current time` |
| | `verified` の要素の `by` が空の文字列 | `has an empty verified[<n>].by` |
| | `stale_after` が文字列でない | `has a stale_after that is not a string` |
| | `stale_after` が、受け付けない書式か、存在しない日時 | `has a stale_after that is <時刻の誤りの文>` |
| | `sources` がリストでない | `has a sources that is not a list` |
| | `sources` の要素が mapping でない | `has a sources[<n>] that is not a mapping` |
| | `sources` の要素の `resource` のキーが無いか、null か、文字列でない | `has a sources[<n>] without a resource string` |
| | `sources` の要素の時刻が文字列でない | `has a sources[<n>].last_modified that is not a string`、`has a sources[<n>].usage_window.<from か to> that is not a string` |
| | `sources` の要素の時刻が、受け付けない書式か、存在しない日時 | `has a sources[<n>].last_modified that is <時刻の誤りの文>`、`has a sources[<n>].usage_window.<from か to> that is <時刻の誤りの文>` |
| `okf_constraint_violation` | `generated` か、その `by` か `at` が無い | `has no generated`、`has no generated.<by か at>` |
| | `verified` がリストでない | `has a verified that is not a list` |
| | `verified` の要素の `by` か `at` が無い | `has no verified[<n>].<by か at>` |
| | `generated.by` が拒む値 | `has a generated.by that is empty`、`has a generated.by that has a double quote, a backslash or a line break` |

- 値の型を見るフィールドは、その型の `ModelType::fields` のものである。`stale_after` は `invalid_okf_key` が見るので除く。`id`・
  `type`・`name`・`description` の値は見ない
- 受け付ける relation のキーは、`ModelType::accepted_relations` にあるものとする。受け付けるキーは、組み込みの定義の `SARA_KEYS` と
  `OKF_KEYS`、その型のフィールド、受け付ける relation である。文字列でないキーは、YAML に書いた形の名前で照らす
- `sources` の要素の mapping でない `usage_window` は、違反にせず、中も見ない
- 必須の `stale_after` の空の文字列は、`invalid_metadata` だけに数えるので、`invalid_okf_key` では見ない
- 時刻の誤りの文は `TimestampError` の文である。現在時刻は引数で受け、後かどうかは `Timestamp::is_after` で比べる
- `generated.by` の拒む値は、`new` と同じ `check_generated_by` で判定し、文の `that` の後ろに `GeneratedByError` の文をつなぐ

### `misplaced_id`

| 違反 | 指摘の文 |
|---|---|
| フル ID を、書いてよい値の外に書いた | `has the full ID <ID> outside id, the relations and the item_ref fields` |
| 8 文字の省略形を書いた | `has the short ID <ID>` |

拾う形と書いてよい値は [検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../requirements/default-inspection-strength.md) が定める。判定は次の順に行う。

1. モデルの型ごとの `ModelType::uuid_id` から、ID の UUID の前の部分と version の桁を取る。`uuid_id` の無い型の ID は拾わない
2. `Frontmatter::raw` と本文を走査して、フル ID を数える。終わりの位置が同じものが 2 つ以上あれば、最も長いものだけを数える
3. `id`、`ModelSchema::relations` にあるキー、宣言が `item_ref` かそのリストのフィールドの値に出るフル ID の数を引く。残った ID が
   違反になる。生の文字列を数えるので、YAML のコメントに書いた ID も残る
4. `Frontmatter::raw` と本文にある省略形は、場所を問わず違反にする

同じ ID は、何度出ても指摘 1 つにする。フル ID、省略形の順に、それぞれ ID の順に並べる。

### `mismatched_risk_level`

| 違反 | 指摘の文 |
|---|---|
| 導出表の軸の値を持たない | `has no <軸>, an axis of the risk matrix` |
| `level` が、導出表の値と違う | `has level <level>, but the risk matrix gives <導いた level> for <軸> <値> and <軸> <値>` |

導出表は `Config::risk_matrix_or_default` から取る。軸の値を 1 つでも持たない risk では、`level` を比べない。軸は表の軸の順に、
3 つ以上でも ` and ` でつないで並べる。

### `misplaced_item`

| 違反 | 指摘の文 |
|---|---|
| 置き場所を持つ型の item が、その直下に無い | `is not directly under <置き場所>, the location of its type` |
| test_condition か test_case が、設定の区分のディレクトリの直下に無い | `is not directly under docs/test/<category> with a category of the config file` |
| 置き場所を持たない独自の型の item が、ほかの型の置き場所かその下にある | `is under the location of <型>` |
| 置き場所を持たない独自の型の item が、`docs/test` かその下にある | `is under docs/test, which holds only test items` |

判定は、`new` と同じ `check_placement` に、文書のあるディレクトリの、設定ファイルのあるディレクトリからの相対パスを渡して行う。
指摘の文は `PlacementError` の文である。読み込んだ item はどれも走査の範囲の中にあるので、走査の範囲には空のパスを渡し、範囲の外の
誤りを起こさない。

### 辺の 2 つの契約

| 契約名 | 違反 | 指摘の文 |
|---|---|---|
| `supersedes_non_deprecated_adr` | `supersedes` の先の ADR の `status` が `deprecated` でない | `supersedes <先の ID>, whose status is <status>, not deprecated` |
| `test_case_without_covers_or_follows` | `covers` が無い | `has no covers` |
| | `follows` が無い | `has no follows` |

- 辺は `DocGraph::links` が返すものを使う。どちらの側の item に書いた relation も、同じ向きの同じ辺になる
- `supersedes_non_deprecated_adr` は、辺を張る側の ADR の違反にする。張る側と先の両方が ADR の辺だけを見る。先が無い辺と先が ADR で
  ない辺は、「`sara check`」の項目が報告する
- `test_case_without_covers_or_follows` は、`Doc` の relation とグラフの辺のどちらかにあれば、持つものとして数える。先の item が
  無い辺はグラフに入らないので、`Doc` の relation も見る
- 辺は、張る側の ID で引ける形にしてから文書ごとに引く。文書の数と辺の数の積に比例する時間をかけない

### `outdated_file`

| 違反 | 指摘の文 |
|---|---|
| `index.md` が、生成した内容と違う | `differs from the generated content` |
| 生成する `index.md` が無い | `does not exist` |
| 生成の対象に無い `index.md` が残っている | `is not a generated file` |

比べ方は [index は設定と読み込んだ item から index.md の内容を組み立て、違うファイルだけを書くか、--check で差分と残ったファイルを報告する](index-files-assembled-from-config-and-loaded-items.md) が持つ。

### `inconsistent_test_design_json`

対の JSON を探して読む処理と、`DesignFile`・`TestDesignError` は [対の JSON は、technique の値で選んだ型に読み、読めないことと Schema に合わないことを区別して返す](paired-json-read-into-type-chosen-by-technique.md) が持つ。契約の
関数は、読んだ `DesignFile` の列を受け、ファイルを読まない。`<JSON>` は `<slug>.test-design.json` の名前である。

| 違反 | 対象 | 指摘の文 |
|---|---|---|
| `technique` を持つ test_condition に、対の JSON が無い | 文書 | `has no paired <JSON> for its technique <technique>` |
| 同じ slug の test_condition が、`technique` を持たない | 文書 | `has a paired <JSON> but no technique` |
| `technique` が違う | 文書 | `has technique <文書の値>, but <JSON> has <JSON の値>` |
| JSON として読めない | 文書 | `has a paired <JSON> that is not JSON: <理由>` |
| Schema に合わない | 文書 | `has a paired <JSON> that does not match the schema: <理由>` |
| 同じディレクトリに同じ slug の test_condition が無い | JSON のファイル | `has no test_condition of the same slug in its directory` |
| test_condition の無い JSON が、JSON として読めない | JSON のファイル | `is not JSON: <理由>` |
| test_condition の無い JSON が、Schema に合わない | JSON のファイル | `does not match the schema: <理由>` |

- JSON として読めないファイルは、その違反だけを返す。ほかは当たる違反をすべて返す
- Schema に合わない JSON でも、`technique` が文字列なら、文書の `technique` と比べる

### テスト資産の 2 つの契約

一覧を読む処理と、`TestAsset` と出どころの文は [テスト資産の一覧を設定の出どころから読み、行と種別を確かめて 1 つにまとめ、誤りをすべて返す](test-asset-inventory-read-from-configured-sources.md) が持つ。
契約の関数は、除外を当てる前の一覧を受け、コマンドもファイルも読まない。`<資産>` は資産識別子である。

| 契約名 | 違反 | 対象 | 指摘の文 |
|---|---|---|---|
| `test_asset_not_one_to_one` | 設定で外していない資産を指す有効な test_case が無い | 資産 | `has no active test_case` |
| | 有効な test_case の `resource` が一覧に無い | 文書 | `` has the resource `<資産>`, which is not in the test asset inventory `` |
| | 同じ資産を指す有効な test_case が 2 本以上ある | それぞれの文書 | `` has the resource `<資産>`, which <ほかの test_case の ID> also has `` |
| | 一覧に無い資産を外している | 設定ファイル | `` excludes `<資産>`, which is not in the test asset inventory `` |
| | 有効な test_case の指す資産を外している | 設定ファイル | `` excludes `<資産>`, which <test_case の ID> has as its resource `` |
| `duplicate_test_asset` | 2 か所以上の出どころから出た | 資産 | `is listed by <出どころ>, <出どころ>` |

- `resource` の値は書かれたままの文字列で比べる
- 1 つの資産が 2 つ以上の違反に当たるときは、当たる違反をすべて返す。一覧に無い資産を 2 本以上の test_case が指すときも同じである
- 文に並べる ID が 2 つ以上あるときは、ID の順に `, ` でつなぐ。出どころは `TestAsset` が持つ順に並べる
- 設定ファイルの違反は、表の行の順に、同じ行の中は除外を書いた順に並べる
- 重複は、設定で外した資産にも当てる
- 資産と test_case は、`resource` をキーにした map で突き合わせる。資産の数と test_case の数の積に比例する時間をかけない

### 公開の関数と型

| ファイル | 項目 | 引数 | 戻り値・中身 |
|---|---|---|---|
| `src/contract/frontmatter.rs` | `violations` | `model: &ModelSchema`、`now: &Timestamp`、`docs: &'a [LoadedDoc]` | `Vec<Violation<'a>>` |
| `src/contract/item.rs` | `violations` | `file: &ConfigFile`、`config: &Config`、`model: &ModelSchema`、`docs: &'a [LoadedDoc]` | `Vec<Violation<'a>>` |
| `src/contract/link.rs` | `violations` | `docs: &'a [LoadedDoc]`、`graph: &DocGraph` | `Vec<Violation<'a>>` |
| `src/contract/test_design.rs` | `violations` | `docs: &'a [LoadedDoc]`、`designs: &[DesignFile]` | `Vec<Violation<'a>>` |
| `src/contract/test_asset.rs` | `violations` | `file: &ConfigFile`、`config: &Config`、`docs: &'a [LoadedDoc]`、`assets: &[TestAsset]` | `Vec<Violation<'a>>`（1:1、重複の順） |
| `src/testutil.rs` | `prepared` | なし | `Prepared`（単体のテストが使う設定と、組み立てたモデル） |
| `src/testutil.rs` | `loaded` | `type_id: &str`、`path: &str`、`content: &str` | `LoadedDoc`（文書の文字列から、走査をせずに作ったもの） |

契約名の一覧は組み込みの定義のモジュールの `STRUCTURAL_CONTRACTS` が持つ。

### 単体のテスト

単体のテストは、契約のファイルごとに置く。`src/testutil.rs` の `loaded` で作った文書と、`model_schema_from` で作った型の定義を
渡して、モデルを install せずに確かめる。`src/contract/link.rs` は、辺を ID の組の列で受ける非公開の関数で確かめる。
反対の側に書いた `superseded_by`・`is_covered_by`・`is_followed_by` を数えることは、張る側の文書に relation を持たせず、列にだけ組を
入れて確かめる。反対の側に書いた辺の向きを揃えることは、`src/sara.rs` の `DocGraph::links` の単体のテストが確かめる。
`src/contract/test_design.rs` は、手で組み立てた `DesignFile` の列で、
`src/contract/test_asset.rs` は、手で組み立てた `TestAsset` の列で確かめる。

## 出典

根拠の決定は次の ADR が持つ。

- [構造の契約の契約名は、列挙の 1 項目に 1 つ、違反の状態を表す名前にする](../adr/structural-contracts-named-by-violation-state.md)
- [テスト資産の 2 つの契約名は、test_asset_not_one_to_one と duplicate_test_asset にする](../adr/test-asset-contracts-named-not-one-to-one-and-duplicate.md)
- [契約の関数は強さを持たない指摘の列を返し、強さは呼ぶ側が付ける](../adr/contract-functions-return-findings-without-strength.md)
- [組み込みの型・relation・フィールドの名前を条件に持つ契約を、組み込みの型の item だけに働かせる](../adr/builtin-only-contracts-closed-by-rule.md)
- [frontmatter の形の契約は、generated と verified の形と、型が宣言したフィールドと relation の値の型を確かめる](../adr/frontmatter-form-covers-provenance-shape-and-declared-value-types.md)
- [1 つの誤りが 2 つの契約に当たるときは契約ごとに数え、OKF のキーの誤りだけは 1 つの契約に割り当てる](../adr/violations-counted-per-contract-except-okf-key-shapes.md)
- [値が null のキーをキーが無いのと同じに扱うのは、宣言のある frontmatter のキーに限る](../adr/null-values-absent-only-for-declared-frontmatter-keys.md)
- [sources の要素は、resource があることと時刻の書式だけを確かめる](../adr/sources-checked-for-resource-and-timestamp-format-only.md)
- [verified の要素の空の by を、OKF のキーの値の違反にする](../adr/empty-verified-actor-violates-okf-key-value.md)
- [宣言の無い frontmatter のキーを違反にし、その型を張り先に宣言した relation の逆向きの名前は受け付ける](../adr/undeclared-frontmatter-keys-per-type-allowing-inverse-relations.md)
- [ID の置き場所の検査は、フル ID を id・すべての relation・item を指すフィールドの値に限り、UUID を持たない ID の形の型を外す](../adr/id-placement-check-by-id-format-allowing-relations-and-item-refs.md)
- [追加した採点の軸の値を持たない risk を、level の導出の違反にする](../adr/risk-without-added-axis-value-violates-level-derivation.md)
- [型と置き場所の一致を構造の契約にし、型ごとの置き場所を設定に持つ](../adr/type-location-match-is-structural-contract.md)
- [置き場所を設定に持たない独自の型の item は、new が拒む場所にあるときだけ置き場所の違反にする](../adr/custom-types-without-location-checked-by-new-location-rule.md)
- [check は、test_case と supersedes の契約で、どちらの側の item に書いた relation も同じに数える](../adr/check-counts-links-written-from-either-side.md)
- [先の item が無い covers と follows も、test_case が持つものとして数える](../adr/links-to-missing-items-counted-as-declared-by-test-case.md)
- [index の検査の実行は、残った index.md を kind が outdated_file の failed の item にし、指摘の文を is not a generated file にする](../adr/index-check-reports-leftover-file-as-outdated-file.md)
- [対の JSON の違反は、同じ slug の test_condition があればその文書の item に、無ければ JSON のファイルの item にする](../adr/paired-json-violations-placed-on-same-slug-test-condition.md)
- [読めない対の JSON はその違反だけを、読める対の JSON は当たる違反をすべて報告する](../adr/all-violations-of-readable-paired-json-reported.md)
- [有効な item だけを gap・fresh・check の 1:1 で数え、構造の契約のほかの項目は deprecated の item にも働かせる](../adr/active-items-counted-in-gap-fresh-and-one-to-one.md)
- [1:1 と重複の違反は、直す場所に当たる資産・test_case の文書・設定ファイルの item にする](../adr/one-to-one-violations-placed-on-asset-document-or-config-file.md)
