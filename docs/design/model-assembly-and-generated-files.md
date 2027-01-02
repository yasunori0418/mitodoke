---
id: "DSG-ba614ade-8866-4b49-9568-02e476dd8c4b"
type: design
name: "組み込みの定義と設定からモデルを組み立て、model と init がファイルを書く"
description: "組み込みの定義の置き場所、モデルの組み立てと生成物の内容、model と init の書き方と結果、生成・model・init のモジュールが外へ公開する関数と型を決める"
section: product-scope
status: stable
satisfies:
  - "REQ-76368939-a62b-47cb-b334-8bd7d7ee8389"
  - "REQ-ba6cb998-94a0-4806-bd9a-db9a83484991"
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
  - "REQ-01efc4d0-bec2-44d7-8592-0f7adc81a236"
  - "REQ-f319e7d0-8a0b-4c3f-92fc-b855e7e90652"
depends_on:
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
  - "DSG-4e5433cd-56bb-4008-a16b-f42f236f19c4"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T01:36:48+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:19+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:22:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:43+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:45:39+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:48+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:28+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:05+09:00"
---
# 組み込みの定義と設定からモデルを組み立て、model と init がファイルを書く

## 設計

組み込みの定義の持ち方、組み込みの定義と設定からモデルを組み立てる手順、`model` と `init` が書くファイルと結果を決める。
設定のキーと検証は [設定ファイルのキーと読み込みの検証](config-file-keys-and-validation.md) が、モジュールの役割と依存の
向きは [CLI のモジュールを役割で分け、依存の向きを決める](module-roles-and-dependency-direction.md) が持つ。この設計の表に
無い関数と型は、ほかの設計の公開の項目の表にあるものを除き、モジュールの外へ公開しない。

| 役割 | ファイル |
|---|---|
| 組み込みの定義のモジュール | `src/builtin.rs` |
| 生成のモジュール | `src/generate.rs` |
| `model` のサブコマンドのモジュール | `src/model.rs` |
| `init` のサブコマンドのモジュール | `src/init.rs` |

直接の依存に加えるのは `serde`（derive）だけにする。sara.toml は文字列で組み、`toml` は加えない。サブコマンドの引数の型
（`model` の `--check`）は `src/cli.rs` に置く。

### 組み込みの定義

組み込みの 12 型・11 の relation・フィールドの定義を、`src/builtin.rs` に Rust の定数で持つ。検査と生成は、型・relation・
フィールドの名前をここから使う。

