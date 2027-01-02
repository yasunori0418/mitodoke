---
id: "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
type: design
name: "誤りの型の書き方と、入力や環境の誤りへの写し"
description: "誤りの型を thiserror の derive で書き、自分の誤りの型を入れ子で持ち、入力や環境の誤りへの写しをサブコマンドに共通の 1 か所に誤りの型ごとに書く規則と、誤りの variant から共通コードへの表を決める"
section: product-scope
status: stable
satisfies:
  - "REQ-1477f1b9-06c6-4f55-8bce-7239bba01d9c"
  - "REQ-0abd8c28-b3ef-46ee-b111-bd5bd38e4e89"
depends_on:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T08:45:47+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:18:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:10+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:21:47+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:31+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:42:40+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:32+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:30+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:54+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:19+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:57+09:00"
---
# 誤りの型の書き方と、入力や環境の誤りへの写し

## 設計

CLI の誤りの型の書き方と、誤りから exit code 2 の誤り（`RunError`）と共通コードへの写しを決める。モジュールの
役割と依存の向きは [CLI のモジュールを役割で分け、依存の向きを決める](module-roles-and-dependency-direction.md) が
持つ。モジュールごとの公開の関数と誤りの型の表は、モジュールの表を持つ設計が持ち、この設計の規則に従う。

### 誤りの型の書き方

- 誤りの型は thiserror の derive で書く。誤りの文は `#[error(...)]`、原因は `#[source]`、下の層の誤りからの
  変換は `#[from]` で、型の定義の場所に書く。`Display` と `std::error::Error` を手で実装しない
- 型を消す誤りの扱いを使わない。`anyhow` などの型を消す crate を使わず、`Box<dyn Error>` を公開の関数の戻り値に
  しない。公開の関数が返す誤りは、どれも自分の具体の誤りの型にする
- 誤りの型の名前は `Error` で終える
- 誤りの型は、それを返す関数と同じモジュールに置く。誤りの型を 1 つのファイルに集めない

### 原因の持ち方

- 自分の誤りの型は、上の層の誤りの型の variant に入れ子で持ち、`#[from]` か `#[source]` を付ける。呼び出し元は
  上の層の variant を match して、下の層の誤りを取り出す
- 外の crate（sara-core・serde_yaml・chrono・usage-rs・outturn）の誤りは型のまま持たない。包むモジュールの境界で、
  文字列にするか、自分の variant の区別だけを残す
- std の `io::Error` は `#[source]` で型のまま持つ
- `HumanIdError` は例外で、`CommandError` を入れ子で持たず、中身を同じ名前の variant に写す。誤りの文が識別子のコマンドを名指す
  ためである
- 呼び出し元が区別したい原因は、variant を増やして表す。呼び出し元に文字列の中身で原因を読み分けさせない

### 誤りの文

- `Display` の文は、それだけで診断の 1 行になる文にする
- 自分の誤りを入れ子で持つ variant は `#[error(transparent)]` にし、下の層の文をそのまま出す。例外は 4 つある。`InventoryProblem::Command` は、
  `CommandError` の文の前にテスト資産の一覧の出どころを置く。`GeneratedUpdateError` の `Document` と `GeneratedAt` は、`FrontmatterError` と
  `StampError` の文の前に基準の側のファイルのパスを置く。`StampError::Timestamp` は、`TimestampError` の文の前に読めないキーを置く。`VerifyError::Commit` は、
  `GitError` の文の前にコミットするファイルのパスを置く
- `io::Error` を `#[source]` で持つ variant は、文の中にも原因の文を含める
- 文字列の原因を持つ既存の variant の文は変えない。例外として、`BlockError::Other` の文は `cannot extract the
  frontmatter: ` のあとに sara-core の文を続ける形にし、`FrontmatterError` が `Block` を transparent で出したときに
  `read` が返す文を、入れ子にする前と同じに保つ
- 新しい variant の文は英語で書き、パスを持つ variant はそのパスを名指す

### 入力や環境の誤りへの写し

各モジュールの誤りから `RunError` への写しは、`src/cli.rs` の 1 か所に、誤りの型ごとの `From<…> for RunError`
として書く。サブコマンドは同じ誤りの型の写しを自分で書かず、`src/cli.rs` の写しを使う。例外は、原因のファイルの
パスを自分で持たない誤りの型である。

