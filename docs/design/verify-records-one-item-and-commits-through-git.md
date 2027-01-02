---
id: "DSG-d50c3734-69a7-44d3-8b8a-fca9143b0a46"
type: design
name: "verify に item を渡した実行は、拒む条件を確かめてから 1 本を記録し、git のモジュールを通してコミットする"
description: "verify の引数の形、item の解決、拒む条件と順、コメントのオプション、verified の書き換え方、確認の問いの取り出し、git の 2 つの呼び方、結果、公開の項目、誤りの型と共通コードを決める"
section: product-scope
status: stable
satisfies:
  - "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
  - "REQ-73949e27-20a9-4df4-9265-a7d7048d22fe"
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
depends_on:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
  - "DSG-efb1072b-3421-4784-b4b5-8fd77bfd606b"
  - "DSG-ffb10a4e-2815-4179-b197-8f68d408e1d4"
  - "DSG-492d1939-13ab-48b3-bfa1-cf3aded23b97"
  - "DSG-e5c2e54c-e8e3-429b-b640-9f30f74c223f"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T08:45:47+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:08+09:00"
---
# verify に item を渡した実行は、拒む条件を確かめてから 1 本を記録し、git のモジュールを通してコミットする

## 設計

`mitodoke verify <item>` が 1 本の人の確認を記録する手順と、対話も使う記録の書き方・確認の問い・git の呼び方を決める。
守る規則は [verify は端末での人の入力があるときだけ人の確認を記録する](../requirements/human-verification-recording.md) と
[verify は、solution と use_case の確認を記録する前に確認の問いを表示する](../requirements/verify-shows-review-questions.md) が、対話の手順は
[verify の対話は番号の行入力で選ばせ、設定のビューアとエディタを端末のまま起動し、終わり方ごとに記録をコミットする](verify-dialogue-reads-numbers-and-runs-viewer-and-editor.md)
が持つ。この設計の表に無い関数と型は、ほかの設計の公開の項目の表にあるものを除き、モジュールの外へ公開しない。

### 引数

形は `mitodoke verify <item> [-m <text> | -f <path> | -e]` と `mitodoke verify -i` の 2 つで、共通の `--json`・`--config`・`--help` を受け付ける。
使い方の文は `Record a human verification of an item` にする。

| 引数 | `VerifyArgs` の欄 | 説明の文 |
|---|---|---|
| `<item>` | `item: Option<String>` | `The ID or the file of the item to record` |
| `-i`、`--interactive` | `interactive: bool` | `Choose items and record them in a dialogue` |
| `-m`、`--message <text>` | `message: Option<String>` | `The comment, used as the body of the commit message` |
| `-f`、`--file <path>` | `file: Option<PathBuf>` | `The file that holds the comment` |
| `-e`、`--editor` | `editor: bool` | `Write the comment with editor_command of the config file` |

引数の誤りは、設定ファイルを探す前に拒む。

| 誤り | 見つける所 | 文 | `detail.argument` |
|---|---|---|---|
| `-i` と `<item>`・`-m`・`-f`・`-e` の併用、`-m`・`-f`・`-e` のうち 2 つ以上の併用 | usage-rs（`group` と `conflicts`） | usage-rs の文 | usage-rs が名指す引数の名前 |
| 同じオプションの 2 回の指定。短い形と長い形を 1 回ずつ書いたものを含む | usage-rs（`VerifyArgs` の `args_override_self = false`） | 同じ | 同じ |
| 値の無い `-m` と `-f`。続く引数が `-` で始まるとき（`-m "-x"`）も、値が無いものとする。`-` 1 文字だけは値として読む | usage-rs | 同じ | 長い形のオプション |
| 未知のオプション（`--all` を含む） | usage-rs | 同じ | 書かれたオプション |
| `<item>` も `-i` も無い | `src/cli.rs` | `verify needs an item or --interactive` | `item` |
| `-i` と `--json` の併用 | `src/cli.rs` | `--interactive cannot be used with --json` | `--json` |
| `-f` の値が `-` | `src/cli.rs` | `--file does not read standard input; give the path of a file` | `--file` |

