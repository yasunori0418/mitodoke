---
id: "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
type: design
name: "設定ファイルのキーと読み込みの検証"
description: "mitodoke.yaml のトップレベルのキー、キーごとの形と拒む規則、読み込みと検証のステップの関数、設定のモジュールが外へ公開する関数と型を決める"
section: product-scope
status: stable
satisfies:
  - "REQ-26df91d3-8166-4192-9b78-7b4b82c306c8"
  - "REQ-5c52b41a-9015-4c68-8143-b813f13064fa"
  - "REQ-9ab110e1-6a93-4c21-b5c3-d9023a77d5c1"
  - "REQ-cfa09935-9066-433a-a3ef-05ca83ad9a22"
  - "REQ-ade865fa-90ea-43c3-b504-4566bb9582ae"
  - "REQ-69c1c6b2-bbb7-425b-8256-9f340d9ad36f"
  - "REQ-73e736ca-7c31-4c0a-9448-80fb29347f1d"
  - "REQ-fe865691-be47-4ddf-b878-01fc88c0a549"
  - "REQ-f27d4510-f215-403e-beda-b39fa824e368"
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
depends_on:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T10:25:15+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:20+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:32:00+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:22:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:45+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:45:46+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:54+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:52+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-30T00:37:08+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:33+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:10+09:00"
---
# 設定ファイルのキーと読み込みの検証

## 設計

設定ファイル `mitodoke.yaml` のキーと、設定のモジュール（`src/config.rs`）が設定を読んで検証する手順を決める。モジュールの
役割と依存の向きは [CLI のモジュールを役割で分け、依存の向きを決める](module-roles-and-dependency-direction.md) が、
設定ファイルを探す `locate` は [サブコマンドが共通に使うモジュールが外へ公開する関数と型](cli-common-module-surface.md) が持つ。
この設計の表に無い関数と型は、ほかの設計の公開の項目の表にあるものを除き、モジュールの外へ公開しない。

### キーの一覧

設定の入力 1 つにトップレベルのキーを 1 つ置き、名前は英語のスネークケースにする。キーの一覧は、この表が持つ。

| キー | 必須 | 値の形 |
|---|---|---|
| `locations` | 必須 | 型の名前から `path` と `title` への対応 |
| `test_categories` | 必須 | 文字列の列 |
| `sections` | 省ける | 型の名前から `value` と `heading` の組の列への対応 |
| `term_languages` | 省ける | 文字列の列 |
| `stale_after_days` | 省ける | 型の名前から 1 以上の整数への対応 |
| `risk_matrix` | 省ける | `axes`（軸の名前の列）と `rows`（軸の値を `axes` の順に並べ、最後に `level` を置いた列の列） |
| `custom` | 省ける | `item_types` と `relations`。sara の model.yaml と同じ書き方 |
| `propagating_relations` | 省ける | 独自の relation の `id` の列 |
| `human_id_command` | 省ける | 人の識別子を取るコマンドの段の列。段は `command`（文字列）と `args`（文字列の列。省ける）を持つ |
| `viewer_command` | 省ける | `verify` の対話が item を表示するコマンド 1 つ。`command`（文字列）と `args`（文字列の列。省ける）を持つ対応 |
| `editor_command` | 省ける | `verify` がコメントを書かせるコマンド 1 つ。形は `viewer_command` と同じ |
| `quality_characteristic_exclusions` | 省ける | 対象外にする品質特性の宣言の列。宣言は `quality_characteristic`（品質特性の値）と `reason`（理由）の文字列を持ち、どちらも必須 |
| `inspection_strengths` | 省ける | 契約名から強さへの対応。強さは `failure`（失敗）か `report`（報告） |
| `test_asset_commands` | 省ける | テスト資産を列挙するコマンドの列。コマンド 1 つは `human_id_command` と同じ段の列 |
| `test_asset_files` | 省ける | テスト資産の一覧のファイルのパスの列。設定ファイルのあるディレクトリからの相対パス |
| `test_asset_exclusions` | 省ける | 一覧の対象から外す資産の宣言の列。宣言は `resource`（資産識別子）と `reason`（理由）の文字列を持ち、どちらも必須 |
| `generated_update_excluded_prefixes` | 省ける | generated の更新漏れの比較で除く行の、先頭の文字列の列 |

