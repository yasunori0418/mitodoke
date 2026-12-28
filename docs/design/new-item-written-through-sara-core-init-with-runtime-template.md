---
id: "DSG-b857397d-045c-427e-8746-bdbf3a651151"
type: design
name: "new は検査を通した起票を、実行時に差し替えた雛形と sara-core の起票で書く"
description: "new の引数と区切りの後のオプションの読み方、検査の順と拒む規則、置き場所の照合、generated.by の出どころ、書く内容と差し替える雛形、sara-core の起票による書き込み、誤りの型と文と共通コードを決める"
section: product-scope
status: stable
satisfies:
  - "REQ-9e6d6c12-4c70-42fe-a843-98f47bdb2b61"
  - "REQ-a69171a6-7587-4d92-8fce-1cf84d62b36f"
  - "REQ-dde5eee8-1d60-4c78-a6de-e7aaf000e6c6"
  - "REQ-69e3ce56-c0ac-4f84-8c08-072bbaf494e8"
  - "REQ-61d75487-4b5d-4b45-aadc-05c9a0ee6390"
  - "REQ-6ae12339-4f49-45f9-8b8a-b39d2da58a85"
  - "REQ-a69187a5-ad91-4cee-bf29-efa34e79f812"
depends_on:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
  - "DSG-e5c2e54c-e8e3-429b-b640-9f30f74c223f"
  - "DSG-492d1939-13ab-48b3-bfa1-cf3aded23b97"
  - "DSG-4e5433cd-56bb-4008-a16b-f42f236f19c4"
  - "DSG-efb1072b-3421-4784-b4b5-8fd77bfd606b"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T22:27:43+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:22:08+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:42+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:45:37+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:47+09:00"
---
# new は検査を通した起票を、実行時に差し替えた雛形と sara-core の起票で書く

## 設計

サブコマンド `new` のモジュール `src/new.rs` が、引数を受けて起票を検査し、実行時に差し替えた雛形と sara-core の起票で
item のファイルを書く手順を決める。
モジュールの役割と依存の向きは [CLI のモジュールを役割で分け、依存の向きを決める](module-roles-and-dependency-direction.md) が、
設定とモデルを用意してグラフを読む手順は [ドキュメントグラフの読み込みを 1 つの結果にまとめる](unified-graph-loading.md) が、
識別子のコマンドの実行は [人の識別子を取るコマンドを段の列として設定から読み、シェルを通さずに実行して出力を検査する](human-id-command-run-as-stages-without-shell.md) が持つ。
この設計の表に無い関数と型は、モジュールの外へ公開しない。

### 引数

形は `mitodoke new <type> <slug> <location> [--by <by>] -- [options]…` とする。

- 位置の引数は型の名前、slug、置き場所の 3 つである。型の名前は、モデルの型の名前（`test_case`）、その `_` を `-` にした綴り
  （`test-case`）、接頭辞の小文字（`case`・`tc`・`req`）を受け付ける。まず型の名前とハイフンの綴りで探し、無ければ接頭辞で探す。
  大文字の接頭辞（`REQ`）、`_` を除いた綴り（`testcase`）、大文字で始まる綴りは、モデルに無い型として拒む。結果・`file:`・
  誤りの文にはモデルの型の名前を使い、型が見つからないときの文だけは書いた綴りを出す
- `--by`・`--json`・`--config`・`--help` は `--` の前に置く。`--` の前の `--by` を 2 回書いた実行は、引数の誤り
  （`E_INPUT`、文 `--by is given more than once`、`detail.argument` は `--by`）にし、設定ファイルを探す前に止める
- 引数の誤りを JSON で出すかは、最初の `--` より前に `--json` があるかで決める。`--` の後の `--json` は数えない
- `-` で始まる位置の引数は、引数を読む段で引数の誤り（`E_INPUT`）になる。ハイフンで始まる slug は、この経路か slug の
  規則のどちらかで拒まれる
- `--` の後は frontmatter の値だけを受け付ける。読み方は下の「区切りの後のオプション」が持つ

使い方の文は、サブコマンドを `Create an item file with the frontmatter of its type`、`--by <by>` を
`The value of generated.by, instead of MITODOKE_GENERATED_BY`、`<type>` を
`The type of the item: its id, the id with hyphens, or its lowercase prefix`、`[-- options]…` を
`Frontmatter values: --id, --name, --description (-d) and a --<field> or --<relation> option per field and relation of the type, which takes one or more values for a list field or a relation`
にする。