`-` で始まる文は、`--message=-x` か `-m=-x` の形で渡せる。

usage-rs の必須の `group` は使わない。どちらも無い実行の誤りの文が、足りない引数を 1 行目で名指さないためである。

### 処理の順

2 番目からを `run` が持つ。どの誤りでも、ファイルを変えずに（14 のあとでは元の内容に戻して）exit code 2 で終える。

| 順 | 処理 | 使う関数 | 止める誤り |
|---|---|---|---|
| 1 | 設定ファイルを選び、端末からの実行かを調べる（`src/cli.rs` が呼ぶ） | `config::locate`、`terminal::current_run_is_terminal` | 設定ファイルが無い |
| 2 | 端末からの実行であることを確かめる | なし | `NotTerminal` |
| 3 | 設定を読んで検証し、モデルを組み立てる | `generate::prepare` | 不正な設定 |
| 4 | 人の識別子を取る | `human_id::human_id` | 識別子のコマンドの誤り |
| 5 | item を読み、読み飛ばしと「`sara check`」の項目の違反が無いことを確かめる | `load::load`、`load::readable`、`load::conforming` | 読み込みの誤り、読み飛ばし、違反 |
| 6 | `<item>` が指す item を決める | なし | `ItemNotFound` |
| 7 | item が `deprecated` でないこと、`-e` があれば `editor_command` があることを確かめる | なし | `Deprecated`、`EditorNotConfigured` |
| 8 | 有効な item のすべての時刻を読めることを確かめる | `freshness::readable` | 読めない時刻 |
| 9 | `verified` に書けることを確かめる。4 の識別子と現在時刻で、書く文書の文字列を一度作る | `frontmatter::record_verification`、`sara::patch` | `Unrecordable` |
| 10 | 対象のファイルに未コミットの変更が無いことを確かめる | `git::uncommitted` | git の誤り、`Uncommitted` |
| 11 | `-f` があれば、コメントのファイルを読む | なし | `Comment`、`CommentNotUtf8` |
| 12 | `solution` と `use_case` なら、確認の問いを標準エラーに書く | なし | 標準エラーに書けない |
| 13 | 現在時刻を取る。`-e` があれば、そのあとに SIGINT を受け始め、エディタを開いてコメントを受ける | `time::read_clock`、`Dialogue::start`、`Dialogue::edit` | SIGINT を登録できない、エディタの失敗 |
| 14 | 対象のファイルを読み直し、9 で読んだ中身と同じことを確かめる。`-e` が無ければここで SIGINT を受け始め、記録を書く | `time::write`、`Dialogue::start`、9 と同じ関数 | `Changed`、SIGINT を登録できない、読み書きの失敗 |
| 15 | 対象のファイルをコミットする | `git::commit` | コミットの失敗 |

- 設定を読む前に終わる 2 では、`info` の `configFile` を記録しない。4 を通った実行は、そのあとで失敗しても `humanId` を記録する
- `at` に書く時刻は 13 で取る。9 の時刻は形を確かめるためだけに使い、書かない。エンベロープの `startedAt` は使わない
- 確認の問いとエディタの画面は、`run` が途中で端末に出す。結果は `src/cli.rs` が最後に出す
- 13 でエディタが割り込みで終われば、何も書かずに `Outcome::Interrupted` を返す。15 で git が 130 か SIGINT で終われば（`GitError::Interrupted`）、
  対象のファイルを `git::uncommitted` でもう一度調べる。未コミットの変更が無ければコミットは済んでいるので、成功として `Outcome::Recorded` を
  返す。あれば、書いたファイルを元の内容に戻してから `Outcome::Interrupted` を返す。調べる git が失敗したら、コミットの失敗と同じに扱い、
  `VerifyError::Commit` の `source` に調べる git の誤りを入れる
- SIGINT を受け始めるのは、記録を書く直前（`-e` があればエディタを開く直前）からにする。それまでの SIGINT は既定の動作のままで、
  `mitodoke` は何も書かずにその場で終わり、`--json` でもエンベロープを出さない。受け始めたあとは SIGINT を受けても終わらず、続けるかは
  子（エディタか git）の終わり方だけで決める

