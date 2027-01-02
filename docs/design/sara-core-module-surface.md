---
id: "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
type: design
name: "sara-core を呼ぶモジュールが包む関数と外へ渡す型"
description: "sara-core を呼ぶモジュール・frontmatter の層・読み込みを 1 つにまとめるモジュールが外へ公開する関数と型を、引数・戻り値・中で呼ぶ sara-core の関数で決める"
section: product-scope
status: stable
satisfies:
  - "REQ-1477f1b9-06c6-4f55-8bce-7239bba01d9c"
depends_on:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-a5468c87-cf5a-4d27-b261-d22a083a6ff0"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T08:45:47+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-13T00:43:03+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:18:52+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:13+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:21:52+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:45:01+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:35+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:57+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:21+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:59+09:00"
---
# sara-core を呼ぶモジュールが包む関数と外へ渡す型

## 設計

sara-core を呼ぶモジュール、frontmatter の層、読み込みを 1 つにまとめるモジュールの 3 つが、モジュールの外へ
公開する関数と型を決める。モジュールの役割と依存の向きは
[CLI のモジュールを役割で分け、依存の向きを決める](module-roles-and-dependency-direction.md) が持つ。この設計の表に
無い関数と型は、モジュールの外へ公開しない。表の型のフィールド・メソッド・derive は、実装のときに決める。誤りの型の
規則は [誤りの型の書き方と、入力や環境の誤りへの写し](error-types-and-run-error-mapping.md) が持つ。

| モジュール | ファイル |
|---|---|
| sara-core を呼ぶモジュール | `src/sara.rs` |
| frontmatter の層 | `src/frontmatter.rs` |
| 読み込みを 1 つにまとめるモジュール | `src/load.rs` |

### sara-core の型を外へ出さない

sara-core の型は `src/sara.rs` の外へ出さない。sara-core を呼ぶモジュールは、sara-core の item・グラフ・誤りを
mitodoke の側の具体の型へ写して渡す。trait は挟まず、別の検証エンジンへ差し替えるための抽象化は作らない。
sara-core の型が変わったときに直すのは、この写しの 1 か所になる。

### `src/sara.rs` の関数

| 関数 | 引数 | 戻り値 | 中で呼ぶ sara-core の関数 |
|---|---|---|---|
| `install_model_str` | モデルの YAML の文字列、誤りに示すパス | `Result<(), ModelError>` | `Schema::from_yaml_str`、`schema::install` |
| `render_model` | モデルの YAML の文字列 | `Result<String, RenderError>`（sara-core が読んで書き出した YAML） | `Schema::from_yaml_str`、`Schema::to_yaml` |
| `scan` | 走査の根の列 | `Scan` | `repository::parse_repositories` |
| `body` | 文書の文字列 | `String`（frontmatter の後ろの本文。frontmatter が無いか閉じていなければ全文） | `parser::extract_body` |
| `check` | `&Scan` | `Result<CheckReport, GraphError>` | `service::check_items`（strict を無効にする） |
| `build_graph` | `&Scan` | `Result<DocGraph, GraphError>` | `KnowledgeGraphBuilder`（検証しない） |
| `type_schema` | 型の id | `Option<TypeSchema>`（install したモデルの型の定義。フィールドはモデルの宣言の順。型が無ければ `None`） | `schema::active` |
| `model_schema` | なし | `ModelSchema`（install したモデルの定義のうち、契約が要る値） | `schema::active` |
| `ModelSchema::of` | 型の id | `Option<&ModelType>` | なし |
| `init_item` | `NewItem`、作れたときは `&DocGraph` | `Result<Created, InitError>` | `service::InitService::init` |
| `resolve_type` | 利用者が書いた型の名前 | `Option<String>`（型の id。id、id の `_` を `-` にした綴り、接頭辞の小文字の順に探す。無ければ `None`） | `ItemType::all` |
| `is_item_id` | 値の文字列 | `bool`（sara-core が item の ID として受ける形か） | `ItemId::new` |
| `install_template` | 型の id、雛形の文字列 | `Result<(), TemplateInstalledError>`（その型の文書の雛形を差し替える） | `generator::install_overrides` |
| `patch` | 文書の文字列、`&[Edit]`、誤りに示すファイルのパス | `Result<String, PatchError>` | `parser::patch_frontmatter` |
| `entry_of` | 文書の文字列、キー | `Option<String>`（そのキーの entry） | `parser::frontmatter_entry` |
| `has_frontmatter` | 文書の文字列 | `bool` | `parser::has_frontmatter` |
| `frontmatter_block` | 文書の文字列 | `Result<Option<String>, BlockError>`（区切りの間の YAML の部分。`has_frontmatter` が偽なら `None`） | `parser::extract_frontmatter`、`parser::has_frontmatter` |
| `model_schema_from`（テスト用） | モデルの YAML の文字列 | `ModelSchema`（install せずに読んだもの） | `Schema::from_yaml_str` |
| `passes_under_sara_toml`（テスト用） | `sara_toml: &str`、`scan: &Scan` | `bool`（生成した sara.toml を読み、その `strict_mode` で走査の結果を検証した合否。読み飛ばしは合否に入らない） | `config::load_config`、`service::check_items` |
| `DocGraph::upstream` | 起点の ID、深さの上限 | `Option<Vec<String>>`（届いた item の ID。起点は含まない。複数の経路で届いた ID は 1 度だけ返す。起点が無ければ `None`） | `graph::traverse_upstream` |
| `DocGraph::downstream` | 起点の ID、深さの上限 | `Option<Vec<String>>`（届いた item の ID。起点は含まない。複数の経路で届いた ID は 1 度だけ返す。起点が無ければ `None`） | `graph::traverse_downstream` |
| `DocGraph::links` | `relation: &str` | `Vec<(String, String)>`（その relation を張る側と張り先の ID の組。逆の relation で書いた辺も同じ向きに揃え、重複を除いて ID の順に返す） | `KnowledgeGraph::relationships` |

