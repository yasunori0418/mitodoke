---
id: "DSG-86545540-c9a5-45ea-a0a9-cfd11ae0fd53"
type: design
name: "対の JSON は、technique の値で選んだ型に読み、読めないことと Schema に合わないことを区別して返す"
description: "対の JSON を探すディレクトリ、JSON として読んでから technique の値で選んだ型に読む手順、6 つの技法の構造体と値の型、derive だけでは受け付ける形の塞ぎ方、外へ公開する関数と型を決める"
section: product-scope
status: stable
satisfies:
  - "REQ-98f5e2b0-42ca-42b6-a52c-d29c60d0a436"
depends_on:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T22:27:43+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:38+09:00"
---
# 対の JSON は、technique の値で選んだ型に読み、読めないことと Schema に合わないことを区別して返す

## 設計

テスト設計の対の JSON（`<slug>.test-design.json`）を探して読み、Rust の型にするモジュール `src/test_design.rs` を決める。対の JSON の形は
[テスト設計の因子を、test_condition と同じ slug の対の JSON に置く](../adr/test-design-factors-in-paired-json.md) が、違反にする条件は [テスト設計の対の JSON は、test_condition との対と Schema への適合を構造の契約として検査する](../requirements/test-design-json-pair.md) が、指摘の文は
[構造の契約を契約のモジュールに置き、item 1 つで判定できる契約と、ほかの item かファイルが要る契約に分ける](structural-contracts-judged-per-item-or-on-whole-graph.md) が持つ。この設計の表に無い関数と型は、モジュールの外へ公開しない。

このモジュールは、test_condition との対を調べず、契約名も持たない。使う crate は、すでに依存している `serde` と `serde_json` だけで
ある。

### 探して読む

`read` は次の順に進める。

1. 探すディレクトリを集める。設定の区分ごとの `docs/test/<区分>` と、test_condition の item のファイルがあるディレクトリで、重複は除く
2. それぞれの直下で、名前が `SUFFIX` で終わるファイルを集める。サブディレクトリへは降りない。無いディレクトリは飛ばす
3. 集めたファイルをパスの順に読み、中身を `parse` に渡して `DesignFile` にする

ディレクトリかファイルを読めない入出力の失敗は、`TestDesignReadError` で返して止める。中身の誤りでは止めず、`DesignFile` に
`TestDesignError` を入れて続ける。

### 中身を型に読む

`parse` は、ファイルのバイト列を 2 度読む。

1. `serde_json::Value` に読む。読めなければ `NotJson` を返す
2. 1 度目の値から `technique` の文字列を取り、その技法の構造体を選んで、もとのバイト列から読む。読めなければ、`technique` の
   文字列を添えて `Shape` を返す。`technique` が無いか文字列でないときと、6 つの技法のどれでもないときも `Shape` にする

2 度目に `Value` から読まないのは、`Value` では同じキーの重なりが消えるためである。技法で構造体を選んでから読むと、誤りの文の行と
列が、誤りのある場所を指す。

| 技法 | 構造体 | `technique` のほかのキー |
|---|---|---|
| `equivalence_partitioning` | `EquivalencePartitioning` | `factors`（`Partition` の列。`Partition` は `name` と `classes`、`Class` は `name` と `valid`） |
| `boundary_value_analysis` | `BoundaryValueAnalysis` | `factors`（`Range` の列。`name`・`min`・`max`） |
| `decision_table` | `DecisionTable` | `conditions`、`actions`、`rules`（`Rule` の列。`when` は `Conditions`、`then` は名前の列） |
| `state_transition` | `StateTransition` | `states`、`initial`、`events`、`transitions`（`Transition` の列。`from`・`event`・`to` と、省ける `guard`） |
| `combinatorial` | `Combinatorial` | `factors`（`Parameter` の列。`name` と `levels`）、`constraints`（空でもよい文字列の列）、`strength` |
| `cfd` | `Cfd` | `causes`（`Cause` の列。`name` と `classes`、`CauseClass` は `name` と `kind`）、`effects`（`Effect` の列。`name` と `valid`）、`flows`（`Flow` の列。`path` は `Step` の列、`effect`。`Step` は `cause` と `class`）、`coverage` |

どの構造体も、宣言の無いキーと、`guard` のほかのキーの欠けを拒む。値の型は次のとおりにする。

| 型 | 受け付ける値 | 使うキー |
|---|---|---|
| `Name` | 空でない文字列 | `name`・`initial`・`from`・`event`・`to`・`effect`・`cause`・`class` と、`conditions`・`actions`・`then`・`states`・`events`・`levels` の要素 |
| `NonEmpty<T>` | 要素が 1 つ以上の列 | `constraints` のほかの列 |
| `Strength` | 2 以上の整数。整数の書き方だけを受け付ける | `strength` |
| `Answer` | `Y`・`N`・`-` の文字列 | `when` の値 |
| `Kind` | `valid`・`invalid`・`other` の文字列 | `kind` |
| `Conditions` | 条件の名前から `Answer` への対応。空の対応と空の名前も受け付ける | `when` |
| `Object<T>` | JSON のオブジェクトだけから読んだ `T` | 全体と、列の要素の構造体 |
| `f64` | 数値 | `min`・`max` |
| `bool` | 真偽値 | `valid` |
| `String` | 文字列。空でもよい | `technique`・`guard`・`coverage` と、`constraints` の要素 |

