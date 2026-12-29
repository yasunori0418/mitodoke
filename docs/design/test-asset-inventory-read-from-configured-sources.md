---
id: "DSG-9b364233-91e6-4230-a7a4-f67ea532dfb5"
type: design
name: "テスト資産の一覧を設定の出どころから読み、行と種別を確かめて 1 つにまとめ、誤りをすべて返す"
description: "列挙のコマンドと一覧のファイルを設定の順に 1 回ずつ読み、行の形と種別を確かめて資産ごとにまとめる手順、見つけた誤りの並びと文と共通コード、一覧のモジュールが外へ公開する関数と型を決める"
section: product-scope
status: stable
satisfies:
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
depends_on:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
  - "DSG-efb1072b-3421-4784-b4b5-8fd77bfd606b"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T20:39:30+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:47+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-30T00:37:02+09:00"
---
# テスト資産の一覧を設定の出どころから読み、行と種別を確かめて 1 つにまとめ、誤りをすべて返す

## 設計

テスト資産の一覧のモジュール `src/inventory.rs` が、設定に書いた出どころ（列挙のコマンドと一覧のファイル）を読んで、除外を当てる
前の 1 つの一覧を作る。一覧の規則は [テスト資産の一覧は設定のコマンドとファイルから読み、併用した一覧の重複は失敗とする](../requirements/test-asset-inventory-sources.md) が、
設定のキーの形と検証は [設定ファイルのキーと読み込みの検証](config-file-keys-and-validation.md) が、段の起動とつなぎ方は
[人の識別子を取るコマンドを段の列として設定から読み、シェルを通さずに実行して出力を検査する](human-id-command-run-as-stages-without-shell.md) が持つ。除外と test_case を一覧と突き合わせる
契約は [構造の契約を契約のモジュールに置き、item 1 つで判定できる契約と、ほかの item かファイルが要る契約に分ける](structural-contracts-judged-per-item-or-on-whole-graph.md) が持つ。
この設計の表に無い関数と型は、モジュールの外へ公開しない。

### 読む手順

`read` は次の順に進める。途中で誤りを見つけても、残りの出どころと行を読み終えてから返す。

1. `test_asset_commands` のコマンドを、設定の順に 1 回ずつ `command::run` で実行し、最後の段の標準出力を読む。作業ディレクトリは、
   設定ファイルのあるディレクトリ（`ConfigFile` の `dir`）にする
2. `test_asset_files` のファイルを、設定の順に読む。パスは `dir` につなぐ。UTF-8 でない中身を入出力の失敗と区別するために、
   `fs::read` でバイト列として読んでから UTF-8 かを確かめる
3. 出どころごとに、中身を行に分けて確かめる
4. 正しい行を、読んだ順に、資産識別子をキーにした map にまとめる
5. 誤りが 1 つでもあれば `InventoryError` を、無ければ資産を資産識別子の順に並べた一覧を返す

出どころを 1 つも書いていない設定では、空の一覧を返す。同じコマンドか同じファイルを 2 回書いた設定では、設定の位置が違うので、
別の出どころとして 2 回読む。

### 行の読み方

- 行は LF だけで分ける。CR は行の中の文字として残す
- 長さ 0 の行を読み飛ばす。行番号は 1 から数え、読み飛ばす行も数える
- 残りの行をタブで分け、列の数が 3 か、資産識別子が空でないか、種別が空でないかの順に確かめる。最初に当たった誤り 1 つだけを
  その行の誤りにする
- 誤りのある行は、一覧にも種別の比較にも使わない
- 種別とテスト名は、書かれたままの文字列で持つ。空のテスト名も空の文字列として残す

### 種別の食い違いと重複

- 同じ資産識別子の行の種別は、読んだ順で最初の行の種別と比べる。違う行ごとに、食い違いの誤りを 1 つ作る
- 資産が出た出どころを、読んだ順に、重なりなく持つ。1 つの出どころの中で同じ資産識別子が複数の行に出ても、出どころは 1 つになる
- 出どころが 2 つ以上の資産が、重複した資産である。`read` は重複を誤りにせず、扱いは呼ぶ側が決める

### 誤りの並びと文

`InventoryError` は、見つけた誤り 1 つを `InventoryProblem` 1 つにして持つ。並びは、コマンドを設定の順、続けてファイルを設定の順に
し、1 つの出どころの中は行の順にする。種別の食い違いは、読んだ順のまま最後に置く。

