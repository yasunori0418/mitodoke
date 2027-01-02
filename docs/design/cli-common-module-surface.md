---
id: "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
type: design
name: "サブコマンドが共通に使うモジュールが外へ公開する関数と型"
description: "設定・outturn・時刻・端末のモジュールと呼び分けの処理が外へ公開する関数と型を、引数・戻り値・誤りの区別で決める"
section: product-scope
status: stable
satisfies:
  - "REQ-1477f1b9-06c6-4f55-8bce-7239bba01d9c"
  - "REQ-d97dc7f2-36d9-4677-ab39-5cae92843bc5"
  - "REQ-ecc41a24-b465-4ab9-ba1b-e56dc5f8a17c"
  - "REQ-0abd8c28-b3ef-46ee-b111-bd5bd38e4e89"
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
depends_on:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
  - "DSG-e5c2e54c-e8e3-429b-b640-9f30f74c223f"
  - "DSG-492d1939-13ab-48b3-bfa1-cf3aded23b97"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:33:10+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:18:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:12+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:21:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:32+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:43:29+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:34+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:34+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:55+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:20+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:58+09:00"
---
# サブコマンドが共通に使うモジュールが外へ公開する関数と型

## 設計

サブコマンドが共通に使うモジュールが、モジュールの外へ公開する関数と型を決める。モジュールの役割と依存の向きは
[CLI のモジュールを役割で分け、依存の向きを決める](module-roles-and-dependency-direction.md) が持つ。この設計の表に
無い関数・型・メソッド・誤りの区別は、モジュールの外へ公開しない。非公開の関数と型、表の型の非公開のフィールドと
derive、誤りの文面は、実装のときに決める。

| 役割 | ファイル |
|---|---|
| 設定ファイルを探して読むモジュール | `src/config.rs` |
| outturn のエンベロープを組み立て、コードを持つモジュール | `src/outturn.rs` |
| 共通のモジュール（時刻の読み書きと比較） | `src/time.rs` |
| 共通のモジュール（端末からの実行の判定） | `src/terminal.rs` |
| 共通のモジュール（設定のコマンドの段の実行） | `src/command.rs` |
| 共通のモジュール（識別子のコマンドの実行） | `src/human_id.rs` |
| テスト資産の一覧のモジュール | `src/inventory.rs` |
| 置き場所の判定のモジュール | `src/placement.rs` |
| サブコマンドのモジュールのうち、どのサブコマンドにも共通の部分 | `src/cli.rs` |
| 受け入れテストの補助 | `tests/common/mod.rs` |

共通のモジュールの役割は、時刻・端末・設定のコマンドの段の実行・識別子のコマンドの 4 つのファイルが分けて持つ。識別子のコマンドの関数と型は
[人の識別子を取るコマンドを段の列として設定から読み、シェルを通さずに実行して出力を検査する](human-id-command-run-as-stages-without-shell.md) が、テスト資産の一覧の関数と型は
[テスト資産の一覧を設定の出どころから読み、行と種別を確かめて 1 つにまとめ、誤りをすべて返す](test-asset-inventory-read-from-configured-sources.md) が持つ。`src/cli.rs` は、サブコマンドのモジュールの
役割のうち、どのサブコマンドにも共通の部分（共通のオプション `--json`・`--config`・`--help`、呼び分け、出力）を
持つ。サブコマンドごとの引数の型も、呼び分けの処理と同じく `src/cli.rs` に置く。

### crate の型を外へ出さない

| crate | 型を出してよい範囲 |
|---|---|
| chrono | `src/time.rs` の中だけ |
| outturn | `src/outturn.rs` の中だけ。`serde_json` の `Map` と `Value` は `report` の引数に出してよい |
| usage-rs | `src/cli.rs` の中だけ |
| signal-hook | `src/dialogue.rs` の中だけ |
| serde_yaml | `serde_yaml` の `Value` は、独自の定義を渡す `src/config.rs` と `src/generate.rs` の間と、frontmatter の値を渡す `src/frontmatter.rs` と契約のモジュールの間でだけ出してよい |

`src/outturn.rs` は `src/time.rs` を使わず、実行の開始と終了の時刻を文字列で受ける。

### `src/config.rs` の関数と型