- この表のほかのキーは、定めていないキーとして拒む
- 省けるキーは、空の値を省いたときと同じに扱う。`sections` の中で値の列が空の型も、書いていない型と同じに扱う
- 中身が空の設定ファイルは、必須のキーが無い設定として拒む

### キーごとの形と拒む規則

拒む設定はどれも exit code 2 で終える。「呼び方」は誤りの文と型の区別で、不正な設定は `ConfigError::Invalid`、組み込みの
定義の変更は `ConfigError::AltersBuiltin` にする。

| キー | 拒む設定 | 呼び方 |
|---|---|---|
| 全体 | YAML として読めない、同じキーが重なる、定めていないキー、値の型が違う、必須のキーが無い | 不正な設定 |
| `locations` | test_condition か test_case を書く、モデルに無い型を書く、パスが空・絶対パス・`..` を含む、2 つの型で同じパス、`docs/test` かその下のパス、ある型のパスが別の型のパスか `docs/test` の親になる、`title` が空、組み込みの 10 型のどれかが無い | 不正な設定 |
| `test_categories` | 空、同じ値が 2 つ、`docs/test/` の下のディレクトリの名前 1 つとして使えない値 | 不正な設定 |
| `sections` | `risk` を書く、モデルに無い型を書く、空の `value`、同じ型の中で重なる `value`、空の `heading` | 不正な設定 |
| `term_languages` | 空の文字列の値、英小文字・数字・アンダースコアのほかの文字を含む値、重なる値 | 不正な設定 |
| `stale_after_days` | モデルに無い型を書く、0 以下か整数でない値 | 不正な設定 |
| `risk_matrix` | 同じ軸を 2 回名指す、`level` を軸に名指す、risk のフィールドでない軸、値の集合が low・medium・high でないフィールドの軸、`likelihood` か `impact` が無い、行の値の数が軸の数より 1 多くない、low・medium・high でない値、同じ組を 2 回並べる、組が欠ける | 不正な設定 |
| `custom.item_types` | 同じ `id` が 2 つ、組み込みの型か別の独自の型と同じ `prefix`、独自の型に使えない名前のフィールド、同じ型に同じ名前のフィールドが 2 つ | 不正な設定 |
| `custom.item_types`（組み込みの型と同じ `id`） | `fields` と `allowed_targets` のほかの属性を書く（値が同じでも）、使えない名前のフィールドを加える、組み込みの relation の張り先を加える、`direction` が `upstream` でない relation を加える、張り先に組み込みの型を含む relation を加える | 組み込みの定義の変更 |
| `custom.relations` | 同じ `id` が 2 つ、組み込みの relation と同じ `id` | 不正な設定（組み込みの relation と同じ `id` は組み込みの定義の変更） |
| `propagating_relations` | 組み込みの relation、`custom.relations` に無い relation、`direction` が `upstream` でない relation、同じ名前が 2 つ | 不正な設定 |
| `human_id_command` | 段の列でない値、`command` と `args` のほかのキー（`type` を含む）を持つ段、`command` の無い段、空の `command`、列でない `args` | 不正な設定 |
| `viewer_command`・`editor_command` | 対応でない値（段の列を含む）、`command` と `args` のほかのキー、要素が 1 つ以上の `args` を書いて `command` を欠く値、空の `command`、列でない `args` | 不正な設定 |
| `quality_characteristic_exclusions` | 宣言の列でない値、`quality_characteristic` と `reason` のほかのキーを持つ宣言、どちらかの無い宣言、9 つの品質特性に無い値、長さ 0 の `reason`、同じ品質特性の 2 つ以上の宣言 | 不正な設定 |
| `inspection_strengths` | 対応でない値、強さを設定できる契約名でない名前（`unreadable_file` と、まだ実装していない検査の名前を含む）、`failure` と `report` のほかの値 | 不正な設定 |
| `test_asset_commands` | 段の列の列でない値、段を 1 つも持たないコマンド、`human_id_command` の段の規則に反する段 | 不正な設定 |
| `test_asset_files` | 列でない値、空のパス、絶対パス、`..` を含むパス | 不正な設定 |
| `test_asset_exclusions` | 宣言の列でない値、`resource` と `reason` のほかのキーを持つ宣言、どちらかの無い宣言、長さ 0 の `resource`、長さ 0 の `reason`、同じ `resource` の 2 つ以上の宣言 | 不正な設定 |
| `generated_update_excluded_prefixes` | 文字列の列でない値、長さ 0 の文字列、同じ文字列が 2 つ | 不正な設定 |