| `InventoryProblem` の variant | 文 | 共通コード |
|---|---|---|
| `Command { source_at, error }` | `<出どころ>: <CommandError の文>` | `E_IO` |
| `Read { source_at, error }` | `<出どころ>: cannot be read: <io の文>` | `io::ErrorKind` から選ぶ |
| `NotUtf8 { source_at }` | `<出どころ>: is not UTF-8` | `E_INPUT` |
| `Columns { source_at, line, count }` | `<出どころ> line 3: has 2 columns, not 3` | `E_INPUT` |
| `EmptyResource { source_at, line }` | `<出どころ> line 3: has an empty asset identifier` | `E_INPUT` |
| `EmptyKind { source_at, line }` | `<出どころ> line 3: has an empty kind` | `E_INPUT` |
| `KindMismatch { source_at, line, resource, kind, first_kind, first_at, first_line }` | `` <出どころ> line 5: gives `src/x.rs` the kind `b`, but <出どころ> line 2 gives `a` `` | `E_INPUT` |

- `<出どころ>` は `Source` の文で、コマンドは `` test_asset_commands[0] (`sh`) ``、ファイルは `test_asset_files[0] (/abs/list.tsv)` の形に
  する。番号は 0 から数える設定の位置、コマンドの名前は先頭の段の `command`、ファイルのパスは絶対パスである
- コマンドの失敗は、コマンドが無くて起動できないときも `E_IO` にする
- `Command` の文は、どのコマンドかを名指すために、入れ子の誤りの文の前に出どころを置く
- 中身が UTF-8 でない出どころの誤りは `NotUtf8` の 1 つだけで、行を確かめない

`RunError` への写しは [誤りの型の書き方と、入力や環境の誤りへの写し](error-types-and-run-error-mapping.md) が持つ。

### 公開の関数と型

| 項目 | 引数 | 戻り値・中身 |
|---|---|---|
| `read` | `file: &ConfigFile`、`config: &Config` | `Result<Vec<TestAsset>, InventoryError>`（除外を当てる前の一覧。資産識別子の順） |
| `TestAsset` | なし | `resource: String`（資産識別子）、`kind: String`、`tests: Vec<String>`（テスト名。出た順）、`sources: Vec<Source>`（重なりなし。読んだ順） |
| `Source` | なし | `Command { index: usize, command: String }`、`File { index: usize, path: PathBuf }`。`Display` が上の出どころの文になる |
| `InventoryError` | なし | `problems: Vec<InventoryProblem>`。文は `cannot build the test asset inventory: <n> problems` |
| `InventoryProblem` | なし | 上の表の 7 つの variant |

`InventoryError` の文は結果に出さず、写しは `problems` を使う。`InventoryProblem` は `InventoryError` の中身で、関数の戻り値の誤りには
しない。

### 単体のテスト

単体のテストは `src/inventory.rs` に置き、一時ディレクトリの設定ファイル・一覧のファイルと、`sh` や `printf` の列挙のコマンドを
使って `read` の結果を確かめる。コマンドを起動できないとき、0 でない exit code で終わったとき、シグナルで終わったときの
`CommandError` の文も、`InventoryProblem::Command` の文を通してここで確かめる。段のつなぎ方と失敗の数え方は、`src/human_id.rs` の
単体のテストが確かめる。

## 出典

根拠の決定は次の ADR が持つ。

- [テスト資産の列挙は内蔵せず、設定のコマンドかコミットしたファイルから読む](../adr/test-assets-listed-by-configured-sources.md)
- [列挙のコマンドは段の列の列で書き、人の識別子のコマンドと同じ規則で実行する](../adr/test-asset-commands-as-lists-of-stages-without-shell.md)
- [列挙のコマンドの作業ディレクトリと一覧のファイルのパスの基点を、設定ファイルのあるディレクトリにする](../adr/test-asset-sources-based-on-config-directory.md)
- [テスト資産の出どころの設定が無いときは、0 件の一覧として 2 つの契約を働かせる](../adr/unconfigured-test-asset-sources-read-as-empty-inventory.md)
- [テスト資産の重複は資産識別子を鍵に出どころの間だけで判定し、1 つの出どころの中の同じ資産識別子は受け付ける](../adr/inventory-duplicates-judged-across-sources-by-asset-id.md)
- [テスト資産の重複の判定は、設定で外す前の一覧に当てる](../adr/inventory-duplicates-judged-before-exclusion.md)
- [テスト資産の一覧を読む実行で一覧を作れないときは、check と matrix が exit 2 で終える](../adr/unbuildable-test-asset-inventory-exits-as-input-error-when-read.md)
- [テスト資産の一覧の誤りは、すべての出どころを読んで出どころと行番号を名指し、すべて報告する](../adr/all-test-asset-inventory-errors-reported-with-source-and-line.md)
- [入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする](../adr/common-codes-per-cause-with-own-rule-rejections-as-precondition.md)