### `src/sara.rs` の型

| 型 | 表すもの |
|---|---|
| `Doc` | sara-core が item として返したファイル 1 つ。ID、型の id、`name`、`description`、走査の根と根からの相対パス、`status`、モデルが型に宣言したフィールドのうち値が 1 つの文字列のもの（名前から値）、relation（relation の id と先の ID の組）を持つ |
| `Skipped` | 読み飛ばしたファイル 1 つ。パスと、読み飛ばした理由の文字列を持つ |
| `Scan` | 走査の結果。`Doc` の列と `Skipped` の列を持ち、検証に渡す sara-core の item をモジュールの中だけで持つ |
| `Finding` | 検証の指摘 1 つ。`SaraKind`、メッセージ、関わる item の ID、分かるときはファイルを持つ。`InvalidMetadata` で文書を 1 つに絞れないときは、ID を持たず、ファイルに走査の根からの絶対パスを持つ |
| `SaraKind` | 検証の指摘の種類。sara-core の検証の 8 つの種類と 1 対 1 に対応し、契約名を返す |
| `CheckReport` | 検証の結果。`Finding` の列と、作れたときは `DocGraph` を持つ |
| `DocGraph` | ドキュメントグラフ。sara-core のグラフをモジュールの中だけで持ち、mitodoke の ID で受けて mitodoke の型で返す |
| `Edit` | frontmatter の変更 1 つ。キーと entry の文字列を置く `Set` と、キーを消す `Remove` がある |
| `TypeSchema` | 型の定義。型の id、`FieldSchema` の列、張れる relation の id の列（下流の向きの relation を除く）を持つ |
| `FieldSchema` | フィールドの定義。名前、必須かどうか、`FieldKind`、モデルの仮の値（無ければ無し）を持つ |
| `FieldKind` | フィールドの値の種類。`Text`・`Date`・`ItemRef`・`Enum`（選択肢の列を持つ）・`List`（要素の種類を持つ） |
| `ModelSchema` | 契約が要るモデルの定義。`types: Vec<ModelType>` と、モデルのすべての relation の名前（逆向きを含む）の `relations: BTreeSet<String>` を持つ |
| `ModelType` | 契約が要る型 1 つの定義。`id: String`、`fields: Vec<FieldSchema>`、`accepted_relations: BTreeSet<String>`（その型が宣言した relation と、その型を張り先に宣言した relation の逆向きの名前）、`uuid_id: Option<UuidId>` を持つ |
| `UuidId` | UUID を持つ ID の形。UUID の前の部分の `head: String`（接頭辞と区切り）と、UUID の version の桁の `version: char` を持つ。UUIDv4 か UUIDv7 を持ち、UUID の前が接頭辞と文字だけで、UUID で終わる ID の形の型だけが持つ |
| `TemplateInstalledError` | 雛形の 2 度目の差し替え。型の id を持つ |
| `NewItem` | 起票の入力。型の id、ファイル、ID、`name`、`description`、フィールド、relation を持つ |
| `Created` | 起票の結果。ID、型の id、ファイルを持つ |
| `ModelError` | 文字列をモデルとして解釈できないこと（`Invalid`。メッセージを持つ）と、install の失敗（`InstallFailed`。パスを持つ。2 度目の install を含む）を区別する |
| `GraphError` | sara-core が返した誤り。誤りの種類の名前とメッセージを文字列で持つ |
| `RenderError` | `render_model` の失敗。sara-core の理由から、組み立てたモデルの中の位置（項目の番号と行と列）を除いた文を持つ |
| `PatchError` | `patch` の失敗。メッセージを持つ |
| `InitError` | 起票の失敗。型の id がモデルに無いこと（`UnknownType`。型の id を持つ）、ファイルがすでに frontmatter を持つこと（`FrontmatterExists`。ファイルを持つ）、ID が重複すること（`DuplicateId`。ID とファイルを持つ）、オプションが不正なこと（`InvalidOption`。メッセージを持つ）、ファイルの読み書きの失敗（`Io`。`io::Error` を持つ）を区別する |
| `BlockError` | `frontmatter_block` の失敗。開きの `---` が 1 行目に単独で無いこと（`MisplacedOpening`）、閉じの区切りが無いこと（`Unclosed`）、sara-core がほかの誤りを返したこと（`Other`。メッセージを持つ）を区別する |