### `<item>` の解決

1. ID が `<item>` と完全に一致する item を探す。`deprecated` の item も探す範囲に入れ、7 で拒む
2. 無ければ、`<item>` を実行したディレクトリにつないだパスと、item のファイルのパスを、どちらもシンボリックリンクを解決した
   絶対パスにして比べる。作業ディレクトリへの経路にリンクがあっても、絶対パスで指した item が見つかる

どちらでも見つからなければ `ItemNotFound` にする。ID の一部、item でないファイル、無いファイルは、どれもこの誤りになる。

### コメント

| 出どころ | コメントにするもの |
|---|---|
| `-m` | 引数の文 |
| `-f` | ファイルの中身。相対パスは、実行したディレクトリを基点にする。UTF-8 でなければ拒む |
| `-e` | エディタが終わったあとの文面から、`#` で始まる行を除いたもの。文面は [verify の対話は番号の行入力で選ばせ、設定のビューアとエディタを端末のまま起動し、終わり方ごとに記録をコミットする](verify-dialogue-reads-numbers-and-runs-viewer-and-editor.md) の「エディタの文面」が持つ |

どれも、前後の空行を除く。空白だけの行も空行に数える。残りが空なら、コミットの本文を書かない。

### `verified` の書き換え

`frontmatter::record_verification` は、`verified` の entry の文字列、`by`、`at` を受けて、新しい entry の文字列を返す。entry は
`sara::entry_of` で切り出し、返った entry は `sara::patch` の `Edit::Set` で文書に戻す。ファイルの読み書きと、この組み合わせは
`src/verify.rs` が持つ。

| いまの `verified` | 新しい entry |
|---|---|
| キーが無い、null、空のリスト | `verified_entry` が作る、要素 1 つのブロックの形のリスト |
| ブロックの形のリストで、`by` が一致する要素がある | 一致する最後の要素の `at` の行の値だけを替える。値は二重引用符で囲み、行の字下げと行末のコメントは残す |
| ブロックの形のリストで、一致する要素が無い | 最後の要素の後ろに、いまの要素と同じ字下げで `by` と `at` の 2 行を足す |

- `by` は、YAML として読んだ文字列どうしで比べる。書かれた引用符の違いは問わない
- 作った entry を YAML として読み直し、期待する値（いまの値の `at` を 1 つ替えたものか、要素を 1 つ足したもの）と同じことを
  確かめてから返す。違えば `Unsupported` にする。複数の行にまたがる `at` やアンカーのように、行の書き換えで扱えない形を、壊さずに拒める
- `verified` のほかのキーが変わらないことは、`sara::patch` が確かめる。改行の形（LF か CRLF）も `sara::patch` が保つ

書き込みは、いまのファイルに中身を上書きし、別のファイルに書いてから置き換えることはしない。読み取り専用のファイルでは失敗する。
書き込みが途中で失敗したときと、15 のコミットが失敗したか、130 か SIGINT で終わってコミットが済んでいなかったときは、読んだときの内容を書き戻す。書き戻しも失敗したら、
`Restore` で両方の失敗と戻せなかったファイルのパスを示し、exit code 2 で終える。git が割り込みで終わったときも 130 にしない。記録が
未コミットのまま残り、人の対処が要るためである。

### 確認の問いの取り出し

型ごとの確認の問いは、`src/verify.rs` の非公開の関数が、有効な `quality` のうち `review_question_for` がその型を指すものから、
`quality` の ID の順に取り出す。`run` と `interact` は同じ関数を使う。

- 節は行の形だけで決める。`## 仕様` だけの最初の行の次から、`## ` で始まる次の行の前までとし、コードフェンスは見分けない。節の中の小節は含める
- `## 仕様` の行が無ければ、H1 を含む本文の全体を問いにする
- どちらも、前後の空行を除く
- 問い 1 本は、`Review questions: <quality の name>` の行、空行、問いの本文、空行の順に出す

### git の呼び方

