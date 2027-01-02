---
id: "DSG-db8bc56e-f98f-41c5-94f7-1eaeebdbc55b"
type: design
name: "index は設定と読み込んだ item から index.md の内容を組み立て、違うファイルだけを書くか、--check で差分と残ったファイルを報告する"
description: "index の処理の順、生成する index.md の集合と載せる item、本文と 1 行の組み立て、ファイルとの比べ方と書き込み、--check の報告、誤りの型と文と共通コードを決める"
section: product-scope
status: stable
satisfies:
  - "REQ-22777b11-c3be-4c74-b4f6-49885253b6e1"
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
depends_on:
  - "DSG-4e5433cd-56bb-4008-a16b-f42f236f19c4"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
  - "DSG-ba614ade-8866-4b49-9568-02e476dd8c4b"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T22:27:43+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:22:13+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:44+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:53+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:32+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:09+09:00"
---
# index は設定と読み込んだ item から index.md の内容を組み立て、違うファイルだけを書くか、--check で差分と残ったファイルを報告する

## 設計

`index` のサブコマンドのモジュール `src/index.rs` が、設定と読み込んだ item から `index.md` の内容を組み立て、
ファイルと比べて、違うファイルだけを書くか、`--check` で差分と残ったファイルを報告する処理を決める。読み込みの
扱いは [ドキュメントグラフの読み込みを 1 つの結果にまとめる](unified-graph-loading.md)、設定の値の形は
[設定ファイルのキーと読み込みの検証](config-file-keys-and-validation.md)、item とエンベロープの形は
[結果エンベロープを outturn のモジュールで組み立てる](result-envelope-assembly.md) が持つ。

### 処理の順

`run` は次の順に進め、最初の誤りで止める。

| 順 | 処理 | 止まるとき |
|---|---|---|
| 1 | 生成のモジュールの `prepare` で設定を読み、モデルを組み立てる。読み込みの `load` で、組み立てたモデルを install して item を読み、`readable` で読み飛ばしを確かめる | 設定・モデル・読み込みの誤り、読み飛ばし |
| 2 | 生成する `index.md` の内容を組み立てる。ファイルは見ない | なし |
| 3 | 生成したファイルごとに、ファイルの内容と比べる | 既にある `index.md` を読めない |
| 4 | `--check` なら書かずに差分と残ったファイルを報告し、無ければ違うファイルを書く | 置き場所の下を読めない、書けない |

- 読み込みの重複した ID と sara の検証の指摘では止めない。`index` は読み込んだ item の列だけを使い、グラフと指摘は使わない
- 走査の根がまだ無いときは、item の無い読み込みになる。型の `index.md` は題だけに、区分の `index.md` は 2 つの見出し
  だけになり、テストの置き場所の `index.md` は区分へのリンクを並べる
- `--check` でも、読み飛ばしがあれば止める

### 見出しの無い section の値と読み飛ばし

`index` は `section` の値を調べる処理を持たない。設定から組み立てたモデルは、`section` を持つ型の `section` に設定の
値だけを許すので、見出しを持たない値（設定に無い値）の item と `section` の無い item は、読み込みの段で読み飛ばしになる。
要件の「見出しの無い `section` の値で止まる」条件は、この読み飛ばしで満たす。`status` が `deprecated` の item でも止まる。

診断には、読み飛ばしたファイルをすべて、読み飛ばしの順に出す。1 つのファイルを `E_INPUT` の誤り 1 つにし、文は
`cannot read <絶対パス>: <読み飛ばしの理由>`、`detail` は `path`（絶対パス）にする。設定に無い `section` の値の
item の理由の文は sara-core のもので、走査の根からの相対パスと、フィールドの名前と値を含む（例: `` Invalid frontmatter in <パス>: field `section`: invalid value `bogus`, expected one of: `scope` ``）。

### 生成する index.md

設定ファイルのあるディレクトリを基点に、次の `index.md` を生成する。