### モデルの install と走査

モデルは 1 つのプロセスで 1 度だけ、走査の前に install する。sara-core は型と relation の解決に install した
モデルを使い、install の前に走査すると組み込みのモデルで固定されるためである。2 度目の install は
`ModelError::InstallFailed` で返す。モデルは、設定から組み立てた文字列を `install_model_str` で install し、モデルの
ファイルは読まない。`type_schema`・`model_schema`・`resolve_type`・
`init_item` は install した型の定義を引くので、読み込みの後にだけ呼ぶ。install の前に呼ぶと、sara-core が組み込みの
モデルで固定され、そのあとの install が失敗する。`install_template` は 1 つのプロセスで 1 度だけ、最初の起票より前に呼ぶ。
sara-core は最初の描画で雛形を固め、2 度目の差し替えは `TemplateInstalledError` で返す。`render_model` は、組み立てたモデルを sara-core に読ませて検証し、
`Schema::to_yaml` で書き出す。

走査は `parse_repositories` を包む。存在しない走査の根は、読み飛ばしとして返る。グラフを読むサブコマンドは、まだ無い
走査の根を渡さないので、走査の根の無いプロジェクトは item の無い読み込みになる。`sara.toml` は読まず、モデルの
文字列と走査の根を引数で受ける。sara-core は `sara.toml` に書いたパスを作業ディレクトリからの相対で解決するので、
設定ファイルのディレクトリを基準にするパスと食い違いうる。

型ごとの置き場所の共通の親の下にある、item でないが frontmatter に `type:` を持つファイルは、特別に扱わない。
sara-core が読み飛ばしたとおりに、読み飛ばしとして報告する。frontmatter の無いファイルは、sara-core が item
にも読み飛ばしにもしない。

### 検証と、種類から契約名への割り当て

検証は 2 つの関数に分ける。`check` は検証つきで、sara-core の検証を strict を無効にして呼ぶ。`build_graph` は
検証せずにグラフを組み立てる。検証の前段（重複した ID と必須のフィールド）で止まる入力では、`check` はグラフを
作らずに指摘だけを返す。`gap`・`fresh`・`verify` は、指摘が 1 つでもあれば処理を始める前に止まるので、グラフの無いこの入力でも
exit code 2 で終わる。違反で止めない `matrix` は、検証せずに組み立てたグラフを使う。
`export` がこの入力をどう扱うかは、そのサブコマンドを実装するときに決める。

指摘の種類から契約名への割り当ては、sara-core の誤りの enum を wildcard 無しで match して引く。sara-core に
種類が増えると、コンパイルの誤りで気づける。検証の 8 つの種類のほかの誤りが指摘として返ったら、内部の誤りと
して `GraphError` で返す。契約名は次の 9 つである。