- `locations` のパスは、`.` の要素を畳み、末尾の `/` を無視して比べる。`docs/test` との比べ方は畳んだパスの要素の
  前方一致で、同じパスも入れ子と同じ文で拒む。`docs/testing` は受け付ける
- `sections` は、型の名前の規則を値の空より先に当てる。test_condition と test_case の `sections` は受け付ける
- `stale_after_days` の値は 32 ビットの符号の無い整数として読むので、負の数・小数・文字列は値の型の誤りになり、0 だけが
  ステップの誤りになる
- `viewer_command` と `editor_command` は、空の対応（`{}`）と null を、キーを省いたときと同じに扱う。null か空の列の
  `args` は省いた `args` と同じなので、それだけを書いて `command` を欠く対応（`{args: ~}`・`{args: []}`）も、空の対応と同じに扱う
- `quality_characteristic_exclusions` の `reason` は、空白だけの値を受け付ける
- `test_asset_commands` と `test_asset_files` は、同じコマンドや同じパスを 2 回書いた設定を拒まない
- `test_asset_files` のパスは、`locations` のパスと同じく `.` の要素と末尾の `/` を畳む。設定ファイルのあるディレクトリを指す `.` も
  拒まず、一覧を読むときの失敗になる。ファイルがあるかは確かめない
- `test_asset_exclusions` の `reason` は、空白だけの値を受け付ける。`resource` は書かれたままの文字列で比べ、一覧にあるかは確かめない
- `generated_update_excluded_prefixes` は、空白だけの文字列を受け付ける。文字列は書かれたままで比べ、前後の空白を除かない
- `inspection_strengths` は、既定と同じ強さを受け付ける。同じ契約名の重なりは、YAML のキーの重なりとして拒む
- 強さを設定できる契約名の一覧は、組み込みの定義のモジュールが、構造の契約とつながりの欠けと見直しの義務に分けて持つ。契約を実装するときに、
  その契約名を一覧に加える
- `custom.relations` に無い relation を組み込みの型に加える定義は、設定のモジュールでは拒まず、sara-core の読み込みに任せる

### 文字列の欄の値の型

文字列の欄に、YAML が数値・真偽値・null として読む値を引用符を付けずに書いた設定は、値の型の誤りとして拒む。引用符で囲むか
`!!str` を付けた値は、書かれた文字の文字列として受け付ける。受け付けた値は、別の文字に変えない。

| 場所 | 文字列の欄 |
|---|---|
| `custom` の外 | `locations` の `path` と `title`、`test_categories`・`term_languages`・`propagating_relations` の値、`sections` の `value` と `heading`、`risk_matrix` の `axes` と `rows` の値、`human_id_command` の段の `command` と `args` の要素、`viewer_command` と `editor_command` の `command` と `args` の要素、`quality_characteristic_exclusions` の `quality_characteristic` と `reason`、`inspection_strengths` の強さ、`test_asset_commands` の段の `command` と `args` の要素、`test_asset_files` のパス、`test_asset_exclusions` の `resource` と `reason`、`generated_update_excluded_prefixes` の値、`locations`・`sections`・`stale_after_days` のキーに書く型の名前、`inspection_strengths` のキーに書く契約名 |
| `custom.item_types` の項目 | `id`・`display_name`・`prefix`・`id_format`、`parent_types` の値、`allowed_targets` の `relation` と `targets` の値、`fields` の `name`・`display_name`・`placeholder` と、`field_type` の `values` の値 |
| `custom.relations` の項目 | `id`・`display_name`・`inverse` |