| index.md | 題 | 本文 |
|---|---|---|
| `locations` の型ごとに `<置き場所>/index.md` | 置き場所の `title` | 型の本文 |
| 区分の一覧の区分ごとに `docs/test/<区分>/index.md` | 区分の名前 | 区分の本文 |
| `docs/test/index.md` | `Test conditions and test cases` | 区分ごとに `* [<区分>](./<区分>/index.md)` を区分の一覧の順に並べる |

置き場所のディレクトリが無ければ、作ってから書く。

### 載せる item

型の `index.md` には、item のファイルの絶対パス（走査の根と、根からの相対パスをつないだもの）の親が、設定ファイルの
あるディレクトリに置き場所のパスをつないだものと要素ごとに等しく、型がその置き場所の型である item を載せる。区分の
`index.md` には、区分のディレクトリの直下にある test_condition と test_case を載せる。シンボリックリンクは解決しない。
置き場所の直下に無い item は、どの `index.md` にも載せない。設定に置き場所を持たない独自の型の item も、その型の置き場所が
無いので、どの `index.md` にも載せない。行はファイル名のバイト列の順に並べる。

### 本文の組み立て

- risk の型の本文は、区分の一覧を値と見出しにした節に分ける。設定の `sections` がその型の値を持てば、その値と見出しの節に
  分ける。どちらでもない型は節に分けず、有効な item の行を並べる
- 節には、有効な item のうち `section` の値がその節の値のものを載せる。item の無い節は出さない。節は
  `## <見出し>`、空行、行の順に書き、節と節のあいだに空行を 1 つ置く
- 区分の本文は、``## Test conditions (`test_condition`)``、有効な test_condition の行、``## Test cases (`test_case`)``、
  有効な test_case の行の順にし、見出しのあとと次の見出しの前に空行を 1 つ置く。行の無い見出しも出す
- `status` が `deprecated` の item があれば、本文の末尾に ``## Inactive items (`deprecated`)`` の節を置き、
  ファイル名の順に並べる。区分では test_condition と test_case を 1 つの並びにする。主題の並びが空なら、題の直後に置く
- ファイルの内容は、本文が空なら `# <題>` と改行、空でなければ `# <題>`、空行、本文、改行にする

### 1 行の組み立て

行は `* [<リンク文字列>](./<ファイル名>)` に、説明があれば ` - <説明>` を、`adr` なら
` (<status>)` を続ける。

- リンク文字列は `name` にする。用語は、設定の言語の順に `name_<言語>` の値のうち長さ 0 でないものを「、」でつなぎ、
  1 つでもあれば `name（…）`（全角の括弧）にする。空白だけの名前は添える。そのあと、リンク文字列の全体の `[` と `]` を
  バックスラッシュでエスケープする
- 説明は、`description` が前後の空白を除いて空でなければ、改行を含む空白の連なりを空白 1 つに畳んだものにする。改行を
  含まない空白の連なりは残し、CRLF も空白 1 つになる。`description` が無いか、空か空白だけなら、本文の最初の段落にする。
  どちらも空なら ` - ` ごと省く
- `name`・`description`・`section`・用語の名前は、読み込んだ item のフィールドから引く

### 説明に使う段落

本文の最初の段落は、`index.md` の生成のスクリプトと同じ規則で取り出す。

- H1 は `# ` で始まる最初の行とする。H1 の無い本文は、段落を持たない
- コードフェンスは、前の空白を除いて `` ``` `` か `~~~` で始まる行で開閉する。フェンスの中は段落に数えず、段落の途中の
  フェンスは段落を終える
- 段落の前では、空白で始まる行、`#` で始まる行、箇条書き（`-`・`*`・`+` か、数字と `.` のあとに空白）の行、`|`・
  `>`・`<` で始まる行を飛ばす
- 段落の前の空行は飛ばし、段落の途中の空行（空白だけの行を含む）で段落を終える
- 段落の途中では、`#` で始まる行、箇条書きの行、`|`・`>` で始まる行で段落を終える。HTML の行と字下げした行はつなぐ
- 行は前後の空白を除いてつなぐ。前の行の末尾と次の行の先頭が、どちらも ASCII の印字できる文字（空白から `~` まで）の
  ときだけ空白 1 つを入れる

### ファイルとの比べ方と書き込み