| sara-core の種類 | 契約名 |
|---|---|
| `DuplicateIdentifier` | `duplicate_identifier` |
| `InvalidMetadata` | `invalid_metadata` |
| `BrokenReference` | `broken_reference` |
| `CircularReference` | `circular_reference` |
| `InvalidRelationship` | `invalid_relationship` |
| `RedundantRelationship` | `redundant_relationship` |
| `OrphanItem` | `orphan_item` |
| `InvalidId` | `invalid_id` |
| 読み飛ばし | `unreadable_file` |

検証の 8 つの契約名は `SaraKind` から引く。読み飛ばしの契約名は、読み飛ばしの扱いを持つ読み込みを 1 つにまとめる
モジュールが `Skipped` に割り当てる。契約名から `kind` とコードの文字列を組み立てることと、強さの切り替えは、
outturn のモジュールが持つ。

### frontmatter の書き込み

`patch` は文書の文字列を受けて、変えるキーの entry だけを書き換えた文字列を返す。ファイルは読み書きしない。
frontmatter の層は `generated` と `verified` の entry の文字列を作るだけで、`patch` を呼ばない。frontmatter の層は
sara-core を呼ぶモジュールのうち `frontmatter_block` だけを使い、sara-core を呼ぶモジュールは frontmatter の層を使わない。ファイルを読み、entry を作り、`patch` して書き戻す組み合わせは、
frontmatter を書き換えるサブコマンドのモジュール `src/verify.rs` が持つ。手順は
[verify に item を渡した実行は、拒む条件を確かめてから 1 本を記録し、git のモジュールを通してコミットする](verify-records-one-item-and-commits-through-git.md) の「`verified` の書き換え」が持つ。

### `src/frontmatter.rs` の関数と型

frontmatter の層は sara-core を直接使わず、`frontmatter_block` が返した文字列を YAML として `serde_yaml` で読む。

| 関数 | 引数 | 戻り値 | 中で呼ぶ sara-core の関数 |
|---|---|---|---|
| `read` | 文書の文字列 | `Result<Frontmatter, FrontmatterError>` | なし（`src/sara.rs` の `frontmatter_block` を呼ぶ） |
| `generated_entry` | `by` と `at` の文字列 | `String`（`generated` の entry） | なし |
| `check_generated_by` | `by: &str` | `Result<(), GeneratedByError>`（空の値と、二重引用符・バックスラッシュ・LF・CR を含む値を拒む） | なし |
| `verified_entry` | `verified` の要素（`by` と `at` の組）の列 | `String`（`verified` の entry） | なし |
| `record_verification` | `entry: Option<&str>`（いまの `verified` の entry。キーが無ければ `None`）、`by: &str`、`at: &str` | `Result<String, VerifiedFormError>`（同じ `by` の最後の要素の `at` を替えるか、要素を末尾に足した entry） | なし |

| 型 | 表すもの |
|---|---|
| `Frontmatter` | 読んだ frontmatter。OKF のキー（`generated`・`verified`・`stale_after`・`sources`）の値と、すべてのキーの名前と値を書かれた順に並べた `entries: Vec<(String, Value)>`、YAML のコメントを含む区切りの間の文字列の `raw: String` を持つ |
| `GeneratedByError` | `generated.by` に使えない値。空の値（`Empty`。文は `is empty`）と、使えない文字を含む値（`Forbidden`。文は `has a double quote, a backslash or a line break`）を区別する |
| `VerifiedFormError` | `verified` に書けない形。要素のあるインラインの形（`Inline`。文は `has a verified written inline`）、リストでない値（`NotList`。文は `has a verified that is not a list`）、ブロックのリストの中のインラインの要素（`InlineElement { index: usize }`。番号は 0 から数え、文は `has a verified[<n>] written inline`）、行の書き換えで扱えないほかの形（`Unsupported`。文は `has a verified that cannot be updated line by line`）を区別する |
| `FrontmatterError` | frontmatter を読めなかった理由。区切りの切り出しの失敗（`Block`。`BlockError` を入れ子で持つ）、YAML として読めないこと（`Yaml`。メッセージを持つ）、YAML としては読めたがトップレベルが mapping でないこと（`NotMapping`）を区別する |