| 項目 | 引数 | 戻り値・中身 |
|---|---|---|
| 定数 `FILE_NAME` | なし | `mitodoke.yaml` |
| `path_of` | `working_dir: &Path`、`config: Option<&Path>` | `PathBuf`（設定ファイルとして選ぶ絶対パス。ファイルがあるかは確かめない） |
| `locate` | `working_dir: &Path`、`config: Option<&Path>` | `Result<ConfigFile, ConfigError>` |
| `ConfigFile` | なし | 設定ファイルの絶対パス `path` と、設定ファイルのあるディレクトリ `dir` |
| `ConfigFile::relative` | `&self`、`&Path` | `Option<PathBuf>`（設定ファイルのあるディレクトリからの相対パス） |
| `read` | `file: &ConfigFile` | `Result<Config, ConfigError>`（読んで検証した設定） |
| `Config` | なし | 設定。`locations`・`test_categories`・`sections`・`term_languages`・`stale_after_days`・`risk_matrix`・`propagating_relations`・`custom`・`human_id_command`・`viewer_command`・`editor_command`・`quality_characteristic_exclusions`・`inspection_strengths`・`test_asset_commands`・`test_asset_files`・`test_asset_exclusions`・`generated_update_excluded_prefixes` を持つ |
| `Config::strength_of` | `&self`、契約名 `&str` | `Strength`（`check` でその契約の指摘に働く強さ） |
| `Config::risk_matrix_or_default` | `&self` | `RiskMatrix`（設定の導出表。無ければ既定の表） |
| `relative_location` | `&Path` | `Option<PathBuf>`（畳んだ相対パス。空・絶対・`..` を含むパスは `None`） |
| `Location`・`Section`・`RiskMatrix`・`Custom`・`Addition`・`CommandStage`・`QualityCharacteristicExclusion`・`TestAssetExclusion` | なし | 設定のキーごとの値。形は [設定ファイルのキーと読み込みの検証](config-file-keys-and-validation.md) が持つ |
| `ConfigError` | なし | variant は `NotFound { path }`・`Read { path, source }`・`Invalid { path, message }`・`AltersBuiltin { path, message }` |

`locate` は、`config` があればそのパスを、無ければ作業ディレクトリの `mitodoke.yaml` を選び、上のディレクトリを
探さない。選んだパスが通常のファイルとして無ければ `NotFound` を返す。ディレクトリを指したときと、権限が無くて
調べられないときも `NotFound` にする。`locate` は設定ファイルの中身を読まない。中身を読んで検証するのは `read` で、
規則は [設定ファイルのキーと読み込みの検証](config-file-keys-and-validation.md) が持つ。

絶対パスは、作業ディレクトリと渡されたパスをつなぎ、`.` と `..` を文字の上で畳んで作る。シンボリックリンクは
解決しない。`relative` は、設定ファイルのあるディレクトリの外のパスに `None` を返し、`..` で始まる相対パスを
作らない。外のパスをどう表すかは、呼び出すサブコマンドが決める。

### `src/time.rs` の関数と型

| 項目 | 引数 | 戻り値・中身 |
|---|---|---|
| `Timestamp` | なし | 読んだ時刻。`Eq` と `Ord` は時刻として比べる |
| `Timestamp::is_after` | `&self`、`now: &Timestamp` | `bool`（`now` より厳密に後のときだけ真） |
| `Timestamp::plus_days` | `&self`、`days: u32` | `Option<Timestamp>`（24 時間の `days` 倍だけ後の時刻。表せなければ `None`） |
| `LocalOffset` | なし | 書くときに使う UTC オフセット |
| `LocalOffset::east_seconds` | `i32` | `Option<Self>` |
| `TimestampError` | なし | variant は `Format` と `OutOfRange` |
| `parse` | `&str` | `Result<Timestamp, TimestampError>` |
| `write` | `&Timestamp`、`LocalOffset` | `String` |
| `read_clock` | なし | `(Timestamp, LocalOffset)`（現在時刻とローカルのオフセット） |

時刻を読む crate は chrono（`default-features = false`、features は `std` と `clock`）にする。

受け付ける形は `YYYY-MM-DDTHH:MM:SS` に任意の小数の秒と `Z` か `±hh:mm` が続く形に限る。年は 4 桁に限り、小数の
秒の桁数は限らない。`-00:00` は受け付けて `+00:00` と同じ時刻として扱い、秒の `60` は chrono の読み取りのとおり
受け付ける。誤りは次の 2 つに分ける。

| 入力 | 誤り |
|---|---|
| 空白の区切り、小文字の `t` と `z`、`+0900`、秒の無い形、区切りの無い基本形式、前後の空白 | `Format` |
| 形は合うが存在しない日時（`2026-02-30`、`24:00:00` など） | `OutOfRange` |

`write` は、渡されたオフセットで秒までの形を書き、ゼロのオフセットを `+00:00` と書く。実際の時計とローカルの
オフセットを読むのは `read_clock` だけにする。時間帯の情報が無い環境では、オフセットを `+00:00` にする。ほかの
関数は現在時刻とオフセットを引数で受ける。

### `src/terminal.rs` の関数

| 関数 | 引数 | 戻り値 |
|---|---|---|
| `is_terminal_run` | `stdin_is_terminal: bool`、`stdout_is_terminal: bool` | `bool`（両方が真のときだけ真） |
| `current_run_is_terminal` | なし | `bool`（今の実行の stdin と stdout を調べて `is_terminal_run` に渡した結果） |

判定を外す環境変数は持たない。

### `src/command.rs` の関数と型

| 項目 | 引数 | 戻り値・中身 |
|---|---|---|
| `run` | `stages: &[CommandStage]`、`working_dir: &Path` | `Result<Vec<u8>, CommandError>`（段を前から順につないで実行した、最後の段の標準出力） |
| `Ended` | なし | 失敗した段の終わり方。`Code(i32)` と `Signal(i32)` |
| `CommandError` | なし | variant は `Run { command: String, source: io::Error }`・`Failed { command: String, ended: Ended }` |