誤りの文は `<欄の位置>: YAML reads this value as <種類>, not a string; enclose it in quotes` の形にする。種類は `a number`・
`a boolean`・`null` のどれかにする。

- 位置は、`locations.solution.title`・`test_categories[1]`・`risk_matrix.rows[0][0]`・`custom.item_types[0].fields[1].name`・
  `inspection_strengths.orphan_item` のように、欄そのものを名指す。番号は 0 から数える
- キーに書く型の名前と契約名の位置は、`a key of locations` のように、そのキーを持つトップレベルのキーを名指す

`custom` の中の次のものは確かめない。

- `required` と `primary` の真偽値と、`placeholder` のタグの無い null（`~`・`null`・値の省略）。sara-core が真偽値と、値の無いこととして
  読む
- 列を書く欄（`item_types`・`relations`・`fields`・`parent_types`・`allowed_targets`）の null。省いたときと同じに扱う
- `direction` と `field_type` の値。`direction: !upstream` や `field_type: !date` のように、値の無いタグで書いたものも含む。決まった値の
  ほかは、sara-core が拒む
- sara-core が読まないキー

文字列の欄に `!foo` のような独自のタグを付けた値は、タグを除いて調べる。`display_name: !foo` は値が無いので null として、
`display_name: !any 1.10` は数値として拒む。`placeholder` でも、`!foo` や `!any ~` のようにタグの付いた null は拒む。`!!` で始まる YAML のタグは、YAML のライブラリの読み方に従う。

YAML の読み方は、組み込む YAML のライブラリに従う。YAML 1.2 の標準の読み方と違う値があり、`007` と `1e400` は標準では数値だが
文字列として、`0b1` は標準では文字列だが数値として読む。

64 ビットに収まらず 128 ビットに収まる整数は、ライブラリが値として読めないので、sara-core が読まないキーに書いた設定も拒む。
誤りの文は、ライブラリの文の後ろに `; if it is meant to be a string, enclose it in quotes` を続ける。

### 独自のフィールドに使えない名前

使えない名前の一覧は、組み込みの定義のモジュールが `status`・`stale_after`・`section`、OKF のキー（`generated`・
`verified`・`sources`）、sara のキー（`id`・`type`・`name`・`description`）の 10 個として持つ。組み込みの型への追加では、
これに加えてその型の組み込みのフィールドの名前と、`ubiquitous_term` では `term_languages` から生成する `name_<言語>` を拒む。
独自の型の定義でも同じ 10 個を拒む。

### 読み込みと検証のステップ

`read` は、ファイルを読んでから `parse` を呼ぶ。`parse` は、次のステップの関数を `Result` の `and_then` と `map` でつなぐだけにする。
1〜3 番目のステップは設定ファイルの文字列を受ける。5 番目からのステップは `fn(Config) -> Result<Config, Problem>` の形で、
違反を見つけたら `Err` を返し、無ければ受けた設定を返す。
設定を書き換えるのは、パスを畳むステップと空の列を除くステップだけにする。誤りは最初に見つけた 1 つだけを返す。