- 今ある写しは、`ConfigError`・`LoadError`・`GenerateError`・`ModelCommandError`・`TemplateError`・`HumanIdError`・
  `GitError`・`GeneratedUpdateError`・`DialogueError` の `RunError` への写しと、
  `UnreadableError`・`IndexError`・`NewError`・`ViolationError`・`GapError`・`CheckError`・`InventoryError`・
  `MatrixError`・`DuplicateAssetError`・`UnreadableStampsError`・`UnreadableDesignsError`・`FreshError`・`VerifyError`・`InteractError` の `Vec<RunError>` への写しである。
  ほかの誤りの型の写しは、その型を使うサブコマンドを作るときに同じ場所へ加える
- 原因のファイルのパスを自分で持たない誤りの型（`TimestampError`・`FrontmatterError` など）は、型ごとの `From`
  では原因を名指せないので、例外として、使うサブコマンドが原因のファイルのパスを添えて写す。`RenderError` は、
  サブコマンドでなく生成のモジュールが `GenerateError::Custom` に包んで設定ファイルのパスを添える。`StampError` と、基準の側の文書の
  `FrontmatterError` は、契約のモジュールが `UnreadableStamp` か `GeneratedUpdateError` に包んでファイルのパスを添える
- `RunError` の `message` には誤りの `Display` の文を置き、`detail` は置かない。例外は次の 4 つの写しである
  - `UnreadableError`: 読み飛ばし 1 つを `E_INPUT` の誤り 1 つにし、`message` を `cannot read <絶対パス>: <読み飛ばしの理由>`、
    `detail` の `path` を絶対パスにする
  - `ViolationError`: 「`sara check`」の項目の違反 1 つを `E_INPUT` の誤り 1 つにし、`message` を
    `<契約名>: <ID> (<絶対パス>): <sara-core の文>`、`detail` の `contract` を契約名、`path` を絶対パスにする。ファイルの分からない
    違反では、文のパスと `detail` の `path` を置かない。ID が複数あるときと無いときの文は
    [gap は読み込みの前提を確かめてから契約を呼び、欠けを失敗の item に、一覧と到達率を result.info と text に出す](gap-reports-connections-and-reach.md) が持つ
  - `UnreadableStampsError`: 読めない値 1 つを `E_INPUT` の誤り 1 つにし、順を保つ。`message` を `<ID> (<絶対パス>): <値の文>`、`detail` の
    `path` を絶対パスにする
  - `UnreadableDesignsError`: 読めない対の JSON 1 つを `E_INPUT` の誤り 1 つにし、順を保つ。`message` を
    `<絶対パス> is not JSON: <理由>`、`detail` の `path` を絶対パスにする
- `InventoryError` は、`InventoryProblem` 1 つを誤り 1 つにし、順を保つ。`message` は `InventoryProblem` の文で、出どころと行番号は文が
  名指すので `detail` を置かない
- `DuplicateAssetError` は、重複した資産（`DuplicateAsset`）1 つを `E_INPUT` の誤り 1 つにし、順を保つ。`message` は `DuplicateAsset` の文で、
  資産識別子とすべての出どころは文が名指すので `detail` を置かない
- `VerifyError` の `Uncommitted` はファイル 1 つを、`Unrecordable` は item 1 つを `E_PRECONDITION` の誤り 1 つにし、順を保つ。パスは文が名指すので
  `detail` を置かない
- 自分の誤りの enum を分ける match と、sara-core の起票の誤りを写す match には、wildcard の腕を置かない。variant が
  増えたら、コンパイルの誤りで写し漏れに気づける。検証の指摘の種類から契約名を引く match も、wildcard の腕を置かない
- `io::ErrorKind` から共通コードを選ぶ match と、sara-core の誤り（`SaraError`）を `BlockError::Other`・
  `ModelError::Invalid`・`PatchError`・`RenderError` に写す箇所には、wildcard の腕やまとめた写しを置いてよい。`io::ErrorKind` は列挙を閉じていない

### `io::ErrorKind` から共通コードを選ぶ規則

`io::Error` を持つ variant の共通コードは、`io::ErrorKind` から選ぶ。選ぶ関数は `src/cli.rs` に非公開で 1 つ
置き、`io::Error` を持つ variant の写しはどれもこの関数を使う。設定のコマンドと git の失敗、`DialogueError`（端末の読み書き、SIGINT の登録、一時ファイルの失敗）、`VerifyError::Questions` は例外で、起動できないときも `io::ErrorKind` に依らず
`E_IO` にする。