### 処理の順

`run` は次の順に確かめ、最初に見つけた 1 つで拒む。識別子のコマンドは、10 番目までの検査を通した起票でだけ実行する。
ID の形と重複は 14 番目の sara-core の起票が確かめるので、`--id` の誤りと重なる ID の起票では、識別子のコマンドが先に実行される。

| 順 | 処理 | 拒むとき |
|---|---|---|
| 1 | 設定を読み、モデルを組み立てて install し、item を読む。走査の根がまだ無ければ item の無い読み込みにする。読み飛ばしがあれば止める | 設定・モデル・読み込みの誤り、読み飛ばし |
| 2 | 型の名前をモデルの型に解き、型の定義をモデルから取る（読み込みの後にだけ呼ぶ） | 型がモデルに無い |
| 3 | 型の置き場所を取る。test_condition と test_case は区分、設定に置き場所を持つ型はその置き場所、持たない独自の型は走査の範囲 | なし |
| 4 | slug を確かめる | 使えない slug、`index` |
| 5 | 置き場所の引数を畳んで型の置き場所と比べる | 相対パスでない置き場所、合わない置き場所 |
| 6 | `--` の後のオプションを読む | 下の「区切りの後のオプション」の拒否 |
| 7 | 型のフィールドと relation の値を決める | 必須で仮の値の無いフィールドの欠け |
| 8 | `description` を確かめる | `description` の欠け |
| 9 | `--by` か環境変数の値を確かめる | 空の値、拒む値、UTF-8 でない環境変数 |
| 10 | 出力先に何も無いことを確かめる | 既にある出力先 |
| 11 | 出どころが無ければ、端末からの実行を確かめて識別子のコマンドを実行する | 端末からの実行でない、識別子のコマンドの誤り |
| 12 | 読み込んだ item から、検証しないグラフを作る | グラフを作れない |
| 13 | 型の雛形を、値を埋めた雛形に差し替える | なし |
| 14 | 無い親のディレクトリを作り、sara-core の起票を呼ぶ。起票は ID を決め、ID の形と重複を確かめ、雛形で描いた内容を読めることを確かめてから、ファイルを新しく作って書く | ID の形の誤り、ほかのファイルが持つ ID、既にある出力先、読めない内容、書き込みの失敗 |

拒んだ起票は、ファイルもディレクトリも残さない。読み込みの重複した ID と sara の検証の指摘では止めない。12 番目のグラフは
検証の前段で止まる読み込みでも作り、作れなければ内部の誤りとして止める。

### 置き場所の照合

- 置き場所の引数は、設定ファイルのあるディレクトリからの相対パスとして読む
- 引数は `.` の要素と重なった `/` と末尾の `/` を除いた形に畳み、型の置き場所と要素ごとに同じときだけ「合う」とする。
  畳むと空になる `.` は合わない
- 畳んだ形が型の置き場所に合うかの判定は、置き場所の判定のモジュールの `check_placement` で行い、`check` と同じ規則にする。`new` は
  `PlacementError` の variant を、同じ名前の `RejectionError` に写す
- 絶対パスと `..` を含むパスは、相対パスでない置き場所として拒む。型の置き場所の下のサブディレクトリも合わない
- シンボリックリンクは解決しない。大文字と小文字は区別する
- test_condition と test_case は、畳んだ形が `docs/test/<区分>` で、区分が設定の区分の一覧にあるときだけ合う
- 設定に置き場所を持たない独自の型は、畳んだ形を走査の範囲（設定ファイルのディレクトリからの相対パス）と要素ごとに比べ、
  次の順に確かめる。走査の範囲で始まらなければ範囲の外として、`docs/test` で始まれば `docs/test` の下として、設定のどれかの
  置き場所で始まれば（設定の順で最初の型）その型の置き場所の下として拒み、ほかは合うとする。走査の範囲そのものも合う
- 出力先は `<設定ファイルのディレクトリ>/<畳んだ置き場所>/<slug>.md` とし、`file:` と `--json` の item には
  `<畳んだ置き場所>/<slug>.md` を出す

### slug

slug は、英小文字・数字・ハイフンだけからなり、ハイフンで始まらない、空でない文字列とする。末尾のハイフンは受け付ける。
`index` は、生成する `index.md` と同じ名前になるので拒む。

### 区切りの後のオプション