段の起動とつなぎ方、失敗に数える終わり方は [人の識別子を取るコマンドを段の列として設定から読み、シェルを通さずに実行して出力を検査する](human-id-command-run-as-stages-without-shell.md) の
「実行」と同じである。`command` は失敗した段の `command` の値で、文は `Run` が `` cannot run `<command>`: <io の文> ``、`Failed` が
`` `<command>` exited with status <n> `` か `` `<command>` was terminated by signal <n> `` になる。共通コードはどちらも `E_IO` にする。
`src/command.rs` には単体のテストを置かず、段のつなぎ方と失敗の数え方は `src/human_id.rs` の、`CommandError` の文は
`src/inventory.rs` の単体のテストが確かめる。

### `src/placement.rs` の関数と型

| 項目 | 引数 | 戻り値・中身 |
|---|---|---|
| `check_placement` | `config: &Config`、`scan_root: &Path`、`type_id: &str`、`dir: &Path` | `Result<(), PlacementError>`（型の item を、そのディレクトリの直下に置けるか） |
| `PlacementError` | なし | variant は `Mismatch { expected: PathBuf }`・`NotCategory`・`OutsideScanRoot { scan_root: PathBuf }`・`OtherLocation { type_id: String }`・`TestRoot` |

`scan_root` と `dir` は、設定ファイルのあるディレクトリからの相対パスで、畳んだ形を渡す。規則は
[new は検査を通した起票を、実行時に差し替えた雛形と sara-core の起票で書く](new-item-written-through-sara-core-init-with-runtime-template.md) の「置き場所の照合」と同じである。`OutsideScanRoot` のほかの
variant の文は [構造の契約を契約のモジュールに置き、item 1 つで判定できる契約と、ほかの item かファイルが要る契約に分ける](structural-contracts-judged-per-item-or-on-whole-graph.md) の `misplaced_item` の表が持つ。

### `src/outturn.rs` の関数と型