`src/git.rs` に 2 つの関数を加える。作業ディレクトリは設定ファイルのあるディレクトリで、パスはそこからの相対で渡す。

| 関数 | コマンド |
|---|---|
| `uncommitted` | `git --no-optional-locks --literal-pathspecs status --porcelain=v1 -z --ignored --untracked-files=all --no-renames -- <パス>…` |
| `commit` | `git --literal-pathspecs commit --quiet --only --cleanup=verbatim --file=- -- <パス>` |

- `uncommitted` は、対象のファイルが何本でも git を 1 回だけ呼ぶ。出力に並ぶパスのすべてを、未コミットの変更のあるファイルとして返す
- 出力のパスは、設定ファイルのあるディレクトリでなく、git リポジトリの根からの相対になる。`uncommitted` はこれを直さずに返し、
  診断の文も根からの相対パスで名指す
- `--untracked-files=all` は、利用者の設定 `status.showUntrackedFiles` に依らず追跡していないファイルを出すために渡す。`--ignored` だけでは、
  ignore されたファイルが親のディレクトリの名前にまとめられる
- `commit` はメッセージを標準入力に書く。`--only` で、ほかのファイルのステージ済みの変更を含めずに残す。`--cleanup=verbatim` は、
  利用者の設定 `commit.cleanup` に依らず、コメントの `#` で始まる行と空行を残すために渡す
- メッセージは、件名 `docs(<型>): <ファイル名から .md を除いたもの>` と、コメントがあれば空行とコメントにする
- hook と署名は利用者の設定のままにする。`commit` は、hook の出力が読めるように標準エラーを端末に流し、`LC_ALL` を変えない。
  標準エラーを受けないので、失敗の文は終わり方（`exited with status <n>`）になる
- `commit` の標準出力はパイプで受けて捨てる。`--json` の標準出力をエンベロープだけにするためである
- コミットする変更が無いとき（同じ人が同じ秒のうちに記録し直し、`at` が変わらなかったとき）は git が失敗するので、コミットの失敗にする。
  `--allow-empty` は渡さない
- git が exit code 130 か SIGINT で終われば `GitError::Interrupted` を返す。`post-commit` hook の実行中に受けたときは、コミットを作り終えたあとでも SIGINT で
  終わるので、コミットが済んだかは呼ぶ側が `uncommitted` で確かめる。hook が割り込みで終わっても git がほかの exit code で終われば、ほかの失敗と同じにする
- merge の途中のように git がパスを指したコミットを受け付けないときも、コミットの失敗にする

### 結果

`run` が返したパスから、`src/cli.rs` が outturn のモジュールの汎用の `report` で結果を作る。

- item は、書いたファイル 1 つの `ResultItem::file(<パス>, Change::Modify)` にし、`CommandKind::Writes` で渡す。`result.info` は出さない
- text は汎用の text 出力で、`## file` の節にファイルの行を、`## changes` の節に `modify` の行を出す
- 確認の問いは、`--json` があっても標準エラーに出す
- `Outcome::Interrupted` の実行は、`outturn::interrupted_report` で作り、exit code 130 で終わる。文は
  `verify was interrupted; nothing is recorded` にし、`--json` が無ければ標準エラーに `error: <文>` を出す

### 公開の関数と型