frontmatter の `---` の区切りの切り出しは sara-core に委ねる。`read` は `frontmatter_block` を呼び、返った文字列を
そのまま YAML として読む。読む文字列は sara-core が item を読むときと同じになり、末尾の改行は無く、CRLF は LF に
なる。`frontmatter_block` は、`has_frontmatter` が偽の入力に `Ok(None)` を返し、それ以外の入力では空のパスを渡して
`extract_frontmatter` を呼ぶ。`MissingFrontmatter` を `MisplacedOpening` に、`InvalidFrontmatter` を `Unclosed` に
写し、ほかの誤りは種類を列挙せずに `Other` に写す。`read` は `frontmatter_block` が返した `BlockError` を、
`FrontmatterError` の `Block` に入れ子で持つ。

開きの `---` が 1 行目に単独で無い入力は、先頭の空白を除いて `---` で始まるが、1 行目が前後の空白を除いて `---`
だけの行でない入力である。sara-core の `has_frontmatter` は先頭の空白を除いて `---` で始まれば frontmatter を持つ
と判定し、`extract_frontmatter` は前後の空白を除いて `---` だけの 1 行目を開きの区切りとして扱う。この入力では sara-core の 2 つの判定の規則が食い違うので、誤りとして
区別する。区切りの位置と誤りの区別、`Ok(None)` を返す入力と `has_frontmatter` が偽の入力が同じであることは、
`src/sara.rs` の単体のテストで固定する。

### `src/load.rs` の関数と型

| 関数 | 引数 | 戻り値 | 中で呼ぶ sara-core の関数 |
|---|---|---|---|
| `load` | 組み立てたモデルの文字列、誤りに示すパス、走査の根の列 | `Result<Loaded, LoadError>` | なし（`src/sara.rs` の `install_model_str`・`scan`・`check`・`body` と、`src/frontmatter.rs` の `read` を呼ぶ） |
| `readable` | `Loaded` | `Result<Loaded, UnreadableError>`（読み飛ばしが無ければそのまま返し、あれば読み飛ばしのすべてを誤りにする） | なし |
| `conforming` | `loaded: Loaded` | `Result<Conforming, ViolationError>`（検証の指摘が無ければ item とグラフを返し、あれば指摘のすべてを誤りにする。`readable` の後に通す） | なし |
| `LoadedDoc::is_active` | なし | `bool` | なし |
| `Loaded::unchecked_graph` | なし | `Result<DocGraph, GraphError>` | なし（`src/sara.rs` の `build_graph` を呼ぶ） |

| 型 | 表すもの |
|---|---|
| `Loaded` | 1 つの読み込みの結果。`LoadedDoc` の列、`Skipped` の列、`Finding` の列と、作れたときは `DocGraph` を持つ |
| `LoadedDoc` | `Doc` と、読めたときはそのファイルの `Frontmatter` と本文の組 |
| `UnreadableError` | 読み飛ばしを誤りにしたもの。`Skipped` の列を持ち、文は `cannot read <数> files under the scan root` |
| `Conforming` | 読み飛ばしも「`sara check`」の項目の違反も無い読み込みの結果。`docs: Vec<LoadedDoc>` と `graph: DocGraph` を持つ |
| `ViolationError` | 「`sara check`」の項目の違反を誤りにしたもの。`findings: Vec<Finding>` を契約名・ID・文の順に持ち、文は `the document graph has <数> sara check violations` |
| `LoadError` | モデルの誤り（`Model`。`ModelError` を入れ子で持つ）と、`check` が指摘でない sara-core の誤りを返したこと（`Internal`。`GraphError` を入れ子で持つ）を区別する |

公開の `load` は、組み立てたモデルの install から始める。install のあとの部分（走査、frontmatter の読み取り、`check`）は
非公開の関数に切り出す。モデルは 1 つのプロセスで 1 度しか install できないので、install 済みのプロセスで
読み込みを繰り返し確かめるときは、この非公開の関数を使う。

`load` は必ず `check` を呼び、指摘と、作れたときはグラフを結果に入れる。`load` から `build_graph` は呼ばない。
`Loaded` は走査の結果を非公開の欄に持ち、`Loaded::unchecked_graph` はそこから `build_graph` で検証しないグラフを作る。
検証の前段で止まってグラフが無い読み込みでも、読めた item のすべてからグラフを作る。`new` が起票の直前に、
`matrix` が対応表を作る前に呼び、ほかのサブコマンドは呼ばない。
読み込みで frontmatter の層が読むのは、`Doc` と `Skipped` のファイルだけである。`Doc` のファイルは 1 度だけ読み、同じ文字列から
frontmatter と本文を取る。ファイルを読めなければ本文は無しにする。`LoadedDoc::is_active` は、`status` が
`deprecated` でないことを判定する。