| 項目 | 引数 | 戻り値・中身 |
|---|---|---|
| 定数 `SUBJECT`・`FILE_KIND`・`UNKNOWN_COMMAND`・`OUTDATED_FILE` | なし | `documents`・`file`・`mitodoke`・`outdated_file` |
| `Strength` | なし | `Failure`・`Report` |
| `kind_of` | 契約名 `&str` | `String`（item の `kind`） |
| `code_of` | 契約名 `&str`、`Strength` | `String`（`E_MITODOKE_` か `W_MITODOKE_` のコード） |
| `CommonCode` | なし | `Input`・`NotFound`・`Io`・`Permission`・`Precondition`・`Internal` |
| `CommonCode::as_str` | なし | outturn の共通コードの文字列（`E_INPUT` など） |
| `RunError` | なし | exit code 2 の誤り 1 つ。`code`、`message`、`detail` を持つ |
| `Finding` | なし | 指摘 1 つ。`strength` と `message` を持つ |
| `Target` | なし | item の対象。`Document { id, name, file }`・`File { path }`・`Value { value }` |
| `Change` | なし | `Add`・`Modify` |
| `Upstream` | なし | 再確認待ちの item に添える上流 1 つ。`id: String`、`relation: String`、`at: String`（書かれたままの値）を持つ |
| `ResultItem` | なし | item 1 つ。`kind`、`target`、`findings`、`change`、`upstreams: Vec<Upstream>`（再確認待ちのほかは空）を持つ |
| `ResultItem::contract` | 契約名、`Target`、`Finding` の列 | `Option<Self>`（契約と対象の組の item。指摘が無ければ `None`） |
| `ResultItem::file` | 書いたファイルのパス、`Change` | `Self`（`kind` が `file` の item） |
| `ResultItem::outdated_file` | 差分のあるファイルのパス、`Change`、`Strength` | `Self`（`kind` が `outdated_file` で、渡した強さの指摘を持つ item） |
| `ResultItem::leftover_file` | 生成の対象に無いのに残っているファイルのパス、`Strength` | `Self`（`kind` が `outdated_file` で、渡した強さの指摘を持つ item。指摘の文は `is not a generated file` で、`changes[]` に並べない） |
| `CommandKind` | なし | `ReadOnly`・`Writes`・`WritesChecked` |
| `Run` | なし | 実行 1 つ。`command`、`started_at`、`finished_at`、`working_directory`、`info` を持つ |
| `RunInfo` | なし | トップレベルの `info`。`config_file`、`generated_by_env`、`human_id` を持つ |
| `Report` | なし | 組み立てた結果 |
| `Report::exit_code` | なし | `u8`（0・1・2 と、割り込みの中断の 130） |
| `Report::to_json` | なし | `String`（エンベロープ） |
| `Report::to_text` | なし | `String`（汎用の text 出力） |
| `report` | `&Run`、`CommandKind`、`Vec<ResultItem>`、`Option<serde_json::Map<String, serde_json::Value>>`（`result.info`） | `Report` |
| `created_report` | `&Run`、ID、書いたファイルのパス | `Report`（`new` の成功の結果。書いたファイルの item と `result.info` の `id` を持ち、text は `id:` と `file:` の 2 行） |
| `ListedDocument` | なし | 情報の一覧に出す文書 1 つ。`id: String`、`name: String`、`file: PathBuf` を持つ |
| `ReachRate` | なし | 到達率 1 つ。`type_id: &'static str`、`total: usize`、`reached: usize`、`ratio: f64` を持つ |
| `GapInfo` | なし | `gap` の情報の一覧と到達率。`exempt`・`exempt_quality`・`human_judgement`（`Vec<ListedDocument>`）と `reach`（`Vec<ReachRate>`）を持つ |
| `gap_report` | `run: &Run`、`items: Vec<ResultItem>`、`info: &GapInfo` | `Report`（`gap` の結果。`GapInfo` を `result.info` に置き、text では item の節のあとに出す） |
| `CheckInfo` | なし | `check` の、item にしない情報。`contracts_not_run: Vec<&'static str>`（欠けたグラフで働かせなかった契約の名前）と `generated_update_check_skipped: bool`（基準のリビジョンを渡さなかったか）を持つ |
| `check_report` | `run: &Run`、`items: Vec<ResultItem>`、`info: &CheckInfo` | `Report`（`check` の結果。`CheckInfo` のうち、空でない `contracts_not_run` と、真の `generated_update_check_skipped` を `result.info` に置き、text では item のあとに 1 行ずつ出す） |
| `FreshInfo` | なし | `fresh` の、item にしない情報。`generated_update_check_skipped: bool`（`CheckInfo` と同じ）を持つ |
| `fresh_report` | `run: &Run`、`items: Vec<ResultItem>`、`info: &FreshInfo` | `Report`（`fresh` の結果。`FreshInfo` の扱いは `check_report` と同じ） |
| `MatrixCondition` | なし | 対応表の test_condition 1 つ。`document: ListedDocument`、`risks: Vec<ListedDocument>` を持つ |
| `MatrixCase` | なし | 対応表の test_case 1 つ。`document: ListedDocument`、`test_conditions: Vec<MatrixCondition>` を持つ |
| `MatrixAsset` | なし | 設定で外していない資産 1 つ。`resource: String`、`kind: String`、`tests: Vec<String>`、`test_cases: Vec<MatrixCase>` を持つ |
| `ExcludedAsset` | なし | 設定の除外 1 つ。`resource: String`、`reason: String`、`test_cases: Vec<MatrixCase>` を持つ |
| `UnlistedCase` | なし | 一覧に無い資産を指す test_case 1 つ。`resource: String`、`test_case: MatrixCase` を持つ |
| `MatrixInfo` | なし | `matrix` の対応表。`assets: Vec<MatrixAsset>`、`excluded_assets: Vec<ExcludedAsset>`、`test_cases_without_asset: Vec<UnlistedCase>` を持つ。渡された順に出す |
| `matrix_report` | `run: &Run`、`info: &MatrixInfo` | `Report`（`matrix` の結果。`MatrixInfo` を `result.info` に置き、item は持たず、text は対応表だけを出す） |
| `error_report` | `&Run`、`Option<CommandKind>`、`Vec<RunError>` | `Report`（exit code 2 のエンベロープ） |
| `interrupted_report` | `run: &Run`、`message: &str` | `Report`（割り込みの中断のエンベロープ。`errors[]` に `E_MITODOKE_INTERRUPTED` を 1 つ置き、`results[]` は空、`dryRun` は `false`、exit code は 130） |
| `diagnostic_text` | `&[RunError]` | `String`（exit code 2 の診断の文） |

### exit code 2 の原因と共通コード

exit code 2 で終わる誤りには、原因ごとに次の共通コードを置く。`E_INPUT` は「ツールに渡した入力が規則に反する」の
意味で使う。

| 原因 | 共通コード |
|---|---|
| 引数の誤り（`new` では引数を読む段で分かる誤り）、不正な設定、組み込みの定義を変える設定、読めない内容のモデル、読み飛ばし（`check` のほかのサブコマンド）、「`sara check`」の項目の違反（`gap`・`fresh`・`verify`）、有効な item の読めない時刻（`fresh` と `verify`）、`check` のほかのサブコマンドと基準のリビジョンの側で読めない item か対の JSON（`check` の作業ツリーの側の読めない対の JSON は、構造の契約の違反にする）、テスト資産の一覧の行の誤りと種別の食い違い、テスト資産の重複（`matrix`）、UTF-8 でない列挙のコマンドの出力と一覧のファイルとコメントのファイル | `E_INPUT` |
| 読むべき設定ファイルやモデルのファイル、テスト資産の一覧のファイルが無いこと、`init` の書く先の親のディレクトリが無いこと、基準のリビジョンを解決できないこと、merge-base が無いこと、`verify` の `<item>` が指す item か `-f` のファイルが無いこと | `E_NOTFOUND` |
| ファイルか端末の読み書きの失敗、設定のコマンドか git の失敗 | `E_IO` |
| 権限が足りないこと | `E_PERMISSION` |
| 自分の規則で拒んだ起票・記録・初期化（`new` が引数で受けた値を拒むものを含む） | `E_PRECONDITION` |
| モデルの install の失敗、想定外の誤り | `E_INTERNAL` |