| ファイル | 項目 | 引数 | 戻り値・中身 |
|---|---|---|---|
| `src/verify.rs` | `run` | `file: &ConfigFile`、`request: Request<'_>`、`env: Environment<'_>`、`used: &mut Used` | `Result<Outcome, VerifyError>` |
| `src/verify.rs` | `interact` | `file: &ConfigFile`、`env: Environment<'_>` | `Result<Ending, InteractError>`（対話） |
| `src/verify.rs` | `Request<'a>` | なし | `item: &'a str`、`comment: CommentSource<'a>` |
| `src/verify.rs` | `CommentSource<'a>` | なし | `None`・`Message(&'a str)`・`File(&'a Path)`・`Editor` |
| `src/verify.rs` | `Environment<'a>` | なし | `terminal: bool`、`working_dir: &'a Path` |
| `src/verify.rs` | `Used` | なし | `human_id: Option<String>`（作った人の識別子） |
| `src/verify.rs` | `Outcome` | なし | `Recorded(PathBuf)`（設定ファイルのあるディレクトリからの相対パス）・`Interrupted`（エディタか git が割り込みで終わった） |
| `src/verify.rs` | `Ending` | なし | `Finished`（最後まで、中断を選んだ、入力の終わり、対象が無い）・`Interrupted` |
| `src/verify.rs` | `InteractError` | なし | `errors: Vec<VerifyError>`（1 つ以上。対話を止めた誤り、コミットの失敗の順） |
| `src/verify.rs` | `VerifyError` | なし | 下の表の variant |
| `src/verify.rs` | `UncommittedError` | なし | `paths: Vec<PathBuf>`（1 つ以上） |
| `src/verify.rs` | `UnrecordableError` | なし | `items: Vec<Unrecordable>`（1 つ以上） |
| `src/verify.rs` | `Unrecordable` | なし | `id: String`、`path: PathBuf`（絶対パス）、`reason: UnrecordableReason` |
| `src/verify.rs` | `UnrecordableReason` | なし | `Verified(VerifiedFormError)`・`Patch(PatchError)` |
| `src/git.rs` | `uncommitted` | `working_dir: &Path`、`files: &[PathBuf]` | `Result<Vec<PathBuf>, GitError>` |
| `src/git.rs` | `commit` | `working_dir: &Path`、`file: &Path`、`message: &str` | `Result<(), GitError>` |

`record_verification` と `VerifiedFormError` は [sara-core を呼ぶモジュールが包む関数と外へ渡す型](sara-core-module-surface.md) が、
`interrupted_report` は [サブコマンドが共通に使うモジュールが外へ公開する関数と型](cli-common-module-surface.md) が、`Dialogue` は
[verify の対話は番号の行入力で選ばせ、設定のビューアとエディタを端末のまま起動し、終わり方ごとに記録をコミットする](verify-dialogue-reads-numbers-and-runs-viewer-and-editor.md)
が持つ。`src/verify.rs` は git を直接起動しない。

### 誤りの型と文と共通コード

| 誤り | 文 | 共通コード |
|---|---|---|
| `NotTerminal` | `verify needs stdin and stdout to be a terminal` | `E_PRECONDITION` |
| `Generate`・`Load`・`Unreadable`・`Violation`・`Stamps`・`HumanId`・`Git` | 入れ子の誤りの文 | 入れ子の誤りの写しのとおり |
| `ItemNotFound { item }` | `` `<item>` is not the ID or the file of an item `` | `E_NOTFOUND` |
| `Deprecated { id, path }` | `<ID> (<path>) is deprecated` | `E_PRECONDITION` |
| `EditorNotConfigured` | `--editor needs editor_command in the config file` | `E_PRECONDITION` |
| `Unrecordable(UnrecordableError)` | item 1 つを誤り 1 つにし、`<ID> (<path>): <理由の文>` | `E_PRECONDITION` |
| `Uncommitted(UncommittedError)` | ファイル 1 つを誤り 1 つにし、`<根からの相対パス> has uncommitted changes` | `E_PRECONDITION` |
| `Comment { path, source }`（`-f` のファイルを読めない） | `cannot read the comment file <path>: <io の文>` | `io::ErrorKind` から選ぶ |
| `CommentNotUtf8 { path }` | `the comment file <path> is not UTF-8 text` | `E_INPUT` |
| `Read { path, source }`・`Write { path, source }`（item のファイル） | `cannot read <path>: <io の文>`、`cannot write <path>: <io の文>` | `io::ErrorKind` から選ぶ |
| `Changed { path }`（9 のあとで item のファイルの中身が変わった） | `<path> changed while verify was running` | `E_PRECONDITION` |
| `Questions { source }`（標準エラーに書けない） | `cannot show the review questions: <io の文>` | `E_IO` |
| `Dialogue(DialogueError)` | 入れ子の誤りの文 | 入れ子の誤りの写しのとおり |
| `Commit { path, source: GitError }` | `cannot commit <path>: <GitError の文>` | `E_IO` |
| `Restore { path, cause, source }`（書き戻しの失敗。`cause` は元の失敗の文で、git が割り込みで終わったときは `GitError::Interrupted` の文） | `<cause>; cannot restore <path>: <io の文>` | `io::ErrorKind` から選ぶ |