| 順 | ステップ | 確かめること |
|---|---|---|
| 1 | `reject_duplicate_keys` | YAML として読めること、YAML のキーの重なり、YAML のライブラリが値として読めない整数 |
| 2 | `reject_non_strings` | `custom` の中と外の文字列の欄（`human_id_command` の段の `command` と `args` の要素と、`viewer_command` と `editor_command` の `command` と `args` の要素と、`quality_characteristic_exclusions` の 2 つの欄と、`inspection_strengths` の強さと、`test_asset_commands` の段の `command` と `args` の要素と、`test_asset_files` のパスと、`test_asset_exclusions` の 2 つの欄と、`generated_update_excluded_prefixes` の値を含む）と、キーに書く型の名前と契約名の値の型 |
| 3 | `deserialize` | 定めていないキー、そのほかの値の型、`inspection_strengths` の 2 つの綴りのほかの強さ、必須のキー、中身が空のファイル |
| 4 | `config_of`（`map`） | 読んだ値から `Config` を作る。組み込みの型と同じ `id` の項目を取り出す |
| 5 | `check_custom_ids` | `custom` の `id` と `prefix` の重なり |
| 6 | `check_builtin_attributes` | 組み込みの型への追加が `fields` と `allowed_targets` のほかを書かないこと |
| 7 | `check_builtin_relations` | 組み込みの型へ加える relation の向きと張り先、組み込みの relation の再定義 |
| 8 | `check_field_names` | 使えない名前のフィールドと、同じ型の中のフィールドの名前の重なり |
| 9 | `check_test_categories` | 区分の一覧の空・重なり・名前 |
| 10 | `check_term_languages` | 言語の値の空・文字・重なり |
| 11 | `check_location_types` | 置き場所に書いた型 |
| 12 | `fold_location_paths` | パスの形を確かめて畳む（設定を書き換える） |
| 13 | `check_location_overlaps` | 同じパス、入れ子、`docs/test` との重なり |
| 14 | `check_location_titles` | 空の題 |
| 15 | `check_builtin_locations` | 組み込みの 10 型の置き場所の欠け |
| 16 | `check_sections` | `sections` の型と値と見出し（空の列を除く。設定を書き換える） |
| 17 | `check_stale_after_days` | 間隔の型と値 |
| 18 | `check_risk_matrix` | 導出表の軸と行 |
| 19 | `check_propagating_relations` | 伝播の宣言 |
| 20 | `check_human_id_command` | 段の空の `command` |
| 21 | `check_viewer_and_editor_commands` | `command` の欠けと空 |
| 22 | `check_quality_characteristic_exclusions` | 宣言を先頭から順に、9 つの品質特性に無い値、空の理由、同じ品質特性の重なり |
| 23 | `check_inspection_strengths` | 強さを設定できる契約名でない名前 |
| 24 | `check_test_asset_commands` | コマンドを先頭から順に、段の無いコマンド、段の空の `command` |
| 25 | `fold_test_asset_files` | パスの形を確かめて畳む（設定を書き換える） |
| 26 | `check_test_asset_exclusions` | 宣言を先頭から順に、空の `resource`、空の理由、同じ `resource` の重なり |
| 27 | `check_generated_update_excluded_prefixes` | 文字列を先頭から順に、空の文字列、同じ文字列の重なり |

各ステップには単体のテストを書き、読み込みのステップだけを通した設定をそのステップに直接渡して確かめる。

独自の定義の文字列の欄の値の型は、mitodoke の規則として設定のモジュールが確かめる。独自の定義を sara-core が受け付けるかは、
設定のモジュールでは確かめない。
設定を読むサブコマンドは、設定を読み、検証し、モデルを組み立てて sara-core に読ませるまでを、生成のモジュールの 1 つの関数で呼ぶ。グラフを読むサブコマンドは `prepare` を、`model` はそれを包む `generate` を呼ぶ。sara-core が独自の定義を拒んだ理由は、
組み立てたモデルの中の位置（項目の番号と行と列）を除き、`invalid config file <path>: custom: <理由>` の文で報告する。

### `src/config.rs` の関数と型

既存の `FILE_NAME`・`locate`・`ConfigFile`・`ConfigFile::relative` に、次を加える。

