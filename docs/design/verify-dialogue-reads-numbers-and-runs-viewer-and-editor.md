---
id: "DSG-84ff9485-01e9-4818-90ec-9822589ded7f"
type: design
name: "verify の対話は番号の行入力で選ばせ、設定のビューアとエディタを端末のまま起動し、終わり方ごとに記録をコミットする"
description: "verify の対話の画面の文、番号の行入力、入力のスレッドと signal-hook、子の終わり方、設定のキーが無いときの動作と警告、エディタの文面、終わり方ごとのコミットと exit code、公開の項目と誤りを決める"
section: product-scope
status: stable
satisfies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
  - "REQ-1477f1b9-06c6-4f55-8bce-7239bba01d9c"
  - "REQ-73949e27-20a9-4df4-9265-a7d7048d22fe"
depends_on:
  - "DSG-d50c3734-69a7-44d3-8b8a-fca9143b0a46"
  - "DSG-c31e3230-fadf-405f-97a8-53a375d100c6"
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T13:56:25+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:01+09:00"
---
# verify の対話は番号の行入力で選ばせ、設定のビューアとエディタを端末のまま起動し、終わり方ごとに記録をコミットする

## 設計

`mitodoke verify -i` の対話の進め方と、端末とのやりとりを持つモジュール `src/dialogue.rs` を決める。守る規則は
[verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md) が持つ。
どの item を候補と対象にし、どの順に並べるかは [verify の対話は、根と枝を確認の対象が残る item から選ばせ、対象を最も長い経路の層の順に並べる](verify-walk-selects-root-and-branch-and-orders-targets.md) が、
`verified` の書き方、確認の問いの取り出し、git の呼び方は
[verify に item を渡した実行は、拒む条件を確かめてから 1 本を記録し、git のモジュールを通してコミットする](verify-records-one-item-and-commits-through-git.md) が持つ。

### 処理の順

`verify::interact` が次の順に進める。1 は [verify に item を渡した実行は、拒む条件を確かめてから 1 本を記録し、git のモジュールを通してコミットする](verify-records-one-item-and-commits-through-git.md) の「処理の順」の 2〜5 と 8 を同じ順で行い、
対話を始める前に止まるものはそこで終える。

1. 端末からの実行、設定、人の識別子、読み込み、有効な item の時刻を確かめる
2. 設定に無いキーの警告を標準エラーに出す
3. SIGINT を受け始める。それまでの SIGINT は既定の動作のままで、`mitodoke` はその場で終わる。続けて、起点の型、根か一覧、枝の順に選ばせて、確認の対象を決める。対象が無ければ `nothing to verify` を出して終える
4. 対象のすべての `verified` に書けることを確かめ、続けて、対象のすべてのファイルに未コミットの変更が無いことを 1 回の git で確かめる。
   どちらかで当たるものがあれば、当たるものをすべて並べて、item を 1 つも表示せずに終える
5. 対象を順に表示し、記録するかを選ばせる
6. 記録した item を、記録の順にコミットする

5 では、item 1 つを次の順に扱う。

1. `[<何本目>/<対象の数>] <ID> <name>` の行と、設定ファイルのあるディレクトリからの相対パスの行を出す
2. `viewer_command` があれば起動し、無ければファイルの中身をそのまま標準出力に出す。中身が改行で終わらなければ、改行を 1 つ足す
3. `solution` と `use_case` なら、確認の問いを標準出力に出す
4. `1) record`・`2) next`・`3) stop` から選ばせる。`next` は記録せずに次へ進み、`stop` は対話を中断する
5. `record` なら、現在時刻を取り、`editor_command` があればエディタを開いてコメントを受けてから、ファイルに記録を書く。
   コメントの取り出し方は `verify <item> -e` と同じにする。書く直前に読み直し、`verified` に書けることを確かめたときの中身と違えば、書かずに `VerifyError::Changed` にする

### 画面の文

対話の表示はすべて標準出力に出す。候補は 1 から番号を付けて 1 行に 1 つ並べ、`> ` で入力を促す。