`path` は、断りの無いものは絶対パスで書く。`src/verify.rs` は受け入れテスト `tests/verify.rs` で確かめ、
問いの節の切り出しとコメントの整形だけは、文字列を受ける非公開の関数にして単体のテストでも確かめる。`record_verification` と git の 2 つの関数は
それぞれのモジュールの単体のテストで確かめる。受け入れテストで起こせないときは、調べ直しの git の失敗と
書き戻しの失敗は、git と書き込みの結果を差し替えられる `src/verify.rs` の非公開の関数の単体のテストで、本物の git を起動せずに確かめる。
同じ秒の記録し直しは、変更の無いファイルのコミットが失敗することを `src/git.rs` の単体のテストで確かめる。

## 出典

根拠の決定は次の ADR が持つ。

- [verify に item を渡した実行は、対話を持たずに 1 本の人の確認を記録する](../adr/verify-with-item-records-without-dialogue.md)
- [verify に渡す item は、ID の完全一致、ファイルのパスの順に解決する](../adr/verify-item-argument-resolved-by-id-then-path.md)
- [verify に item を渡した実行のコメントは、-m・-f・-e のどれか 1 つで渡し、渡さなくてもよい](../adr/verify-item-comment-given-by-message-file-or-editor-option.md)
- [verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](../adr/verify-dialogue-started-only-by-interactive-option.md)
- [verify は all のオプションを持たず、対話は確認済みの item を確認の対象にしない](../adr/verify-has-no-all-option-and-never-targets-confirmed-items.md)
- [verify は端末からの実行でだけ人の確認を記録し、item を渡した実行そのものを確認の入力とみなす](../adr/verify-records-human-verification-only-in-terminal-runs.md)
- [人の識別子は、端末からの実行であることを確かめたあと、item を表示する前に取る](../adr/human-id-taken-before-showing-items.md)
- [verify は、有効な item の時刻を fresh と同じ範囲で確かめ、読めなければ item を表示する前に終える](../adr/verify-stops-when-judgement-timestamps-unreadable.md)
- [verify は同じ人の最後の verified の要素の at だけを書き換え、無ければ末尾に要素を足す](../adr/verify-updates-own-latest-verified-element-or-appends-in-block-style.md)
- [verified の at には、人が記録すると決めた時点の時刻を書く](../adr/verified-at-written-with-time-of-recording.md)
- [確認の問いは、quality の本文の最初の仕様の節の中身を出す](../adr/review-questions-shown-from-first-specification-section.md)
- [同じ型を指す確認の問いが複数あるときは、quality の ID の順につないで出す](../adr/review-questions-shown-in-id-order.md)
- [verify は、status が deprecated の quality が持つ確認の問いを表示しない](../adr/deprecated-review-questions-not-shown.md)
- [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](../adr/verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
- [verify の割り込みは、crate の signal-hook で受ける](../adr/interrupt-signal-received-through-signal-hook.md)
- [verify は、入力待ちの割り込みと、ビューアかエディタが割り込みで終わったことと、item を渡した実行のコミットが割り込みで済まなかったことを中断とし、割り込みを表す exit code で終える](../adr/interrupt-at-prompt-or-in-viewer-or-editor-exits-as-interrupted.md)
- [verify は git を直接起動せず、git のモジュールの関数だけを通して呼ぶ](../adr/verify-calls-git-only-through-git-module.md)
- [results[] は 1 つの要素にし、exit 2 の誤りと人の割り込みではトップレベルの errors[] に誤りを置いて results[] を空にする](../adr/envelope-results-emptied-on-input-errors-and-interruption.md)
- [入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする](../adr/common-codes-per-cause-with-own-rule-rejections-as-precondition.md)