| `io::ErrorKind` | 共通コード |
|---|---|
| `NotFound` | `E_NOTFOUND` |
| `PermissionDenied` | `E_PERMISSION` |
| ほかの種類 | `E_IO` |

### variant から共通コードへの表

| 誤り | 共通コード |
|---|---|
| `ConfigError::NotFound` | `E_NOTFOUND` |
| `ConfigError::Read`（設定ファイルを読めない） | `io::ErrorKind` から選ぶ |
| `ConfigError::Invalid`（不正な設定） | `E_INPUT` |
| `ConfigError::AltersBuiltin`（組み込みの定義を変える設定） | `E_INPUT` |
| `LoadError::Model` の `ModelError::Invalid`（文字列をモデルとして解釈できない） | `E_INPUT` |
| `LoadError::Model` の `ModelError::InstallFailed`（install の失敗） | `E_INTERNAL` |
| `LoadError::Internal`（検証が指摘でない sara-core の誤りを返した） | `E_INTERNAL` |
| `GenerateError::Custom`（sara-core が独自の定義を拒んだ） | `E_INPUT` |
| `ModelCommandError::Read`・`Write`（生成物を読めない・書けない） | `io::ErrorKind` から選ぶ |
| `TemplateError::Exists`（書く先にすでにある） | `E_PRECONDITION` |
| `TemplateError::Write`（雛形を書けない） | `io::ErrorKind` から選ぶ |
| `HumanIdError::NotConfigured`（設定に識別子のコマンドが無い）・`Output`（出力を拒んだ） | `E_PRECONDITION` |
| `HumanIdError::Run`（段を起動できない）・`Failed`（段が失敗に数える終わり方をした） | `E_IO` |
| `UnreadableError`（読み飛ばし） | 読み飛ばしたファイルごとに `E_INPUT` |
| `IndexError::Generate`・`Load`・`Unreadable` | 入れ子の誤りの写しのとおり |
| `IndexError::Read`・`Write`（既にある `index.md` か置き場所の下を読めない・`index.md` を書けない） | `io::ErrorKind` から選ぶ |
| `NewError::Rejected`（`new` が自分の規則で拒んだ起票と、sara-core の起票が拒んだ ID・既にある出力先） | `E_PRECONDITION` |
| `NewError::Write`（item のファイルかディレクトリを書けない） | `io::ErrorKind` から選ぶ |
| `NewError::Template`（雛形の 2 度目の差し替え。1 回の実行では起きない） | `E_INTERNAL` |
| `NewError::Generate`・`Load`・`HumanId` | 入れ子の誤りの写しのとおり |
| `NewError::Unreadable`（読み飛ばし） | 読み飛ばしたファイルごとに `E_INPUT` |
| `ViolationError`（「`sara check`」の項目の違反） | 違反ごとに `E_INPUT` |
| `GapError::Generate`・`Load`・`Unreadable`・`Violation` | 入れ子の誤りの写しのとおり |
| `InventoryProblem::Command`（列挙のコマンドを起動できない、段が失敗に数える終わり方をした） | `E_IO` |
| `InventoryProblem::Read`（一覧のファイルを読めない） | `io::ErrorKind` から選ぶ |
| `InventoryProblem::NotUtf8`（コマンドの出力か一覧のファイルの中身が UTF-8 でない） | `E_INPUT` |
| `InventoryProblem::Columns`・`EmptyResource`・`EmptyKind`（列の数が 3 でない行、資産識別子か種別が空の行） | `E_INPUT` |
| `InventoryProblem::KindMismatch`（同じ資産識別子の行の間の種別の食い違い） | `E_INPUT` |
| `CheckError::Generate`・`Load`・`Index`・`Inventory`・`Git`・`GeneratedUpdate` | 入れ子の誤りの写しのとおり |
| `GitError::UnknownRevision`（基準のリビジョンを解決できない）・`NoMergeBase`（`HEAD` との merge-base が無い） | `E_NOTFOUND` |
| `GitError::Run`（git を起動できない）・`Failed`（git リポジトリでないことを含む、ほかの git の失敗）・`Interrupted`（コミットの git が 130 か SIGINT で終わった。コミットが済んでいなかったときだけ、対話ではコミットの失敗に写し、`verify <item>` では誤りに写さず中断にする） | `E_IO` |
| `GeneratedUpdateError::DuplicateId`・`Design`・`NotUtf8`・`Document`・`GeneratedAt`（基準の側の、比べるのに要るものを読めない） | `E_INPUT` |
| `GeneratedUpdateError::Read`（作業ツリーの側の対の JSON の入出力の失敗） | `io::ErrorKind` から選ぶ |
| `UnreadableStampsError`（有効な item の読めない時刻。`fresh` と `verify`） | 読めない値ごとに `E_INPUT` |
| `UnreadableDesignsError`（作業ツリーの側の読めない対の JSON。`fresh` だけ） | 対の JSON ごとに `E_INPUT` |
| `FreshError` のどの variant も | 入れ子の誤りの写しのとおり |
| `VerifyError::Generate`・`Load`・`Unreadable`・`Violation`・`Stamps`・`HumanId`・`Git`・`Dialogue` | 入れ子の誤りの写しのとおり |
| `VerifyError::NotTerminal`・`Deprecated`・`EditorNotConfigured`・`Unrecordable`・`Uncommitted`・`Changed`（`verify` が自分の規則で拒んだ記録） | `E_PRECONDITION` |
| `VerifyError::ItemNotFound`（`<item>` が指す item が無い） | `E_NOTFOUND` |
| `VerifyError::CommentNotUtf8`（コメントのファイルが UTF-8 でない） | `E_INPUT` |
| `VerifyError::Comment`・`Read`・`Write`・`Restore`（コメントか item のファイルを読めない・書けない） | `io::ErrorKind` から選ぶ |
| `VerifyError::Questions`・`Commit`（確認の問いを標準エラーに書けない、コミットの失敗） | `E_IO` |
| `DialogueError` のどの variant も | `E_IO` |
| `InteractError` | 持つ誤りの写しのとおり |
| `CheckError::TestDesign`（対の JSON のディレクトリかファイルを読めない） | `io::ErrorKind` から選ぶ |
| `DuplicateAssetError`（`matrix` が読んだ一覧のテスト資産の重複） | 重複した資産ごとに `E_INPUT` |
| `MatrixError::Generate`・`Load`・`Unreadable`・`Inventory`・`Duplicate` | 入れ子の誤りの写しのとおり |
| `new` の `--` の前の `--by` の 2 回の指定、`check` と `fresh` の `--base` の 2 回の指定、`verify` の引数の 3 つの誤り | `E_INPUT`（`src/cli.rs` が引数を読む段で出す） |