| 画面 | 見出し | 候補 |
|---|---|---|
| 起点の型 | `Start from:` | `solution`・`adr`・`ubiquitous_term` |
| 根の `solution`（2 本以上のとき） | `Choose a solution:` | 根の候補 |
| `adr` か `ubiquitous_term` の一覧 | `Items to verify:` | `all` のあとに、一覧の item |
| 枝の 1 段 | `Current item: <ID> <name>` | `this item`（いまの item で決める）のあとに、子の候補 |
| item ごとの選択 | なし | `record`・`next`・`stop` |
| 入力の終わりか SIGINT で終わった入力待ち | なし | なし。`> ` の行のあとに改行を 1 つだけ出す |

- item の候補は `<番号>) <ID> <name> (<相対パス>)` の形にし、確認済みの item には後ろに ` [verified]` を付ける

```text
Current item: SOL-… <name>
  1) this item
  2) UC-… <name> (docs/use-cases/a.md)
  3) UC-… <name> (docs/use-cases/b.md) [verified]
> 
```

- 入力は、改行で終わる行だけを読み取る。前後の空白を除いて 10 進の数字だけからなる候補の番号なら受け付ける。ほかの行（空の行、候補に無い番号、UTF-8 でない行を含む）には
  `enter a number from 1 to <候補の数>` を出し、入力を促す行から訊き直す
- Enter を押す前に入力が終わったときは、候補の番号が打ってあっても選んだことにせず、ほかの文字が打ってあっても訊き直さずに、入力の終わり（`Answer::End`）とする
- コミットできたファイルごとに、`committed <相対パス>` の行を出す。この行も対話の画面の表示で、実行の結果の出力（エンベロープと汎用の text 出力）は作らない

### 入力と SIGINT

標準入力と SIGINT は、別のスレッドで受けて 1 つの受け口（`mpsc` のチャンネル）に送る。入力を待つ側は、先に届いたほうで動く。

- 入力のスレッドは、頼まれたときに 1 行だけ標準入力から読む。頼まれていない間は読まないので、ビューアとエディタの入力を横取りしない
- SIGINT のスレッドは、signal-hook の `Signals` で SIGINT を受ける。登録すると SIGINT の既定の動作（プロセスの終了）は無くなり、登録を
  やめても戻らない。登録するのは `Dialogue::start` だけにする
- 子の実行中の SIGINT は、子の終わり方だけで扱い、子の終わりを待ち終えたら捨てる。スレッドがまだ受け口に送っていないものも捨てるために、
  signal-hook の `flag` でシグナルを受けた時点に立つ旗も登録する。旗を子の起動の前に下ろし、待ち終えたときに立っていれば、受け口から SIGINT を
  1 つ受け取るまで待ってから、残りを捨てる。旗は `Signals` より先に登録する。子が終わる間際に続けて届いた 2 つめの SIGINT は、
  捨て切れずに次の入力待ちの中断になることがある
- 入力を頼むときには、届いている SIGINT を捨てない。画面を書いている間に届いた SIGINT は、続く入力待ちで受けたものとして扱う
- 入力待ちを SIGINT で中断しても、入力のスレッドの読み取りは止められず、次の 1 行までは残る。そのあとのコミットで hook か署名が端末から
  入力を読むと、最初の 1 行をこのスレッドが取ることがある
- コミットの間に SIGINT を受けても、`mitodoke` は終わらない。git が 130 か SIGINT で終わったとき（`GitError::Interrupted`）は、
  `git::uncommitted` でそのファイルをもう一度調べ、未コミットの変更が無ければコミットできたものとし、あればコミットの失敗にする。
  調べる git が失敗したときもコミットの失敗にし、診断にはその失敗を出す
- signal-hook の型は `src/dialogue.rs` の外へ出さない

### ビューアとエディタの起動