| 項目 | 中身 |
|---|---|
| 型の名前の定数 12 個（`SOLUTION` … `TEST_CASE`） | `&str` |
| `FIXED_LOCATION_TYPES` | 置き場所を設定に書かない 2 型（test_condition・test_case） |
| `TEST_ROOT` | `docs/test` |
| `STATUS`・`STALE_AFTER`・`SECTION`・`LIKELIHOOD`・`IMPACT`・`LEVEL`・`TERM_NAME_PREFIX`・`ID_FORMAT` | `&str` |
| `RISK_EXEMPT`・`INFRASTRUCTURE_EXEMPT`・`HUMAN_JUDGEMENT`・`QUALITY_CHARACTERISTIC`・`TECHNIQUE`・`RESOURCE` | `&str`。契約が読むフィールドの名前 |
| `REFINES`・`DERIVES_FROM`・`SATISFIES`・`THREATENS`・`MITIGATES`・`COVERS`・`FOLLOWS`・`SUPERSEDES` | `&str`。契約が数える relation の名前 |
| `PROPAGATING_RELATIONS` | `[&str; 7]`。再確認待ちを伝播させる組み込みの relation。`SUPERSEDES` を除く上の 7 つをこの順に並べたもの |
| `QUALITY_CHARACTERISTICS` | `[&str; 9]`。risk の品質特性の値を model.yaml の enum の順に並べたもの |
| `SCORE_VALUES` | high・medium・low |
| `OKF_KEYS`・`SARA_KEYS` | frontmatter で OKF と sara が読むキー |
| `RESERVED_FIELDS` | 独自のフィールドに使えない 10 個の名前。`STATUS`・`STALE_AFTER`・`SECTION`、`OKF_KEYS` のうち `stale_after` を除く 3 つ、`SARA_KEYS` から組む |
| `FieldType` | `Text`・`Date`・`Enum`（値の列）・`TextList` |
| `FieldDef` | `name`・`display_name`・`field_type`・`required`・`placeholder` |
| `TypeDef` | `id`・`display_name`・`prefix`・`parent_types`・`fields`・`allowed_targets`・`stale_after_required` |
| `Direction` | `Upstream`・`Peer` |
| `RelationDef` | `id`・`display_name`・`inverse`・`inverse_display_name`・`direction` |
| `STATUS_FIELD` | `status` のフィールドの定義 |
| `TYPES` | 12 型の `TypeDef`。フィールドと relation の名前と品質特性の値は、上の定数があればそれを使う |
| `RELATIONS` | 11 の `RelationDef`。relation の名前は、上の定数があればそれを使う |
| `DEFAULT_RISK_MATRIX` | 既定の導出表の 9 行 |
| `STRUCTURAL_CONTRACTS` | `&[&str]`。強さを設定できる構造の契約の名前。先頭に「`sara check`」の項目の 8 つを `duplicate_identifier`・`invalid_metadata`・`broken_reference`・`circular_reference`・`invalid_relationship`・`redundant_relationship`・`orphan_item`・`invalid_id` の順に置き、ほかを要件の列挙の順に続ける |
| `CONNECTION_CONTRACTS` | `&[&str]`。つながりの欠けの契約の名前。`gap` の節の順に並べる |
| `REVIEW_OBLIGATION_CONTRACTS` | `&[&str]`。見直しの義務の契約の名前。`fresh` の節の順に並べる |
| `inspections` | `impl Iterator<Item = &'static str>`。上の 3 つの列をこの順につないだもの。`check` の item の並びの順になる |
| `type_def` | 型の名前から `Option<&'static TypeDef>` |
| `is_relation` | 組み込みの relation の名前か。逆の relation の名前も真にする |

3 つの契約名の列には、実装した契約の名前だけを入れる。設定の検証は、この列に無い名前を拒む。

### モデルの組み立て

生成のモジュールは、組み込みの定義と設定からモデルを組み立て、sara-core を呼ぶモジュールの `render_model` で検証して
書き出す。

- 組み込みの型には、組み込みの定義に、設定の組み込みの型への追加（フィールドと張れる relation）を重ねる
- 独自の型は、設定に書いた定義をそのまま使う
- 型ごとのフィールドの並びは、用語の別言語の名前 → 組み込みのフィールド → 独自のフィールド → `section` → `status` →
  `stale_after` にする。表示名は `Name (<言語>)`・`Section`・`Status`・`Stale After` にする
- `status` は必須の enum（draft・stable・deprecated）にし、独自の型にも生成する。`stale_after` は組み込みの型では組み込みの
  定義のとおり（`solution` では必須）、独自の型には任意で生成する
- `section` は、設定が値を持つ型にだけ、設定の値を許す必須の enum として生成する。risk の値はテストの区分の一覧にする
- `term_languages` の言語ごとに、`ubiquitous_term` に任意の text の `name_<言語>` を生成する
- relation は、組み込みの 11 と設定の独自の relation を、逆の relation と組にして並べる

### 生成物

生成物は、設定ファイルのあるディレクトリの直下に `model.yaml` と `sara.toml` の名前で書く。

- model.yaml は、`render_model` が sara-core の `Schema::to_yaml` で書き出した YAML の前に、次の 1 行を置く。ほかの
  コメントとアンカーは持たない

  ```
  # Generated by mitodoke model from mitodoke.yaml. Do not edit.
  ```
- sara.toml は、同じ 1 行のあとに `model_schema = "model.yaml"`、`[repositories]` の `paths`（走査の範囲 1 つ。設定ファイルの
  あるディレクトリと同じなら `"."`）、`[validation]` の `strict_mode = true` を書く
- 走査の範囲は、型ごとの置き場所と `docs/test` のすべてを含む最も深いディレクトリにする

グラフを読むサブコマンドは、コミットした model.yaml を読まず、組み立てたモデルを `install_model_str` で install する。
生成のモジュールの `prepare` が、検証した設定、組み立てたモデルの文字列（model.yaml と同じ内容）、走査の根の絶対パスを
返す。走査の根がまだ無ければ、読み込みに渡す走査の根の列を空にする。