設定ファイルが無いことの `E_NOTFOUND` は、設定ファイルを読むサブコマンドが、`src/cli.rs` にある `ConfigError` の
写しを使って出す。

### `info` のキーと item の `file`

トップレベルの `info` のキーは `configFile`（読んだ設定ファイルの絶対パス）・`generatedByEnv`（環境変数
`MITODOKE_GENERATED_BY` から取った値）・`humanId`（設定のコマンドの出力から作った人の識別子）にする。値のある
キーだけを出し、すべて無ければ `info` を出さない。文書を表す item の `info` のキー `file` に、設定ファイルの
あるディレクトリからの相対パスを置く。再確認待ちの item の `info` には、キー `upstreams` に、`id`・`relation`・`at` を持つ要素の配列も置く。キャメルケースにするのは、このトップレベルの `info` のキーだけである。
`result.info` のキーの書き方は、そのキーを出すサブコマンドが決める。

### エンベロープの細部

- 1 つの item に失敗の指摘が複数あるときは、最初の指摘を `error` に置き、残りのメッセージを
  `error.detail.additional` に文字列の配列で置く
- 同じ `kind` と `key` の item は 1 つにまとめる
- 書いたファイルを表す item の `kind` は `file` にする
- item は渡された順のまま並べる
- `CommandKind::ReadOnly` では `changes[]` を出さない
- exit code 2 のエンベロープの `command` は、サブコマンドが決まっていればその名前、決まる前は `mitodoke` に
  する。`dryRun` は、サブコマンドが決まっていればその種類の値、決まる前は `true` にする。サブコマンドは、引数を
  最後まで読めたときに決まる。サブコマンドの名前のあとで引数の誤りが出た実行は、決まる前として扱う

### 汎用の text 出力

`Report::to_text` は次の形で標準出力に出す文を作る。

- item を `kind` ごとにまとめ、`kind` が初めて現れた順に並べる。見出しは `## <kind>` にする
- item 1 つを 1 行にし、タブで区切って `key`・`label`・`file`・コード・メッセージの順に書く。指摘の無い item は
  `key`・`label`・`file` までを書く。warnings が複数ある item は warning ごとに 1 行にする
- `upstreams` を持つ item の行の下に、上流を 1 行ずつ、タブの字下げに続けて `id`・`relation`・`at` のタブ区切りで書く
- `changes[]` は `## changes` の見出しと、`add\t<パス>`・`modify\t<パス>` の行で書く
- item も changes も無い結果は `No findings.` の 1 行にする。例外は `matrix` で、この行を出さない
- `result.info` の中身は出さない。例外は `gap`・`fresh`・`check`・`matrix` である。`fresh` は `fresh_report` が 1 行までを続け、行の形は
  [fresh は前提と時刻を確かめてから見直しの義務の契約を呼び、該当をすべて失敗の item にする](fresh-checks-premises-then-reports-review-obligations.md) が持つ。`check` は `check_report` が 2 行までを続け、行の形は
  [check は読み込みの結果から働かせる契約を決め、設定の強さを付けた指摘を契約の順の item にする](check-selects-contracts-then-applies-configured-strengths.md) が持つ。`gap` は `gap_report` が情報の一覧と到達率の節を続け、節の順と行は
  [gap は読み込みの前提を確かめてから契約を呼び、欠けを失敗の item に、一覧と到達率を result.info と text に出す](gap-reports-connections-and-reach.md) が持つ。`matrix` は `matrix_report` が
  汎用の text 出力の代わりに対応表の節を出し、節の順と行は
  [matrix は、テスト資産ごとに test_case・test_condition・risk を並べ、対応の付かない資産と test_case も出す](../requirements/matrix-lists-test-cases-conditions-and-risks-per-asset.md) が持つ

exit code 2 の診断の文は `error: <文>` の形で標準エラーに出し、標準出力には何も出さない。

### `src/cli.rs` の関数と型