`viewer_command` と `editor_command` は、シェルを介さずに `std::process::Command` で起動する。`args` のあとにファイルの絶対パスを
足し、作業ディレクトリは `mitodoke` を実行したディレクトリにする。標準入力・標準出力・標準エラーは端末のまま渡す。段の実行の
`command::run` は標準出力を受け取るので使わず、誤りの型 `CommandError` だけを使う。

| 子の終わり方 | 扱い |
|---|---|
| exit code 0 | 続ける |
| exit code 130、SIGINT | 割り込みの中断 |
| ほかの exit code、ほかのシグナル | `CommandError::Failed` |
| 起動できない | `CommandError::Run` |

設定に無いキーの警告は、次の文にする。`verify <item>` では出さない。

| 無いキー | 警告 |
|---|---|
| `viewer_command` | `warning: the config file does not set viewer_command; items are printed to stdout` |
| `editor_command` | `warning: the config file does not set editor_command; comments are left empty` |

### エディタの文面

コメントは、crate `tempfile` で作る一時ファイル（名前は `mitodoke-` で始まり `.txt` で終わる）に書かせる。ファイルは、読み終えたら消す。
エディタが別のファイルに置き換えて保存しても読めるように、中身は終わったあとにパスから読む。

初期の文面は、空の行、`# <item の相対パス>` の行、確認の問いがあれば `#` の行と、問いの各行の前に `# ` を付けた行（空の行は `#` だけ）とする。
対話と `verify <item> -e` は、同じ関数で文面を作る。

### 終わり方

| 終わり方 | exit code |
|---|---|
| 最後まで終えた、`stop` を選んだ、入力の終わり（Ctrl-D。番号を打って Enter を押す前に終わったときを含む）、対象が無い | 0 |
| 入力待ちの SIGINT、ビューアかエディタの割り込み | 130 |
| ビューア、エディタ、端末の読み書き、item のファイルの読み書きの失敗、書く直前に item のファイルが変わっていた | 2 |
| 最初の item を表示する前に拒んだ | 2 |
| コミットの失敗（ほかの終わり方と重なったときも） | 2 |

- どの終わり方でも、そこまでに記録した item をコミットする。エディタが失敗したか割り込みで終わった item と、書き込みに失敗した item は、
  記録に数えない
- 1 本のコミットが失敗しても、残りのコミットを試みる。失敗したファイルの記録は書き戻さずに作業ツリーに残す
- exit code 2 では、対話を止めた誤りと、コミットの失敗のすべてを、1 つずつ `error: <文>` の行で標準エラーに出す。130 では診断を出さない

`src/cli.rs` は、`interact` の結果から exit code と標準エラーの文だけを `Output` に入れ、標準出力は空にする。

### 公開の関数と型

| ファイル | 項目 | 引数 | 戻り値・中身 |
|---|---|---|---|
| `src/dialogue.rs` | `Dialogue` | なし | 端末とのやりとり。中身は非公開 |
| `src/dialogue.rs` | `Dialogue::start` | なし | `Result<Self, DialogueError>`（SIGINT を登録し、2 つのスレッドを始める） |
| `src/dialogue.rs` | `Dialogue::show` | `&self`、`text: &[u8]` | `Result<(), DialogueError>`（標準出力に書いて流し切る） |
| `src/dialogue.rs` | `Dialogue::choose` | `&self`、`heading: Option<&str>`、`choices: &[String]` | `Result<Answer, DialogueError>` |
| `src/dialogue.rs` | `Answer` | なし | `Chosen(usize)`（0 から数える候補の位置）・`End`（入力の終わり）・`Interrupted` |
| `src/dialogue.rs` | `Dialogue::view` | `&self`、`command: &CommandStage`、`file: &Path`、`working_dir: &Path` | `Result<Viewed, DialogueError>` |
| `src/dialogue.rs` | `Viewed` | なし | `Closed`・`Interrupted` |
| `src/dialogue.rs` | `Dialogue::edit` | `&self`、`command: &CommandStage`、`initial: &str`、`working_dir: &Path` | `Result<Edited, DialogueError>` |
| `src/dialogue.rs` | `Edited` | なし | `Text(String)`（保存された文面の全体）・`Interrupted` |
| `src/dialogue.rs` | `DialogueError` | なし | 下の表の variant |