- 綴りは `--<option> <値>`・`--<option>=<値>`（最初の `=` で分ける）・`-d <値>`・`-d=<値>` とする。`-` で始まる値は `=` で渡す
- 値が 1 つのオプションは、続く引数 1 つか `=` の後を値にする。続く引数が無いか `-` で始まるときは、値の無いオプションとして拒む
- リストを値に持つフィールドと relation のオプションは、続く `-` で始まらない引数をすべて値にする。`=` の形は値 1 つにし、
  続く引数を値にしない。値が 1 つも無ければ値の無いオプションとして拒む。同じオプションを繰り返すと、値を後ろに足す
- `-` で始まらない引数（`=` の形の後ろに続く引数を含む）は、オプションでないものとして拒む
- `--id` は `id`、`--name` は `name`、`--description` と `-d` は `description`、フィールドと relation の値は、名前の `_` を `-` に
  した綴りのオプションで受ける。`-d` と `--description` は同じオプションに数える。relation は、型が張れる relation のうち
  下流の向きでないものを受ける
- 次のどれも拒む
  - モデルがその型に持たないフィールドと relation のオプション。`--type`・`--generated`・`--verified`、`--` の後の
    `--json`・`--help`・`--by`・`--config`、下流の向きの relation、`-d` のほかの短い形、下線の綴り（`--stale_after`）を含む
  - 値が 1 つのフィールドと `--id`・`--name`・`--description` の 2 回の指定
  - 値の無いオプションと、長さ 0 の値（リストの要素を含む）。空白だけの値は受け付ける
  - 改行（LF と CR）かほかの制御文字（Unicode の Cc）、行と段落の区切り（U+2028・U+2029）、U+FEFF・U+FFFE・U+FFFF を含む値
  - 値を選択肢から選ぶフィールドで、選択肢に無い値（リストの要素は 1 つずつ確かめる）
  - 日時のフィールド（`stale_after` を含む）で、時刻として読めない値。期限までの間隔の長さは調べない
  - relation と item を指すフィールドで、sara-core が item の ID として受ける形（英数字・`-`・`_`）でない値。先の ID が
    あるかは確かめない
- `--id` の値の形と、ほかのファイルが既に持つかは確かめず、sara-core の起票に任せる。型の ID の書式に合うかは確かめない

### フィールドの値

フィールドは、モデルが型に宣言した順に次のとおりに決める。リストのフィールドも同じ規則に従う。

| フィールド | 渡す値 |
|---|---|
| オプションで値を渡したもの | 渡した値（リストは渡した順の列） |
| 渡さず、必須で、モデルが仮の値を持つもの | モデルの仮の値（リストは要素 1 つの列） |
| 渡さず、必須で、仮の値を持たないもの | 渡さずに起票を拒む（`` <type> needs `--<option>` ``） |
| 渡さず、必須でないもの | 渡さない |

relation は、型が張れる relation の順に、渡した値の列を渡す。仮の値も、sara-core に任せずに `new` が決めて渡す。
`description` の無い起票も同じ文で拒む。

### generated.by の出どころ

- `--by` があればその値を、無ければ環境変数 `MITODOKE_GENERATED_BY` があればその値を使う。出どころは指定があるかで
  選び、選んだ値が空なら次の出どころへ移らずに拒む
- 選んだ値が `"`・`\`・LF・CR のどれかを含めば拒む。ほかの制御文字は受け付け、書くときにエスケープする。
  空の値とこの値の判定は、frontmatter の層の `check_generated_by` で行い、`check` と同じ規則にする
- 環境変数の値が UTF-8 でなければ拒む。UTF-8 でない `--by` は、引数を読む段で引数の誤り（`E_INPUT`）になる
- どちらも無ければ、標準入力と標準出力の両方が端末のときだけ、設定の識別子のコマンドの出力から `human:<id>` を作る。
  端末でなければ拒む。端末で、設定に識別子のコマンドが無ければ拒む
- 環境変数の値・端末の判定・実行の開始の時刻は、`src/cli.rs` が読んで `Environment` で渡す。`run` は環境を読まない

### info への記録

- `generatedByEnv` は、出どころに環境変数を選び、その値が検査を通り、出力先が無いことを確かめたあとに記録する
- `humanId` は、識別子のコマンドの出力から人の識別子を作れたときに記録する
- どちらも、その後の起票で失敗しても残す
- `configFile` は、設定ファイルを開いて読めたときに記録する

### 書く内容

ID は sara-core の起票が決める。`--id` があればその値を、無ければ型の `id_format` に従って採番した値を使う。採番には、
12 番目の検証しないグラフを渡す。連番の書式の型では、その型の書式に合う既存の ID の最大の番号の次になる。連番を持たない
書式はグラフに依らず、組み込みの型は `<型の接頭辞>-<UUIDv4>` になる。決めた ID をグラフのほかのファイルが既に持てば、
ほかの型の item でも起票を拒む。

```text
---
id: "<ID>"
type: <型の名前>
name: "<--name の値か slug>"
description: "<description>"
<field>: "<値>"
<list field>:
  - "<値>"