生成したファイルごとに、ファイルの内容をバイト列で比べる。同じなら除き、違えば `modify`、無ければ `add` の変更にする。
既にあるファイルを読めなければ止める。

- 変更にしたファイルは、パスの要素ごとの順に書く
- `--check` の無い実行は、変更にしたファイルごとに親のディレクトリを作ってから書き、書いたファイルを `file` の `success` の
  item にして、`changes[]` に `add` か `modify` を並べる。最初に書けなかったファイルで止め、それより前に書いたファイルは
  残す。書いたファイルが無ければ、text 出力は `No findings.` になる
- `--check` の実行は書かず、変更にしたファイルを `kind` が `outdated_file` の `failed` の item にし、`changes[]` に書く
  はずだった変更を並べる。指摘の文は、違うときを `differs from the generated content`、無いときを `does not exist` にする
- `--check` の実行は、型ごとの置き場所のディレクトリとテストの置き場所 `docs/test` を根に、すべての深さで
  `index.md` という名前のファイルを探す。シンボリックリンクのディレクトリは降りず、無いディレクトリは飛ばす。
  読めないディレクトリでは止める。生成の対象に無いファイルを、`kind` が `outdated_file` の `failed` の item にして
  指摘の文を `is not a generated file` にし、`changes[]` には並べない。`--check` の無い実行は、残ったファイルを
  探さず、消さず、報告もしない
- item は、生成した `index.md` の item をパスの要素ごとの順に並べ、そのあとに残ったファイルの item をパスの順に並べる
- item のパスは、設定ファイルのあるディレクトリからの相対パスにする。その外のパスは絶対パスのままにする

### 引数と出力

`index` の引数は `--check` だけにする。使い方の文は、サブコマンドを `Generate the index.md files from the config file
and the items`、`--check` を `Report index.md files that differ from the generated content without writing them` にする。
`--check` の実行はエンベロープの `dryRun` を `true` に、無い実行は `false` にする。設定ファイルが無いときと読めない
ときのほかは、`info` に `configFile` を記録する。

### 関数と型

| 項目 | 引数 | 戻り値・形 |
|---|---|---|
| 定数 `INDEX_FILE` | なし | `index.md` |
| `run` | `file: &ConfigFile`、`check: bool` | `Result<Vec<ResultItem>, IndexError>` |
| `differences` | `file: &ConfigFile`、`config: &Config`、`docs: &[LoadedDoc]`、`strength: Strength` | `Result<Vec<ResultItem>, IndexError>`（差分と残ったファイルの item。ファイルは書かない） |
| `IndexError` | なし | 下の表の 5 つの variant |

`--check` の実行は、`differences` に失敗の強さを渡した結果をそのまま返す。`check` は、読み込み済みの item と、`outdated_file` に設定した
強さを渡して同じ関数を呼ぶ。`index --check` の差分は、強さの設定に依らず失敗のままにする。

段落の取り出し、本文の組み立て、比べ方、残ったファイルの探し方は非公開の関数にする。

### 誤りの型と文と共通コード

| variant | 文 | 共通コード |
|---|---|---|
| `Generate`（`GenerateError` を transparent で持つ） | 入れ子の誤りの文 | `GenerateError` の写しのとおり |
| `Load`（`LoadError` を transparent で持つ） | 入れ子の誤りの文 | `LoadError` の写しのとおり |
| `Unreadable`（読み飛ばしのすべてを transparent で持つ） | 読み飛ばしごとに `cannot read <絶対パス>: <理由>` | 読み飛ばしごとに `E_INPUT` |
| `Read { path, source }` | `cannot read <絶対パス>: <io の文>` | `io::ErrorKind` から選ぶ |
| `Write { path, source }` | `cannot write <絶対パス>: <io の文>` | `io::ErrorKind` から選ぶ |

`IndexError` は `src/cli.rs` で `Vec<RunError>` へ写す。`Unreadable` のほかの variant は、誤り 1 つの列にする。

## 出典

根拠の決定は次の ADR が持つ。