`interact`・`Ending`・`InteractError` は [verify に item を渡した実行は、拒む条件を確かめてから 1 本を記録し、git のモジュールを通してコミットする](verify-records-one-item-and-commits-through-git.md) が持つ。

| 誤り | 文 | 共通コード |
|---|---|---|
| `DialogueError::Signal { source }`（SIGINT を登録できない） | `cannot handle SIGINT: <io の文>` | `E_IO` |
| `DialogueError::Read { source }` | `cannot read from the terminal: <io の文>` | `E_IO` |
| `DialogueError::Write { source }` | `cannot write to the terminal: <io の文>` | `E_IO` |
| `DialogueError::Comment { source }`（一時ファイルを作れない、書けない、読めない。UTF-8 でない文面を含む） | `cannot use the temporary file of the comment: <io の文>` | `E_IO` |
| `DialogueError::Command(CommandError)` | `CommandError` の文 | `E_IO` |

番号の読み取りと、子の終わり方の判定は `src/dialogue.rs` の単体のテストで、入力の読み取りの失敗は、読み手を差し替えられる非公開の
関数で確かめる。ほかは、疑似端末へ途中で入力とシグナルを送る受け入れテストで確かめる。補助は [受け入れテストは、ビルドしたバイナリを fixture のリポジトリに対して実行する](acceptance-test-execution.md) が持つ。

## 出典

根拠の決定は次の ADR が持つ。

- [verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](../adr/verify-dialogue-started-only-by-interactive-option.md)
- [verify の対話は stdout に表示し、候補は番号の入力で選ばせる](../adr/verify-dialogue-shown-on-stdout-with-choices-entered-as-numbers.md)
- [verify の割り込みは、crate の signal-hook で受ける](../adr/interrupt-signal-received-through-signal-hook.md)
- [verify は、入力待ちの割り込みと、ビューアかエディタが割り込みで終わったことと、item を渡した実行のコミットが割り込みで済まなかったことを中断とし、割り込みを表す exit code で終える](../adr/interrupt-at-prompt-or-in-viewer-or-editor-exits-as-interrupted.md)
- [verify のビューアとエディタは、設定のキー viewer_command と editor_command にコマンド 1 つずつで書く](../adr/viewer-and-editor-commands-as-single-mapping-keys.md)
- [verify の対話は、ビューアの設定が無ければ item の中身を stdout に出し、エディタの設定が無ければ空のコメントで記録する](../adr/missing-viewer-prints-item-and-missing-editor-records-empty-comment.md)
- [verify の対話は、item ごとに記録する・次へ進む・中断するを選ばせ、記録するときに設定のエディタを開く](../adr/verify-offers-record-skip-or-abort-and-opens-configured-editor-on-record.md)
- [コメントのエディタの初期の文面に、確認の問いをコメントの行として載せる](../adr/review-questions-placed-in-comment-editor.md)
- [verified の at には、人が記録すると決めた時点の時刻を書く](../adr/verified-at-written-with-time-of-recording.md)
- [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](../adr/verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
- [verify の対話を始めたあとの失敗と、model・index・new の書き込みの途中の失敗では、それまでに書いたものを残して入力や環境の誤りで終える](../adr/written-files-kept-when-verify-fails-after-start-or-model-index-new-write-fails.md)
- [verify は同じ人の最後の verified の要素の at だけを書き換え、無ければ末尾に要素を足す](../adr/verify-updates-own-latest-verified-element-or-appends-in-block-style.md)
- [verify は git を直接起動せず、git のモジュールの関数だけを通して呼ぶ](../adr/verify-calls-git-only-through-git-module.md)
- [text 出力の見出しと診断の文を英語に固定する](../adr/text-output-and-diagnostics-in-english.md)