<relation>:
  - "<ID>"
generated:
  by: "<generated.by>"
  at: "<実行の開始の時刻>"
---
# <--name の値か slug>
```

- `type` のほかの値は、すべて二重引用符で囲む。リストのフィールドと relation は、要素を二重引用符で囲んだブロックの列にする
- フィールドは、組み込みのフィールド、設定で加えたフィールド、`section`、`status`、`stale_after` の、モデルが宣言した順に並べ、
  relation はフィールドの後ろに型が張れる順に並べる
- 本文は `# <name>` の 1 行だけにし、閉じの `---` の直後に置く。ファイルの末尾は改行 1 つにする
- `generated.at` は、実行の開始の時刻（エンベロープの `startedAt` と同じ時刻とオフセット）を書く

### 雛形

`new` は、起票する型の文書の雛形を、上の形を出す雛形に差し替えてから sara-core の起票を呼ぶ。

- frontmatter の値（`id`・`name`・`description`・フィールド・リストの要素・relation）は、sara-core が雛形の変数に入れて描く。
  雛形は sara-core の frontmatter の雛形を写し、選択肢から選ぶ値と日時にも二重引用符を付け、この 2 つの値の `\` と `"` を
  雛形の filter でエスケープする。ほかの文字列の値は sara-core が `\`・`"`・LF をエスケープし、relation と item を指す値は
  ID の形に限ってあるのでエスケープが要らない
- 雛形の文字列に埋め込むのは、`generated` の 2 行と見出しの `name` だけにする。`generated` は frontmatter の層の
  `generated_entry` で作り、`generated.by` の制御文字はそこでエスケープする。埋め込む前に、どちらも `{` をすべて雛形の式
  `{{ "{" }}` に置き換え、雛形の構文として読まれる文字の列を残さない
- 雛形の差し替えは 1 つのプロセスで 1 度だけ行う。`new` は 1 回の実行で 1 度だけ差し替える

### 書き込み

- 出力先に何か（先の無いシンボリックリンクを含む）があれば拒む。上書きしない
- 無い祖先のディレクトリを上から 1 つずつ作り、作ったものを覚えてから sara-core の起票を呼ぶ。起票はファイルを新しいファイルの
  作成（排他）1 回で書き、作成の時点で既にあれば、既にある出力先として拒む。ただし、出力先に何も無いことを確かめてから起票が
  書くまでの間に frontmatter の無いファイルが現れると、起票はそのファイルに frontmatter を書き加える。この弱みは承知して残す
- 起票が失敗したら、作ったディレクトリを逆の順に消す。書きかけのファイルは消さない
- ファイルかディレクトリを書けなければ、`cannot write <パス>: <io の文>` で終える。共通コードは `io::ErrorKind` から選ぶ

### 出力

- 成功した起票は、書いたファイル 1 つを `kind` が `file` の item にし、`key` と `label` を設定ファイルのディレクトリからの
  相対パスにする。`changes[]` は `add` 1 つ、`dryRun` は偽にする。採番した ID は `result.info` のキー `id` に置く
- `--json` の無い成功は、標準出力に `id: <ID>` と `file: <パス>` の 2 行をこの順に出す。汎用の text 出力は使わない。
  2 行の text は outturn のモジュールの `created_report` が作る

### 関数と型

| モジュール | 項目 | 引数 | 戻り値・中身 |
|---|---|---|---|
| `src/new.rs` | 定数 `GENERATED_BY_ENV` | なし | `MITODOKE_GENERATED_BY` |
| `src/new.rs` | `Request` | なし | `type_id`（利用者が書いた型の名前）・`slug`・`location`・`by: Option<&str>`・`options: &[String]` |
| `src/new.rs` | `Environment` | なし | `generated_by: Option<OsString>`・`terminal: bool`・`working_dir: &Path`・`at: String` |
| `src/new.rs` | `Used` | なし | 記録する暗黙の入力。`generated_by_env: Option<String>`・`human_id: Option<String>` |
| `src/new.rs` | `Created` | なし | `id: String`・`file: PathBuf`（設定ファイルのディレクトリからの相対パス） |
| `src/new.rs` | `run` | `&ConfigFile`、`Request`、`Environment`、`&mut Used` | `Result<Created, NewError>` |
| `src/new.rs` | `NewError`・`RejectionError` | なし | 下の表 |
| `src/outturn.rs` | `created_report` | `&Run`、ID、書いたファイルのパス | `Report`（item と `result.info` の `id` を持ち、text を 2 行にした結果） |
| `src/cli.rs` | `From<NewError> for Vec<RunError>` | `NewError` | `Vec<RunError>`（読み飛ばしはファイルごとに 1 つ） |