| 項目 | 引数 | 戻り値・中身 |
|---|---|---|
| `Output` | なし | 実行の結果。`stdout`、`stderr`、`exit_code` を持つ。`verify` の対話の画面・警告・確認の問いは、`src/verify.rs` と `src/dialogue.rs` が途中で端末に出し、ここには入れない |
| `run` | `args: &[OsString]`、`working_dir: &Path` | `Output` |
| `From<ConfigError> for RunError` | `ConfigError` | `RunError`（設定ファイルの誤りの写し） |
| `From<LoadError> for RunError` | `LoadError` | `RunError`（読み込みの誤りの写し） |
| `From<GenerateError> for RunError` | `GenerateError` | `RunError`（モデルの生成の誤りの写し） |
| `From<ModelCommandError> for RunError` | `ModelCommandError` | `RunError`（`model` の誤りの写し） |
| `From<TemplateError> for RunError` | `TemplateError` | `RunError`（`init` の誤りの写し） |
| `From<HumanIdError> for RunError` | `HumanIdError` | `RunError`（識別子のコマンドの誤りの写し） |
| `From<UnreadableError> for Vec<RunError>` | `UnreadableError` | `Vec<RunError>`（読み飛ばしの写し。読み飛ばしたファイル 1 つを `E_INPUT` の誤り 1 つにし、順を保つ） |
| `From<IndexError> for Vec<RunError>` | `IndexError` | `Vec<RunError>`（`index` の誤りの写し。読み飛ばしはファイルごとに 1 つ） |
| `From<NewError> for Vec<RunError>` | `NewError` | `Vec<RunError>`（`new` の誤りの写し。読み飛ばしはファイルごとに 1 つ） |
| `From<ViolationError> for Vec<RunError>` | `ViolationError` | `Vec<RunError>`（「`sara check`」の項目の違反の写し。違反 1 つを `E_INPUT` の誤り 1 つにし、順を保つ） |
| `From<GapError> for Vec<RunError>` | `GapError` | `Vec<RunError>`（`gap` の誤りの写し。読み飛ばしはファイルごとに、違反は違反ごとに 1 つ） |
| `From<UnreadableStampsError> for Vec<RunError>` | `UnreadableStampsError` | `Vec<RunError>`（有効な item の読めない時刻の写し。読めない値 1 つを `E_INPUT` の誤り 1 つにし、順を保つ） |
| `From<UnreadableDesignsError> for Vec<RunError>` | `UnreadableDesignsError` | `Vec<RunError>`（作業ツリーの側の読めない対の JSON の写し。JSON 1 つを `E_INPUT` の誤り 1 つにし、順を保つ） |
| `From<GitError> for RunError` | `GitError` | `RunError`（git の誤りの写し） |
| `From<GeneratedUpdateError> for RunError` | `GeneratedUpdateError` | `RunError`（基準の側の読めないものと、対の JSON の入出力の失敗の写し） |
| `From<FreshError> for Vec<RunError>` | `FreshError` | `Vec<RunError>`（`fresh` の誤りの写し。入れ子の誤りの写しのとおり） |
| `From<CheckError> for Vec<RunError>` | `CheckError` | `Vec<RunError>`（`check` の誤りの写し） |
| `From<InventoryError> for Vec<RunError>` | `InventoryError` | `Vec<RunError>`（テスト資産の一覧の誤りの写し。見つけた誤り 1 つを誤り 1 つにし、順を保つ） |
| `From<MatrixError> for Vec<RunError>` | `MatrixError` | `Vec<RunError>`（`matrix` の誤りの写し。入れ子の誤りの写しのとおり） |
| `From<DuplicateAssetError> for Vec<RunError>` | `DuplicateAssetError` | `Vec<RunError>`（テスト資産の重複の写し。重複した資産 1 つを `E_INPUT` の誤り 1 つにし、順を保つ） |
| `From<DialogueError> for RunError` | `DialogueError` | `RunError`（端末とのやりとりの誤りの写し） |
| `From<VerifyError> for Vec<RunError>` | `VerifyError` | `Vec<RunError>`（`verify` の誤りの写し。未コミットの変更はファイルごと、書けない `verified` は item ごとに 1 つ） |
| `From<InteractError> for Vec<RunError>` | `InteractError` | `Vec<RunError>`（対話の誤りの写し。持つ誤りを順に写してつなぐ） |

引数の型とサブコマンドの enum は非公開にする。登録するサブコマンドは `init`・`model`・`index`・`new`・`gap`・`fresh`・`check`・`matrix`・`verify` である。`src/cli.rs` は、各モジュールの
誤りから `RunError` への写しを持ち、今あるのは `ConfigError`・`LoadError`・`GenerateError`・`ModelCommandError`・
`TemplateError`・`HumanIdError`・`UnreadableError`・`IndexError`・`NewError`・`ViolationError`・`GapError`・`CheckError`・`InventoryError`・
`MatrixError`・`DuplicateAssetError`・`UnreadableStampsError`・`UnreadableDesignsError`・`GitError`・`GeneratedUpdateError`・`FreshError`・`DialogueError`・`VerifyError`・`InteractError` の写しである。設定ファイルを読めたかを判定する非公開の関数も持ち、`ConfigError` の `NotFound` と
`Read` のときと、`verify` が設定を読む前に端末からの実行でないと分かったときだけ `configFile` を出さない。この判定は、`GenerateError` を受ける共通の関数と、サブコマンドの誤りの型ごとの関数に
分け、どれも誤りの variant をすべて並べる match で書く。誤りの型ごとの関数は、`GenerateError` の variant の判定を共通の関数に任せる。写しの規則と共通コードの
表は [誤りの型の書き方と、入力や環境の誤りへの写し](error-types-and-run-error-mapping.md) が持つ。

`src/main.rs` には単体のテストを置かない。`src/cli.rs` の単体のテストは、誤りから `RunError` への写しだけを確かめ、
呼び分けの処理は受け入れテストで確かめる。

### 引数の読み取り

- 引数は usage-rs の derive で読み、`unknown_flags = "error"`・`spec_endpoint = false`・
  `disable_version_flag`・`disable_help_subcommand` を書く。`--version`、`__usage_spec__`、`help` サブコマンドは
  持たない。`-h` は `--help` の短い形として残す