### `model`

`model::run` は、生成 → 計画 → 適用のステップの関数を `Result` の `and_then` でつなぐ。

- 計画では、model.yaml と sara.toml のそれぞれについて、無ければ `add`、内容がバイト列として違えば `modify`、同じなら
  何もしないと決める。両方を調べてから書く
- `--check` の無い実行は、`add` と `modify` のファイルだけを書き、`kind` が `file` の item にする。途中で書けなかったときは、
  先に書いたファイルは残る
- `--check` は書かず、`add` と `modify` のファイルを `kind` が `outdated_file` の `failed` の item にし、`changes[]` に書く
  はずだった変更を並べる。指摘の文は、違うときを `differs from the generated content`、無いときを `does not exist` にする
- text 出力の見出しは `## file` と `## outdated_file` になる

### `init`

- 書く先は `config::path_of` が決める。`--config` があればそのパス、無ければ作業ディレクトリの `mitodoke.yaml` にする
- 書く先にファイル・ディレクトリ・シンボリックリンク（指す先の無いものを含む）があれば、何も書かずに `TemplateError::Exists`
  で終える。書く先の親のディレクトリが無ければ `TemplateError::Write`（`E_NOTFOUND`）で終える
- 書いた `mitodoke.yaml` を `add` の item にし、`key` は設定ファイルのあるディレクトリからの相対パスにする。設定ファイルを
  読まないので、`info` に `configFile` を記録しない
- 雛形 `TEMPLATE` は、組み込みの 10 型の置き場所を `docs/` の下に英語の題で置き、`test_categories` を `general` の 1 つ、
  `stale_after_days` を `solution: 90` にし、省けるキーを英語のコメントの例で示す。雛形を書き換えずに `model` が読めることを
  単体のテストで確かめる

### ステップの関数

| モジュール | ステップ（順） |
|---|---|
| `generate` | `prepare`（`config::read` → `assemble` → `render`）。sara.toml は `sara_toml`（走査の範囲は `scan_root`） |
| `model` | `generate::generate` → `plan` → `apply` |
| `init` | `config::path_of` → `write_template` |

各ステップの関数に単体のテストを書く。

### 公開の関数と型

| モジュール | 項目 | 引数 | 戻り値・中身 |
|---|---|---|---|
| `src/config.rs` | `path_of` | `working_dir: &Path`、`config: Option<&Path>` | `PathBuf` |
| `src/sara.rs` | `install_model_str` | モデルの YAML の文字列、誤りに示すパス | `Result<(), ModelError>` |
| `src/sara.rs` | `render_model` | モデルの YAML の文字列 | `Result<String, RenderError>` |
| `src/sara.rs` | `RenderError` | なし | sara-core の理由から、組み立てたモデルの中の位置を除いた文を持つ |
| `src/generate.rs` | 定数 `MODEL_FILE`・`SARA_TOML_FILE`・`HEADER` | なし | `model.yaml`・`sara.toml`・生成のコメントの行 |
| `src/generate.rs` | `Generated` | なし | `model_yaml: String`、`sara_toml: String` |
| `src/generate.rs` | `Prepared` | なし | `config: Config`、`model_yaml: String`、`scan_root: PathBuf`（走査の根の絶対パス） |
| `src/generate.rs` | `Prepared::roots` | なし | `Vec<PathBuf>`（走査の根があれば `scan_root` の 1 つ、無ければ空） |
| `src/generate.rs` | `prepare` | `file: &ConfigFile` | `Result<Prepared, GenerateError>` |
| `src/generate.rs` | `generate` | `file: &ConfigFile` | `Result<Generated, GenerateError>` |
| `src/generate.rs` | `GenerateError` | なし | `Config(ConfigError)`・`Custom { path, message }` |
| `src/outturn.rs` | 定数 `OUTDATED_FILE`、`ResultItem::outdated_file` | 差分のあるファイルのパス、`Change`、`Strength` | `Self` |
| `src/model.rs` | `run` | `file: &ConfigFile`、`check: bool` | `Result<Vec<ResultItem>, ModelCommandError>` |
| `src/model.rs` | `ModelCommandError` | なし | `Generate(GenerateError)`・`Read { path, source }`・`Write { path, source }` |
| `src/init.rs` | 定数 `TEMPLATE` | なし | 雛形の文字列 |
| `src/init.rs` | `run` | `working_dir: &Path`、`config: Option<&Path>` | `Result<Vec<ResultItem>, TemplateError>` |
| `src/init.rs` | `TemplateError` | なし | `Exists { path }`・`Write { path, source }` |