型の名前の解決と型の定義、ID の形の判定、雛形の差し替え、起票、検証しないグラフは
[sara-core を呼ぶモジュールが包む関数と外へ渡す型](sara-core-module-surface.md) が持つ。`generated` の entry は frontmatter の層の
`generated_entry`、`generated.by` の値の判定は同じ層の `check_generated_by`、置き場所の畳み方は設定のモジュールの `relative_location`、
置き場所の照合は [サブコマンドが共通に使うモジュールが外へ公開する関数と型](cli-common-module-surface.md) の `check_placement` を使う。

### 誤りの型と文と共通コード

`NewError` は、`Generate`・`Load`・`Unreadable`・`HumanId`・`Template`（下の層の誤りを transparent で持つ）、`Rejected(RejectionError)`、
`Write { path, source }` の variant を持つ。`new` が自分の規則で拒む起票と、sara-core の起票が拒んだ ID と既にある出力先は
`RejectionError` にし、共通コードはすべて `E_PRECONDITION` にする。

| `RejectionError` の variant | 文 |
|---|---|
| `UnknownType` | `` `<書いた型の名前>` is not a type of the model `` |
| `Slug` | `` slug `<slug>` is not made of lowercase letters, digits and hyphens, or starts with a hyphen `` |
| `IndexSlug` | `` slug `index` is the name of the generated index.md `` |
| `NotRelative` | `` location `<arg>` is not a relative path inside the config directory `` |
| `Mismatch` | `` location `<arg>` is not the location of <type>, <型の置き場所> `` |
| `NotCategory` | `` location `<arg>` is not docs/test/<category> with a category of the config file `` |
| `OutsideScanRoot` | `` location `<arg>` is outside the scanned directory <走査の範囲> `` |
| `OtherLocation` | `` location `<arg>` is inside the location of <ほかの型> `` |
| `TestRoot` | `` location `<arg>` is inside docs/test, which holds only test items `` |
| `NotAnOption` | `` `<token>` after -- is not an option `` |
| `UnknownOption` | `` `<option>` is not a field of <type> `` |
| `Repeated` | `` `<option>` is given more than once `` |
| `MissingValue` | `` `<option>` needs a value `` |
| `EmptyValue` | `` `<option>` has an empty value `` |
| `ControlCharacter` | `` `<option>` has a line break or a control character `` |
| `NotAChoice` | `` `<option>` has `<value>`; use one of: <選択肢> `` |
| `NotTimestamp` | `` `<option>` has `<value>`, which is <時刻の誤りの文> `` |
| `NotAnId` | `` `<option>` has `<value>`, which is not an item ID of letters, digits, hyphens and underscores `` |
| `Missing` | `` <type> needs `<option>` `` |
| `EmptyBy` | `generated.by from <--by か MITODOKE_GENERATED_BY> is empty` |
| `InvalidBy` | `generated.by from <--by か MITODOKE_GENERATED_BY> has a double quote, a backslash or a line break` |
| `ByNotUtf8` | `MITODOKE_GENERATED_BY is not UTF-8` |
| `NotTerminal` | `generated.by needs --by or MITODOKE_GENERATED_BY when stdin and stdout are not both a terminal` |
| `Exists` | `<絶対パス> already exists; new does not overwrite it` |
| `DuplicateId` | `identifier <ID> is already used by <ほかのファイルの絶対パス>` |
| `Refused` | `<sara-core の理由>`（sara-core が起票を拒んだ文をそのまま。ID の形の誤りと、読めない内容） |

sara-core の起票の誤りは、型がモデルに無いことを `UnknownType` に、ファイルが既に frontmatter を持つことと作成の時点で
既にあることを `Exists` に、ID の重複を `DuplicateId` に、不正なオプションを `Refused` に、ほかのファイルの読み書きの失敗を
`NewError::Write`（item の絶対パス）に写す。雛形の 2 度目の差し替えは `NewError::Template` にし、文は
`the document template of <型の id> is already installed` にする。