- [index の検査の実行は、残った index.md を kind が outdated_file の failed の item にし、指摘の文を is not a generated file にする](../adr/index-check-reports-leftover-file-as-outdated-file.md)
- [検査の強さは、契約名を単位に設定する](../adr/inspection-strength-set-per-contract-name.md)
- [index は生成した内容と違う index.md だけを書き、書いたファイルだけを結果に並べる](../adr/index-writes-only-differing-files.md)
- [index は見出しの無い section の値で止まる条件を読み飛ばしの扱いで満たし、section の値を調べる処理を持たない](../adr/index-stops-on-section-value-without-heading-through-scan-skip.md)
- [index.md の行の記号と空行、空の description と別言語の名前を、生成のスクリプトの出力に合わせる](../adr/index-line-marks-blank-lines-and-empty-values-follow-generation-script.md)
- [index.md には型の置き場所の直下にある item だけを並べ、直下に無い item はどの index.md にも載せない](../adr/index-lists-only-items-directly-under-location.md)
- [走査の根がまだ無いときは、読み飛ばしにせず item の無い読み込みにする](../adr/missing-scan-root-loaded-as-no-items.md)
- [サブコマンドを init・new・gap・fresh・index・matrix・model・verify・export・check に分け、init は初期の設定ファイルを生成する](../adr/subcommands-split-ten-ways-with-init-creating-config.md)
- [index の検査の実行は、生成の対象に無いのに残っている index.md も差分にする](../adr/index-check-reports-leftover-index-files.md)
- [index と model の --check は、比べるコミットしたファイルが無いことも差分として exit 1 で終える](../adr/missing-committed-file-counted-as-check-diff.md)
- [model は生成した内容と違うファイルだけを書き、--check の差分の item の kind を outdated_file にする](../adr/model-writes-only-differing-files-and-reports-outdated-file.md)
- [changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](../adr/envelope-changes-dry-run-label-and-path-keys.md)
- [グラフを読むサブコマンドはコミットした model.yaml を読まず、設定から組み立てたモデルを install する](../adr/graph-commands-install-model-built-from-config.md)
- [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](../adr/scan-skips-fail-check-and-block-graph-commands.md)
- [構造の契約の sara check の項目に違反するグラフでは、gap・fresh・verify が処理を始めずに終える](../adr/sara-check-violations-stop-gap-fresh-and-verify.md)
- [型と置き場所の一致を構造の契約にし、型ごとの置き場所を設定に持つ](../adr/type-location-match-is-structural-contract.md)
- [設定ファイルの絶対パスはリンクを解決せずに作る](../adr/config-file-absolute-path-built-without-resolving-links.md)
- [index.md を section の節に分けるのは、設定が section の値と見出しを持つ型にする](../adr/index-sectioned-for-types-with-configured-section-values.md)
- [index.md の section の節は、item が無ければ出さない](../adr/index-omits-sections-without-items.md)
- [index.md の節の中の行は、ファイル名のバイト順に並べる](../adr/index-lines-ordered-by-file-name.md)
- [deprecated の item は index.md の末尾の節に、主題で分けずにまとめる](../adr/deprecated-items-listed-unsectioned-at-index-end.md)
- [区分の index.md は、テスト条件とテストケースの見出しを item が無くても出す](../adr/category-index-always-shows-condition-and-case-headings.md)
- [テストの置き場所の index.md は、区分を区分の一覧に書いた順に並べる](../adr/test-index-lists-categories-in-configured-order.md)
- [製品の index は最上位の目次の index.md を生成しない](../adr/index-generates-no-top-level-index.md)
- [生成する index.md の、設定から導かない固定の文言を英語にする](../adr/generated-index-fixed-headings-in-english.md)
- [index.md の行はリンク文字列の角括弧をエスケープし、説明が無ければ説明の部分を省く](../adr/index-line-escapes-brackets-and-omits-missing-description.md)
- [説明に使う本文の段落の取り出し方と、改行のつなぎ方を定める](../adr/index-description-paragraph-extraction-and-line-joining.md)
- [用語のリンク文字列には、設定で選んだ言語ごとの名前を設定の順に添える](../adr/term-index-link-shows-configured-language-names.md)
- [risk の節はテストの区分と同じ語彙にする](../adr/risk-sections-follow-test-categories.md)