## 出典

根拠の決定は次の ADR が持つ。

- [誤りの型を thiserror の derive で書く](../adr/error-types-derived-with-thiserror.md)
- [型を消す誤りの扱いを使わず、公開の関数は具体の誤りの型を返す](../adr/concrete-error-types-without-type-erasure.md)
- [自分の誤りの型は、上の層の誤りの型に入れ子で持つ](../adr/own-error-types-nested-in-upper-layer-errors.md)
- [外の crate の誤りは包むモジュールの境界で文字列にし、std の誤りは型のまま持つ](../adr/foreign-crate-errors-stringified-at-wrapping-module-boundary.md)
- [誤りの文は、それだけで診断の 1 行になる文にする](../adr/error-message-self-contained-as-one-line-diagnostic.md)
- [誤りの型の名前を Error で終える](../adr/error-type-names-end-with-error.md)
- [誤りの型は、返す関数と同じモジュールに置く](../adr/error-types-placed-with-returning-function.md)
- [入力や環境の誤りへの写しは、サブコマンドに共通の 1 か所に誤りの型ごとに書く](../adr/run-error-mapping-written-once-per-error-type.md)
- [入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする](../adr/common-codes-per-cause-with-own-rule-rejections-as-precondition.md)
- [index は見出しの無い section の値で止まる条件を読み飛ばしの扱いで満たし、section の値を調べる処理を持たない](../adr/index-stops-on-section-value-without-heading-through-scan-skip.md)
- [テスト資産の一覧の誤りは、すべての出どころを読んで出どころと行番号を名指し、すべて報告する](../adr/all-test-asset-inventory-errors-reported-with-source-and-line.md)
- [matrix はテスト資産の重複のすべてを、資産 1 つにつき E_INPUT の誤り 1 つで出す](../adr/matrix-reports-every-duplicate-asset-as-input-error.md)
- [gap は sara check の項目の違反のすべてを、違反 1 つにつき E_INPUT の誤り 1 つで出す](../adr/gap-reports-every-sara-check-violation-as-input-error.md)