`load` は読み飛ばしを結果に入れたまま返す。`check` は読み飛ばしを item にするためである。`check` のほかのグラフを
読むサブコマンドは、`load` の直後に `readable` を通し、読み飛ばしがあれば止める。「`sara check`」の項目の違反でも止める
`gap`・`fresh`・`verify` は、そのあとに `conforming` を通す。`status` が `deprecated` の item の違反も数える。sara-core の検証は
指摘の並びを決めないので、`conforming` が並べ替える。

sara-core が item として返したが frontmatter の層が読めない文書（キーが重複した frontmatter など）は、文書の列に
frontmatter 無しで残し、同じパスを読み飛ばしにも加える。item の集合は sara-core の読み込みと同じままにし、読めない
ことは読み飛ばしとして表に出す。

読み飛ばしたファイルも frontmatter の層で読み、読めなかった理由を sara-core の読み飛ばしの理由に添える。ファイル
として読めないもの（存在しない走査の根など）は、sara-core の理由のままにする。

## 出典

根拠の決定は次の ADR が持つ。

- [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](../adr/cli-split-into-role-modules-combined-by-subcommands.md)
- [new は入力を検査してから、実行時に差し替えた雛形と sara-core の起票で item のファイルを書く](../adr/new-writes-item-through-sara-core-init-with-runtime-template.md)
- [new は型の ID の書式に従って採番し、採番と ID の重複の確かめは既存の item のグラフを渡して sara-core に任せる](../adr/new-numbers-ids-by-type-id-format-with-existing-items-graph.md)
- [frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめ、基準の側の文書も同じ層で読む](../adr/frontmatter-layer-reads-working-tree-items-and-base-side-documents.md)
- [frontmatter の区切りの切り出しを sara-core に委ね、frontmatter の層は sara-core を呼ぶモジュールの関数を呼ぶ](../adr/frontmatter-delimiters-extracted-through-sara-core.md)
- [Rust で書き、sara-core を crate として組み込む](../adr/rust-cli-embedding-sara-core.md)
- [item は sara-core の読み込みが返したファイルとし、mitodoke は自分で走査しない](../adr/items-are-files-returned-by-sara-core-loader.md)
- [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](../adr/scan-skips-fail-check-and-block-graph-commands.md)
- [matrix は、検証の前段の違反があるグラフでも止めず、検証せずに組み立てたグラフで対応表を出す](../adr/matrix-runs-on-graph-with-prevalidation-violations.md)
- [モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](../adr/unreadable-model-exits-without-builtin-fallback.md)
- [グラフを読むサブコマンドはコミットした model.yaml を読まず、設定から組み立てたモデルを install する](../adr/graph-commands-install-model-built-from-config.md)
- [走査の根がまだ無いときは、読み飛ばしにせず item の無い読み込みにする](../adr/missing-scan-root-loaded-as-no-items.md)
- [model.yaml は組み立てたモデルを sara-core で検証して書き出し、生成のコメント 1 行だけを先頭に置く](../adr/model-yaml-serialized-by-sara-core-with-one-comment.md)
- [sara の検証の種類ごとに契約名を割り当て、kind とコードを契約名から導く](../adr/contract-name-per-sara-validation-kind.md)
- [宣言の無い frontmatter のキーを違反にし、その型を張り先に宣言した relation の逆向きの名前は受け付ける](../adr/undeclared-frontmatter-keys-per-type-allowing-inverse-relations.md)
- [ID の置き場所の検査は、フル ID を id・すべての relation・item を指すフィールドの値に限り、UUID を持たない ID の形の型を外す](../adr/id-placement-check-by-id-format-allowing-relations-and-item-refs.md)
- [既定の強さでの sara check と check の合否の一致は、check のモジュールの単体のテストで確かめる](../adr/sara-check-parity-verified-by-check-module-unit-test.md)
- [自分の誤りの型は、上の層の誤りの型に入れ子で持つ](../adr/own-error-types-nested-in-upper-layer-errors.md)
- [外の crate の誤りは包むモジュールの境界で文字列にし、std の誤りは型のまま持つ](../adr/foreign-crate-errors-stringified-at-wrapping-module-boundary.md)