### derive だけでは受け付ける形

serde の derive だけでは、Schema が拒む形か、Schema より厳しく拒むと決めた形を受け付ける。次の読み方で塞ぐ。

| 形 | 塞ぎ方 |
|---|---|
| オブジェクトを配列で書いた JSON（全体と要素） | `Object<T>` が、対応だけを受ける読み方で `T` を読む。全体と、列の要素の構造体のすべてに使う |
| `guard` の null | `guard` があるときは、文字列として読む |
| 選択肢の値を対応で書いた JSON（`{"Y": null}`） | `Answer` と `Kind` を、derive の enum で読まずに文字列から写す |
| `when` の中の同じキー 2 回 | `Conditions` が、キーを 1 つずつ読んで重なりを拒む |

構造体のキーの重なりは、derive が拒む。

`strength` の `2e0` と、64 ビットの符号なし整数に入らない値も `Shape` になる。`min` と `max` の `1e400`、対にならないサロゲートの
エスケープ、先頭の BOM、UTF-8 でない中身は、1 度目の読み取りが失敗するので `NotJson` になる。

### 公開の関数と型

| ファイル | 項目 | 引数 | 戻り値・中身 |
|---|---|---|---|
| `src/test_design.rs` | 定数 `SUFFIX` | なし | `.test-design.json` |
| `src/test_design.rs` | `read` | `file: &ConfigFile`、`config: &Config`、`docs: &[LoadedDoc]` | `Result<Vec<DesignFile>, TestDesignReadError>`（パスの順） |
| `src/test_design.rs` | `DesignFile` | なし | 対の JSON 1 つ。`path: PathBuf`（絶対パス）と `design: Result<TestDesign, TestDesignError>` を持つ |
| `src/test_design.rs` | `TestDesignReadError` | なし | 読めないディレクトリかファイル。`path: PathBuf`（絶対パス）と `source: io::Error` を持つ。文は `cannot read <path>: <io の文>` |
| `src/test_design.rs` | `parse` | `content: &[u8]` | `Result<TestDesign, TestDesignError>` |
| `src/test_design.rs` | `TestDesign` | なし | 技法ごとの構造体を 1 つずつ持つ、6 つの variant の enum |
| `src/test_design.rs` | `TestDesign::technique` | `&self` | `&str`（`technique` の値） |
| `src/test_design.rs` | `TestDesignError` | なし | `NotJson { message: String }` と `Shape { technique: Option<String>, message: String }`。`message` は `serde_json` の文か、値の型が拒んだ理由 |
| `src/test_design.rs` | `EquivalencePartitioning`・`BoundaryValueAnalysis`・`DecisionTable`・`StateTransition`・`Combinatorial`・`Cfd` | なし | 技法の構造体 |
| `src/test_design.rs` | `Partition`・`Class`・`Range`・`Rule`・`Transition`・`Parameter`・`Cause`・`CauseClass`・`Effect`・`Flow`・`Step` | なし | 技法の構造体の部品 |
| `src/test_design.rs` | `Name`・`NonEmpty<T>`・`Strength`・`Answer`・`Kind`・`Conditions`・`Object<T>` | なし | 値の型 |

`Strength` は組み合わせの強さで、検査の強さを表す outturn のモジュールの `Strength` とは別の型である。

### 単体のテスト

単体のテストは `src/test_design.rs` に置き、`parse` に JSON の文字列を渡して確かめる。6 つの技法の正しい JSON を読めること、塞いだ形と
Schema が拒む形が `Shape` になり、`technique` の文字列を返すこと、構文の誤りが `NotJson` になることを見る。

`read` の探す範囲も、一時ディレクトリに置いた JSON で同じ単体のテストが確かめる。次の 4 つを見る。

- 区分のディレクトリの外にある test_condition の、隣の JSON を拾う
- 区分のディレクトリの下の、test_condition の無いサブディレクトリにある JSON を拾わない
- 無い区分のディレクトリを飛ばす
- 区分のディレクトリと test_condition のあるディレクトリが同じとき、JSON を 1 度だけ返す

入出力の失敗で exit code 2 になることは、`check` の受け入れテストで確かめる。

## 出典

根拠の決定は次の ADR が持つ。

- [テスト設計の因子を、test_condition と同じ slug の対の JSON に置く](../adr/test-design-factors-in-paired-json.md)
- [対の JSON が Schema に合うかは、JSON を Rust の型で読んで確かめる](../adr/paired-json-schema-checked-by-reading-into-rust-types.md)
- [対の JSON は、区分のディレクトリと test_condition のあるディレクトリの直下だけで探す](../adr/paired-json-searched-directly-under-category-and-test-condition-directories.md)
- [読めない対の JSON はその違反だけを、読める対の JSON は当たる違反をすべて報告する](../adr/all-violations-of-readable-paired-json-reported.md)
- [外の crate の誤りは包むモジュールの境界で文字列にし、std の誤りは型のまま持つ](../adr/foreign-crate-errors-stringified-at-wrapping-module-boundary.md)