- 引数を左から読み、`--help` と引数の誤りは先に現れたほうで決める。`--help` が決めた実行は、`--json` があっても
  使い方の text を標準出力に出して exit code 0 で終わり、エンベロープを出さない。引数の誤りは exit code 2 で終わる
- 引数の読み取りが誤りで終わったときは、引数の列の最初の `--` より前に `--json` という語があればエンベロープを標準出力に出し、
  標準エラーには何も出さない。`--json` が誤りより後ろにあっても同じにする。`--` より後ろの `--json` は数えない
- usage-rs は `--json=false` のような値を見ずに `--json` として扱う。この挙動は直さない
- 使い方と引数の誤りの文には、端末でも色を付けない。引数の誤りは `render_failure_plain` で、使い方は色を
  付けない `render_help_styled` で作る
- text の引数の誤りは、usage-rs が作る診断をそのまま標準エラーに出す。エンベロープの `errors[].message` は
  同じ診断の 1 行目から `error: ` を除いた文にする。`errors[].detail.argument` には、原因のトークンか、usage-rs の
  誤りの値が名指す引数の名前を置く。原因のトークンも引数の名前も持たない種類の誤りでは `detail` を出さない。
  コードは `E_INPUT` にする
- 引数を付けない実行とサブコマンドの無い実行は exit code 2 で終わる。text では使い方を標準エラーに出す。`--json`
  があればエンベロープに `E_INPUT` の誤りを載せ、`errors[].message` を `a subcommand is required` にして
  `detail` を出さない。名指す入力が無いので、この誤りは原因を名指す規則の対象にしない
- `--by` と `--base` の 2 回の指定と、`verify` の 3 つの引数の誤りは、usage-rs が引数を読み終えた
  あとに `src/cli.rs` が設定ファイルを探す前に拒む。`verify` の誤りの文と `detail.argument` は
  [verify に item を渡した実行は、拒む条件を確かめてから 1 本を記録し、git のモジュールを通してコミットする](verify-records-one-item-and-commits-through-git.md) が持つ
- 作業ディレクトリを取れないときは、エンベロープを出さずに診断の文を標準エラーに出して exit code 2 で終わる

引数の誤りの診断だけは、outturn のモジュールでなく引数を読む crate が作る。

### `tests/common/mod.rs` の関数と型

| 項目 | 引数 | 戻り値・中身 |
|---|---|---|
| 定数 `BIN` | なし | ビルドした mitodoke のバイナリのパス |
| `Run` | なし | 実行の結果。`code`、`stdout`、`stderr` を持つ |
| `fixture` | `name: &str` | `tempfile::TempDir`（`tests/fixtures/<名前>/` を写した一時ディレクトリ） |
| `mitodoke` | `dir: &Path`、`args: &[&str]` | `Run` |
| `mitodoke_env` | `dir: &Path`、`args: &[&str]`、`env: &[(&str, &str)]` | `Run`（`mitodoke` に環境変数を足して実行した結果） |
| 定数 `GENERATED_BY_ENV` | なし | `MITODOKE_GENERATED_BY`。実行する補助は、テストが渡さない限り、この環境変数を消す |
| `git` | `dir: &Path`、`args: &[&str]` | なし（失敗すればテストを止める） |
| `git_output` | `dir: &Path`、`args: &[&str]` | `String`（`git` と同じに実行し、パイプで受けた標準出力。`-c core.quotePath=false` を付け、ASCII でないパスも引用符で囲まずに出す） |
| `git_repository` | `dir: &Path` | なし（`dir` を git リポジトリにし、コミットの名前とメールアドレスと `maintenance.auto=false` をその設定に書き、すべてのファイルをブランチ `main` の最初のコミットに入れる） |
| `CountingGit` | なし | 呼ばれた回数を記録してから本物の git を起動する、代わりのコマンド |
| `CountingGit::new` | なし | `Self` |
| `CountingGit::mitodoke` | `&self`、`dir: &Path`、`args: &[&str]` | `(Run, usize)`（代わりのコマンドを `PATH` の先頭に置いて実行した結果と、その実行が git を呼んだ回数） |
| `in_pty` | `program: &Path`、`args: &[&str]`、`dir: &Path` | `Run`（疑似端末で実行した結果） |
| `in_pty_env` | `in_pty` の引数、`env: &[(&str, &str)]` | `Run`（`in_pty` に環境変数を足して実行した結果） |
| `PtySession` | なし | 疑似端末を制御端末にして動かしている途中の mitodoke |
| `PtyStderr` | なし | 標準エラーのつなぎ先。`Terminal`（同じ疑似端末）・`Piped` |
| `PtySession::start` | `dir: &Path`、`args: &[&str]`、`env: &[(&str, &str)]`、`stderr: PtyStderr` | `Self` |
| `PtySession::wait_for` | `&mut self`、`text: &str` | なし（まだ待っていない端末の出力に `text` が出るまで待つ。30 秒待っても出なければテストを止める） |
| `PtySession::send` | `&mut self`、`input: &str` | なし（端末に入力を送る。Ctrl-C は `\x03`、Ctrl-D は `\x04`） |
| `PtySession::interrupt` | `&self` | なし（mitodoke のプロセスだけに SIGINT を送る） |
| `PtySession::finish` | `self` | `Run`（終わりを待った結果。30 秒待っても終わらなければテストを止める。`stdout` は始めからの端末の出力の全体で、`stderr` は `Piped` のときだけ入る） |
| `sh` | なし | `PathBuf`（疑似端末で動かすシェルのパス） |