| 誤り | 共通コード |
|---|---|
| `--` の前の引数の誤り（位置の引数の数、知らないオプション、`--by` の 2 回の指定、UTF-8 でない `--by`） | `E_INPUT` |
| `NewError::Rejected`、`HumanIdError::NotConfigured`・`Output` | `E_PRECONDITION` |
| `HumanIdError::Run`・`Failed`（識別子のコマンドを起動できない、段が失敗に数える終わり方をした） | `E_IO` |
| `NewError::Write` | `io::ErrorKind` から選ぶ |
| `NewError::Template`（雛形の 2 度目の差し替え。1 回の実行では起きない） | `E_INTERNAL` |
| `NewError::Generate`・`Load`・`Unreadable` | 各誤りの型の写しのとおり |

## 出典

根拠の決定は次の ADR が持つ。

- [new は引数の置き場所を、設定ファイルのあるディレクトリからの相対パスとして読む](../adr/new-location-read-from-config-directory.md)
- [new は引数の置き場所を畳んでから型の置き場所と要素ごとに比べ、畳んだ形を file: に出す](../adr/new-location-folded-and-matched-by-element.md)
- [new は起票に成功したときの 2 行を id: → file: の順に固定する](../adr/new-prints-id-line-then-file-line.md)
- [new は置き場所を設定に持たない独自の型を、走査の範囲の下で、ほかの型とテストの置き場所の外に限って起票する](../adr/new-places-types-without-location-inside-scan-range.md)
- [new は区切りの後に、型のフィールドと relation のオプションと id・name・description のオプションを受け付け、ほかのオプションと使えない値を拒む](../adr/new-takes-field-relation-and-id-options-and-rejects-others.md)
- [new は区切りの前と後でオプションを分けて読み、区切りの前の --json だけで引数の誤りの出し方を決める](../adr/new-separator-splits-subcommand-options-from-field-values.md)
- [new は指定しなかった必須の欄のうち、モデルが仮の値を持つものに仮の値を書く](../adr/new-writes-model-placeholder-for-omitted-required-fields.md)
- [new は必須で仮の値を持たないフィールドを省いた起票を、1 つの規則で拒む](../adr/new-rejects-omitted-required-fields-without-placeholder.md)
- [new が書く item の本文は `# <name>` の 1 行だけにする](../adr/new-writes-only-name-heading-as-body.md)
- [new は入力を検査してから、実行時に差し替えた雛形と sara-core の起票で item のファイルを書く](../adr/new-writes-item-through-sara-core-init-with-runtime-template.md)
- [走査の根がまだ無いときは、読み飛ばしにせず item の無い読み込みにする](../adr/missing-scan-root-loaded-as-no-items.md)
- [new は型の ID の書式に従って採番し、採番と ID の重複の確かめは既存の item のグラフを渡して sara-core に任せる](../adr/new-numbers-ids-by-type-id-format-with-existing-items-graph.md)
- [new は frontmatter の type のほかの値をすべて二重引用符で囲んで書く](../adr/new-writes-values-double-quoted-except-type.md)
- [slug は英小文字・数字・ハイフンだけからなり、ハイフンで始まらない、空でない文字列に限る](../adr/slug-limited-to-lowercase-digits-hyphen-without-leading-hyphen.md)
- [generated.by は自由な文字列とし、空の値と二重引用符・バックスラッシュ・LF・CR を含む値だけを拒む](../adr/generated-by-free-form-except-empty-quote-backslash-line-break.md)
- [new は置き場所を引数で受け取り、型ごとの置き場所と比べる](../adr/new-takes-location-argument.md)
- [new は照合を通った置き場所のディレクトリが無ければ作り、拒んだ起票では作らない](../adr/new-creates-missing-location-directory.md)
- [成功した起票は、書いた item のファイルと作った置き場所のディレクトリのほかに何も残さない](../adr/new-leaves-only-written-item-file.md)
- [new は generated の by と at の値を二重引用符で囲んで書く](../adr/generated-values-written-double-quoted.md)
- [generated.by の出どころは指定があるかで選び、選んだ値が空なら次の出どころへ移らずに起票を拒む](../adr/generated-by-source-chosen-by-presence.md)
- [入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする](../adr/common-codes-per-cause-with-own-rule-rejections-as-precondition.md)