| 項目 | 引数 | 戻り値・中身 |
|---|---|---|
| `read` | `file: &ConfigFile` | `Result<Config, ConfigError>` |
| `Config` | なし | `locations: BTreeMap<String, Location>`、`test_categories: Vec<String>`、`sections: BTreeMap<String, Vec<Section>>`、`term_languages: Vec<String>`、`stale_after_days: BTreeMap<String, u32>`、`risk_matrix: Option<RiskMatrix>`、`propagating_relations: Vec<String>`、`custom: Custom`、`human_id_command: Vec<CommandStage>`（省いたキーと空の列と null は空の列）、`viewer_command: Option<CommandStage>`・`editor_command: Option<CommandStage>`（省いたキー、空の対応、null か空の列の `args` だけの対応、null は `None`）、`quality_characteristic_exclusions: Vec<QualityCharacteristicExclusion>`（省いたキーと空の列と null は空の列）、`inspection_strengths: BTreeMap<String, Strength>`（契約名から、設定に書いた強さ。省いたキーと空の対応と null は空の対応）、`test_asset_commands: Vec<Vec<CommandStage>>`（外側がコマンド、内側が段。省いたキーと空の列と null は空の列）、`test_asset_files: Vec<PathBuf>`（畳んだ相対パス。同じ）、`test_asset_exclusions: Vec<TestAssetExclusion>`（同じ）、`generated_update_excluded_prefixes: Vec<String>`（同じ） |
| `Config::strength_of` | `&self`、`inspection: &str`（契約名） | `Strength`（設定に書いた強さ。書いていなければ既定の強さで、構造の契約は失敗、つながりの欠けと見直しの義務は報告） |
| `Config::risk_matrix_or_default` | `&self` | `RiskMatrix`（設定の導出表。無ければ組み込みの定義の既定の表） |
| `Location` | なし | `path: PathBuf`、`title: String` |
| `Section` | なし | `value: String`、`heading: String` |
| `RiskMatrix` | なし | `axes: Vec<String>`、`rows: Vec<Vec<String>>` |
| `Custom` | なし | `additions: Vec<Addition>`（組み込みの型への追加）、`item_types`・`relations`（`serde_yaml` の `Value` の列） |
| `Addition` | なし | `type_id: String`、`fields`・`allowed_targets`（`serde_yaml` の `Value` の列） |
| `CommandStage` | なし | `command: String`、`args: Vec<String>`（省いた `args` と null は空の列） |
| `QualityCharacteristicExclusion` | なし | `quality_characteristic: String`、`reason: String` |
| `TestAssetExclusion` | なし | `resource: String`（資産識別子）、`reason: String` |
| `relative_location` | `&Path` | `Option<PathBuf>`（相対パスの `.` と重なった区切りと末尾の区切りを畳んだパス。空のパス、絶対パス、`..` を含むパスなら `None`） |
| `ConfigError` | なし | 下の表の 4 つの variant |

### 誤りの型と文と共通コード

| variant | 文 | 共通コード |
|---|---|---|
| `ConfigError::NotFound { path }` | `config file not found: <path>` | `E_NOTFOUND` |
| `ConfigError::Read { path, source }` | `cannot read the config file <path>: <io の文>` | `io::ErrorKind` から選ぶ |
| `ConfigError::Invalid { path, message }` | `invalid config file <path>: <message>` | `E_INPUT` |
| `ConfigError::AltersBuiltin { path, message }` | `config file <path> changes the built-in definitions: <message>` | `E_INPUT` |

`message` は、違反したキーと値を名指す英語の文にする。文字列の欄の値の型の誤りは、読んだ時点で書かれた文字が残らないので、
値の代わりに、欄の位置と YAML の読んだ種類を名指す。YAML として読めないファイルには名指せるキーが無いので、読めない理由を
名指す。

`quality_characteristic_exclusions` の宣言の誤りの `message` は次のとおりにする。番号は 0 から数える。