受け入れテストは Rust の統合テストとして `tests/` に置き、fixture は `tests/fixtures/<名前>/` に置く。疑似端末の
unsafe は `tests/common/mod.rs` の疑似端末の補助に閉じる。git の補助と、git に渡す環境は [受け入れテストは、ビルドしたバイナリを fixture のリポジトリに対して実行する](acceptance-test-execution.md) が持つ。疑似端末の補助を確かめるテストは `tests/cli.rs` に置く。

### 誤りの文の言語

`src` の誤りの型の `Display` の文は、すべて英語にする。引数を読む型の doc コメントは、usage-rs が使い方の本文に
するので英語で書く。

### サブコマンドが加えるもの

- サブコマンドの登録と、サブコマンドごとの引数の型

## 出典

根拠の決定は次の ADR が持つ。

- [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](../adr/cli-split-into-role-modules-combined-by-subcommands.md)
- [Rust で書き、sara-core を crate として組み込む](../adr/rust-cli-embedding-sara-core.md)
- [results[] は 1 つの要素にし、exit 2 の誤りと人の割り込みではトップレベルの errors[] に誤りを置いて results[] を空にする](../adr/envelope-results-emptied-on-input-errors-and-interruption.md)
- [設定ファイルは --config を省いたときは作業ディレクトリのものだけを読み、上のディレクトリへは探さない](../adr/config-read-only-from-working-directory-without-config-option.md)
- [作業ディレクトリは workingDirectory に出し、設定ファイルのパスと、actor の環境変数を含む暗黙の入力の値を info に記録する](../adr/working-directory-and-implicit-inputs-including-keep-actor-recorded-in-envelope.md)
- [info のキーのキャメルケースの綴りは、トップレベルの info に置く暗黙の入力の記録に限る](../adr/implicit-input-info-keys-in-camel-case.md)
- [再確認待ちの item に添える上流は、item の info の upstreams に id・relation・at で並べる](../adr/newer-upstreams-listed-in-item-info.md)
- [更新漏れを検査しなかったことと、欠けたグラフで働かせなかった契約の名前を、result.info の 2 つのキーに分けて記録する](../adr/update-check-skip-and-contracts-not-run-recorded-in-result-info.md)
- [文書を表す item には、どのサブコマンドでも、設定ファイルのあるディレクトリからの文書のパスを添える](../adr/document-items-carry-config-relative-file-path.md)
- [text 出力の見出しと診断の文を英語に固定する](../adr/text-output-and-diagnostics-in-english.md)
- [入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする](../adr/common-codes-per-cause-with-own-rule-rejections-as-precondition.md)
- [受け入れテストを統合テストとして置き、ビルドの check で流す](../adr/acceptance-tests-as-integration-tests-run-by-build-check.md)
- [設定ファイルの絶対パスはリンクを解決せずに作る](../adr/config-file-absolute-path-built-without-resolving-links.md)
- [引数の読み取りに usage-rs を使う](../adr/arguments-parsed-by-usage-rs.md)
- [使い方の表示と引数の誤りは先に現れたほうで決め、使い方の表示が決めた実行は --json があっても使い方だけを出す](../adr/help-or-argument-error-decided-by-first-occurrence.md)
- [受け付ける時刻の書式を、秒までの拡張形式に Z か ±hh:mm が付く形に限る](../adr/timestamp-accepted-form-limited-to-extended-format-with-seconds.md)
- [入力や環境の誤りへの写しは、サブコマンドに共通の 1 か所に誤りの型ごとに書く](../adr/run-error-mapping-written-once-per-error-type.md)
- [組み込みの定義を Rust の定数で持ち、独自の定義は設定と生成のモジュールの間で YAML の値のまま渡す](../adr/builtin-definitions-as-rust-constants-and-custom-passed-as-yaml-values.md)
- [model は生成した内容と違うファイルだけを書き、--check の差分の item の kind を outdated_file にする](../adr/model-writes-only-differing-files-and-reports-outdated-file.md)
- [init は --config で指したパスか作業ディレクトリの mitodoke.yaml に書き、書く先に何かあれば E_PRECONDITION で拒む](../adr/init-writes-config-path-and-refuses-existing-entry.md)
- [設定の誤りは 1 回の実行で最初に見つけた 1 つだけを報告する](../adr/config-errors-report-first-one-only.md)
- [new は区切りの前と後でオプションを分けて読み、区切りの前の --json だけで引数の誤りの出し方を決める](../adr/new-separator-splits-subcommand-options-from-field-values.md)
- [index の検査の実行は、残った index.md を kind が outdated_file の failed の item にし、指摘の文を is not a generated file にする](../adr/index-check-reports-leftover-file-as-outdated-file.md)
