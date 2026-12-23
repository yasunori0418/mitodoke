---
id: "DSG-efb1072b-3421-4784-b4b5-8fd77bfd606b"
type: design
name: "人の識別子を取るコマンドを段の列として設定から読み、シェルを通さずに実行して出力を検査する"
description: "設定の human_id_command の段を前から順に直接起動して前の段の標準出力を次の段の標準入力につなぎ、最後の段の出力から人の識別子を作る共通のモジュールの関数・型・誤りを決める"
section: product-scope
status: stable
satisfies:
  - "REQ-fa6eaf70-fdfb-4a93-9922-37ec17a625e6"
  - "REQ-6ae12339-4f49-45f9-8b8a-b39d2da58a85"
depends_on:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:22:21+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:47+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:45:48+09:00"
---
# 人の識別子を取るコマンドを段の列として設定から読み、シェルを通さずに実行して出力を検査する

## 設計

`human:<id>` の `<id>` を取るコマンド（識別子のコマンド）を、設定から読んで実行し、出力から人の識別子を作る手順を決める。
実行と出力の検査は共通のモジュール `src/human_id.rs` の 1 か所に置き、`new` と `verify` は同じ関数を呼ぶ。どちらの
サブコマンドも、識別子のコマンドを自分で起動しない。モジュールの役割と依存の向きは
[CLI のモジュールを役割で分け、依存の向きを決める](module-roles-and-dependency-direction.md) が持つ。この設計の表に無い関数と
型は、モジュールの外へ公開しない。

### 設定の形

識別子のコマンドは、設定ファイルのトップレベルのキー `human_id_command` に段の列で書く。キーは省ける。

| 段のキー | 必須 | 値の形 |
|---|---|---|
| `command` | 必須 | 起動するコマンドの名前かパス。空でない文字列 |
| `args` | 省ける | 文字列の列。省くか null にした段は引数なしで起動する |

```yaml
human_id_command:
  - command: gh
    args: [api, user, --jq, .login]
```

- 段を 2 つ以上並べると、前の段の標準出力を次の段の標準入力につなぐパイプになる
- キーを省いた設定、空の列、null は、どれも識別子のコマンドが無い設定として同じに扱う
- 段は `command` と `args` だけを持つ。ほかのキー（`type` を含む）は定めていないキーとして拒む。識別子そのものを設定に書く形は持たない
- 段の列でない値、列でない `args`、引用符の無い数値・真偽値・null の `command` と `args` の要素は、不正な設定として拒む
- 空の文字列の `command` は、設定を読む段で `human_id_command[<i>].command is empty` の不正な設定として拒む。空白だけの値は
  調べず、起動できなければ実行の誤りにする

キーごとの検証の手順は [設定ファイルのキーと読み込みの検証](config-file-keys-and-validation.md) が持つ。

### 実行

- 段を前から順に、シェルを通さず `std::process::Command` で直接起動する。コマンドは `PATH` から探し、作業ディレクトリは
  `mitodoke` を実行したディレクトリにする
- 最初の段の標準入力は閉じる。前の段の標準出力を次の段の標準入力につなぎ、最後の段の標準出力を識別子の出力として読む
- どの段の標準エラーも、端末にそのまま流す
- 最後の段の出力を読み終えてから、すべての段を起動した順に待つ
- 段のどれかを起動できないとき、どれかが 0 でない exit code で終わったとき、どれかが SIGPIPE のほかのシグナルで終わったときは、
  コマンドの失敗にする。最後でない段が SIGPIPE で終わったとき（あとの段が出力を読み終えずに終わった場合）は失敗に数えない。
  最後の段は SIGPIPE で終わっても失敗にする
- 失敗した段が複数あるときは、段の並びで最初のものを報告する。後ろの段を起動できないときは、起動済みの段の終わりを待ってから
  報告する。最後の段の出力を読めないときも、起動できないときと同じ誤りにする

いつ呼ぶかは、呼ぶサブコマンドの設計が決める。

### 出力の検査

出力に次の順で規則を当て、最初に当たったもので拒む。

1. UTF-8 として読めない出力は拒む
2. 末尾の LF か CRLF を 1 つだけ取り除く
3. 取り除いたあとの出力が空なら拒む
4. LF か CR が残れば、複数行の出力として拒む
5. `"` か `\` を含めば拒む

ほかの制御文字は拒まない。通った出力の前に `human:` を付けたものを人の識別子にする。

### `src/human_id.rs` の関数と型

| 項目 | 引数 | 戻り値・中身 |
|---|---|---|
| 定数 `PREFIX` | なし | `human:` |
| `human_id` | `stages: &[CommandStage]`、`working_dir: &Path` | `Result<String, HumanIdError>`（`human:<id>`）。段の列が空なら `NotConfigured` |
| `run` | `stages: &[CommandStage]`、`working_dir: &Path` | `Result<Vec<u8>, HumanIdError>`（最後の段の標準出力） |
| `id_of` | `output: &[u8]` | `Result<String, OutputError>`（検査を通った識別子。`human:` は付けない） |
| `Ended` | なし | 失敗した段の終わり方。`Code(i32)` と `Signal(i32)` |
| `OutputError` | なし | 出力の誤り。`NotUtf8`・`Empty`・`MultipleLines`・`QuoteOrBackslash` |
| `HumanIdError` | なし | 下の表の 4 つの variant |

段の型 `CommandStage`（`command: String`、`args: Vec<String>`）は設定の値なので `src/config.rs` に置き、`src/human_id.rs` が
設定のモジュールを使う。

### 誤りの型と文と共通コード

| variant | 文 | 共通コード |
|---|---|---|
| `HumanIdError::NotConfigured` | `the config file does not set human_id_command` | `E_PRECONDITION` |
| `HumanIdError::Run { command, source }` | `` cannot run the human ID command `<command>`: <io の文> `` | `E_IO` |
| `HumanIdError::Failed { command, ended }` | `` the human ID command `<command>` exited with status <n> ``、`` … was terminated by signal <n> `` | `E_IO` |
| `HumanIdError::Output(OutputError)` | `the human ID command printed <理由>`。理由は `output that is not UTF-8`・`an empty ID`・`more than one line`・`an ID with a double quote or a backslash` | `E_PRECONDITION` |

文が名指すコマンドは、失敗した段の `command` の値だけにし、引数は出さない。`RunError` への写しは `src/cli.rs` の
`From<HumanIdError> for RunError` に書き、`message` に誤りの文を置いて `detail` を置かない。

## 出典

根拠の決定は次の ADR が持つ。

- [人の識別子を取るコマンドは設定のキー human_id_command に段の列で書き、シェルを通さずに段をつないで実行する](../adr/human-id-command-key-holds-stages-run-without-shell.md)
- [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて英語のスネークケースで名付け、キーの一覧は設計が持つ](../adr/config-top-level-key-list-held-by-design.md)
- [人の識別子は設定のコマンドの出力から末尾の改行を 1 つ除いて取り、残る改行や不正な出力では何も書かない](../adr/human-id-from-command-output-after-one-trailing-newline.md)
- [new が識別子のコマンドの出力から人の識別子を作るときも、verify と同じ規則で出力を拒む](../adr/id-command-output-rules-applied-to-new.md)
- [実行中に呼ぶ外部のプロセスは、git と設定のコマンドだけにする](../adr/external-processes-limited-to-git-and-configured-commands.md)