| 拒む宣言 | 文 |
|---|---|
| 9 つの品質特性に無い値 | `` quality_characteristic_exclusions[0] has `nosuch`, which is not a quality characteristic `` |
| 長さ 0 の理由 | `` quality_characteristic_exclusions[0] has an empty reason for `safety` `` |
| 同じ品質特性の 2 つ以上の宣言 | `` quality_characteristic_exclusions has `safety` more than once `` |
| キーの無い宣言 | `` quality_characteristic_exclusions[0]: missing field `reason` at line <行> column <列> `` |

`inspection_strengths` の誤りの `message` は次のとおりにする。

| 拒む設定 | 文 |
|---|---|
| 強さを設定できる契約名でない名前 | `` inspection_strengths has `nosuch`, which is not an inspection whose strength can be set `` |
| `failure` と `report` のほかの文字列 | `` inspection_strengths.orphan_item: unknown variant `off`, expected `failure` or `report` at line <行> column <列> `` |

`viewer_command` と `editor_command` の `command` の欠けと空の `message` は、どちらも `viewer_command.command is missing or empty` の形にする。

テスト資産の 3 つのキーの誤りの `message` は次のとおりにする。

| 拒む設定 | 文 |
|---|---|
| 段の無いコマンド | `test_asset_commands[0] has no stages` |
| 段の空の `command` | `test_asset_commands[0][1].command is empty` |
| 空のパス、絶対パス、`..` を含むパス | `` test_asset_files[0] `../x` is not a relative path inside the config directory `` |
| 長さ 0 の `resource` | `test_asset_exclusions[0] has an empty resource` |
| 長さ 0 の理由 | `` test_asset_exclusions[0] has an empty reason for `src/x.rs` `` |
| 同じ `resource` の 2 つ以上の宣言 | `` test_asset_exclusions has `src/x.rs` more than once `` |

`generated_update_excluded_prefixes` の誤りの `message` は次のとおりにする。

| 拒む設定 | 文 |
|---|---|
| 長さ 0 の文字列 | `generated_update_excluded_prefixes[0] is empty` |
| 同じ文字列の 2 つ以上の値 | `` generated_update_excluded_prefixes has `- Status:` more than once `` |

設定ファイルを開いて読めたら、中身が不正で exit code 2 で終わるときも
`info` の `configFile` を記録する。`NotFound` と `Read` のときは記録しない。

## 出典

根拠の決定は次の ADR が持つ。