あとの機能の処理だけが使う関数（設定から独自の型の名前の一覧を返す関数など）は
ここに入れず、使う機能を作るときに加える。

### 誤りの型と文と共通コード

| 型::variant | 文 | 共通コード |
|---|---|---|
| `GenerateError::Config` | `ConfigError` の文（transparent） | `ConfigError` の写しのまま |
| `GenerateError::Custom { path, message }` | `invalid config file <path>: custom: <sara-core の理由>` | `E_INPUT` |
| `ModelCommandError::Generate` | transparent | `GenerateError` の写しのまま |
| `ModelCommandError::Read`・`Write` | `cannot read <path>: <io の文>`・`cannot write <path>: <io の文>` | `io::ErrorKind` から選ぶ |
| `TemplateError::Exists { path }` | `<path> already exists; init does not overwrite it` | `E_PRECONDITION` |
| `TemplateError::Write { path, source }` | `cannot write <path>: <io の文>` | `io::ErrorKind` から選ぶ（親が無ければ `E_NOTFOUND`） |

## 出典

根拠の決定は次の ADR が持つ。

- [model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](../adr/model-generated-from-config.md)
- [生成する sara.toml は、model.yaml の場所・走査の範囲・既定の強さの check と合否が揃う検証の設定の 3 つだけを持つ](../adr/sara-toml-holds-scan-scope-and-validation-matching-default-strengths.md)
- [index と model の --check は、比べるコミットしたファイルが無いことも差分として exit 1 で終える](../adr/missing-committed-file-counted-as-check-diff.md)
- [init が作る設定ファイルは、solution の stale_after の間隔を 90 日にする](../adr/init-sets-solution-interval-to-90-days.md)
- [init は初期の mitodoke.yaml だけを作る](../adr/init-creates-nothing-but-config-file.md)
- [サブコマンドを init・new・gap・fresh・index・matrix・model・verify・export・check に分け、init は初期の設定ファイルを生成する](../adr/subcommands-split-ten-ways-with-init-creating-config.md)
- [組み込みの 12 型・relation・フィールドの定義をコードの 1 か所に持ち、名前をそこから公開する](../adr/builtin-definitions-held-in-one-place-in-code.md)
- [組み込みの定義を Rust の定数で持ち、独自の定義は設定と生成のモジュールの間で YAML の値のまま渡す](../adr/builtin-definitions-as-rust-constants-and-custom-passed-as-yaml-values.md)
- [model は model.yaml と sara.toml を設定ファイルのあるディレクトリの直下に書き、中のパスをそこからの相対パスにする](../adr/generated-model-files-written-beside-config.md)
- [グラフを読むサブコマンドはコミットした model.yaml を読まず、設定から組み立てたモデルを install する](../adr/graph-commands-install-model-built-from-config.md)
- [model.yaml は組み立てたモデルを sara-core で検証して書き出し、生成のコメント 1 行だけを先頭に置く](../adr/model-yaml-serialized-by-sara-core-with-one-comment.md)
- [model は生成した内容と違うファイルだけを書き、--check の差分の item の kind を outdated_file にする](../adr/model-writes-only-differing-files-and-reports-outdated-file.md)
- [走査の根がまだ無いときは、読み飛ばしにせず item の無い読み込みにする](../adr/missing-scan-root-loaded-as-no-items.md)
- [verify の対話を始めたあとの失敗と、model・index・new の書き込みの途中の失敗では、それまでに書いたものを残して入力や環境の誤りで終える](../adr/written-files-kept-when-verify-fails-after-start-or-model-index-new-write-fails.md)
- [init は --config で指したパスか作業ディレクトリの mitodoke.yaml に書き、書く先に何かあれば E_PRECONDITION で拒む](../adr/init-writes-config-path-and-refuses-existing-entry.md)
- [init の雛形は組み込みの 10 型を docs の下に置き、区分を general の 1 つにし、省けるキーを例のコメントで示す](../adr/init-template-places-builtin-types-under-docs.md)