- [設定ファイルを mitodoke.yaml にし、独自の定義は sara の model.yaml と同じ書き方にする](../adr/config-file-mitodoke-yaml.md)
- [設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にし、mitodoke が不正と定めた書き方だけを除く](../adr/config-notation-from-embedded-sara-core-except-rejected.md)
- [不正な設定と組み込みの定義を変える設定は、設定を読むサブコマンドが処理を始める前に exit 2 で拒む](../adr/invalid-config-rejected-before-processing.md)
- [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて英語のスネークケースで名付け、キーの一覧は設計が持つ](../adr/config-top-level-key-list-held-by-design.md)
- [人の識別子を取るコマンドは設定のキー human_id_command に段の列で書き、シェルを通さずに段をつないで実行する](../adr/human-id-command-key-holds-stages-run-without-shell.md)
- [verify のビューアとエディタは、設定のキー viewer_command と editor_command にコマンド 1 つずつで書く](../adr/viewer-and-editor-commands-as-single-mapping-keys.md)
- [mitodoke が定めていないキーを持つ設定を不正な設定として拒み、独自の定義の中は sara-core の読み方に従う](../adr/unknown-config-keys-rejected-except-in-custom-definitions.md)
- [stale_after の間隔は stale_after_days、対象外の品質特性の宣言は quality_characteristic_exclusions のキーに書く](../adr/stale-after-days-and-quality-characteristic-exclusions-keys.md)
- [対象外の品質特性の宣言は、quality_characteristic と reason を持つ組の列で書く](../adr/quality-characteristic-exclusions-as-characteristic-and-reason-pairs.md)
- [対象外の品質特性の宣言の空の理由は長さ 0 の文字列だけとし、空白だけの理由は受け付ける](../adr/quality-characteristic-exclusion-reason-empty-is-zero-length-only.md)
- [値に無い特性名、理由の無い宣言、同じ特性を重ねた宣言を、不正な設定として拒む](../adr/invalid-quality-characteristic-exclusions-rejected.md)
- [検査の強さは、設定のキー inspection_strengths に契約名から failure か report への対応で書く](../adr/inspection-strengths-key-maps-contract-names-to-failure-or-report.md)
- [検査の強さは、契約名を単位に設定する](../adr/inspection-strength-set-per-contract-name.md)
- [テスト資産の出どころと除外は、test_asset_commands・test_asset_files・test_asset_exclusions の 3 つのキーに書く](../adr/test-asset-commands-files-and-exclusions-as-three-keys.md)
- [列挙のコマンドは段の列の列で書き、人の識別子のコマンドと同じ規則で実行する](../adr/test-asset-commands-as-lists-of-stages-without-shell.md)
- [列挙のコマンドの作業ディレクトリと一覧のファイルのパスの基点を、設定ファイルのあるディレクトリにする](../adr/test-asset-sources-based-on-config-directory.md)
- [テスト資産の除外は、resource と reason を持つ組の列で書く](../adr/test-asset-exclusions-as-resource-and-reason-pairs.md)
- [テスト資産の除外の空の理由は長さ 0 の文字列だけとし、空白だけの理由は受け付ける](../adr/test-asset-exclusion-reason-empty-is-zero-length-only.md)
- [更新漏れの比較で除く行の先頭の文字列は、設定のキー generated_update_excluded_prefixes に並べ、空と重なりを拒む](../adr/generated-update-excluded-prefixes-key-lists-line-prefixes.md)
- [型ごとの置き場所は組み込みの 10 型に必須にして既定を持たず、テスト系の型の置き場所と規則に反するパスと入れ子を拒む](../adr/type-locations-required-without-defaults-and-not-nested.md)
- [区分の一覧を必須にし、一覧の無い設定を空の一覧と同じく拒む](../adr/test-category-list-required.md)
- [section の値と見出しは型ごとに設定し、値を持つ型にだけ必須の section を生成し、risk を書いた設定を拒む](../adr/section-field-generated-only-for-types-with-values.md)
- [省けるキーの空の値は省いたときと同じに扱い、言語の値と間隔の日数の規則に反する設定を拒む](../adr/empty-optional-keys-and-value-rules-for-languages-and-intervals.md)
- [導出表は軸の名前の列と値の組の行で書き、表が risk の独自のフィールドを名指すことを軸の追加の宣言にする](../adr/risk-matrix-axes-declared-by-naming-in-table.md)
- [組み込みの型への追加は同じ id の項目に fields と allowed_targets だけを書き、mitodoke が取り出して組み込みの定義に重ねる](../adr/builtin-type-additions-under-same-id-fields-and-targets-only.md)
- [再確認待ちを伝播させる独自の relation はトップレベルの一覧に並べ、組み込み・未定義・重複の名前を拒む](../adr/propagating-relations-listed-at-top-level-without-builtin-unknown-or-duplicate.md)
- [組み込みのフィールドは status・stale_after・section を除いたものを指し、この 3 つは mitodoke が独自の型にも生成する](../adr/builtin-fields-exclude-status-stale-after-and-section.md)
- [独自のフィールドに使えない名前の一覧を、組み込みの型への追加と独自の型の定義の両方に当てる](../adr/reserved-field-names-rejected-on-all-types.md)
- [組み込みの型に加えてよい独自の relation を、direction が upstream のものに限る](../adr/builtin-types-gain-only-upstream-custom-relations.md)
- [設定の誤りは 1 回の実行で最初に見つけた 1 つだけを報告する](../adr/config-errors-report-first-one-only.md)
- [設定の文字列の欄は、YAML が文字列として読む値だけを受け付ける](../adr/config-strings-accepted-only-as-yaml-strings.md)
