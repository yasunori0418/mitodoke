---
id: "CASE-3ddbc624-1d9f-4283-8a89-de900677286a"
type: test_case
name: "verify の受け入れテスト"
description: "verify に item を渡した実行と対話が、端末からの実行でだけ、指された item の verified に人の確認を書いてそのファイルだけをコミットし、使えない識別子・未コミットの変更・読めない時刻・書き足せない形などでは何も書かずに exit code 2 で終わり、solution と use_case では記録の前に確認の問いを標準エラーに出し、渡されたコメントをコミットの本文にし、コミットに失敗したら元の内容に戻し、対話では起点の型と一覧から選ばせて記録すると選ばれた item だけに書き、どの終わり方でもそこまでの記録をファイルごとにコミットし、引数と出力が共通の規則に従うことを、ビルドしたバイナリを疑似端末で実行する受け入れテストで確かめる"
resource: "tests/verify.rs"
status: stable
covers:
  - "TC-6e8fb373-04bd-4145-a18c-19f0ca0fd58a"
  - "TC-e6aefd5a-028f-434c-8ae5-f7a7b4959e35"
  - "TC-d63883ab-1290-479b-9333-9c763599dcd7"
  - "TC-6973a558-339b-4427-b189-355661aaf09a"
  - "TC-e9032988-d9b5-4cd1-a20c-b86a6bdb20e8"
  - "TC-1ee1d475-3141-40e5-a3d4-23939910c880"
  - "TC-57530d54-9a84-445a-ae69-a9531b20bf25"
  - "TC-e783a222-5755-4f32-aac6-288c2af4c352"
  - "TC-b7fe16e9-59eb-4a01-b592-1b82b3264f42"
  - "TC-3b7a2bd6-93f1-4641-b489-62f96d5c378a"
  - "TC-a16de2d2-88d7-42af-83b9-bdbfcac01594"
  - "TC-efbbcaa3-fb21-41ac-94a3-b8f8127cd058"
  - "TC-029535e9-7355-4191-8257-c97ad07bff5b"
  - "TC-6e804e8e-bd0f-4bfc-b526-23573005050e"
  - "TC-60c61199-5d73-4bc4-9387-87521c61a288"
  - "TC-d1bd90d7-997c-4016-8854-cb5acd0cd9ea"
  - "TC-a3456052-3173-473f-9f7d-f731d3e820e1"
  - "TC-fcb96894-b693-45db-a4bc-0f226c324c67"
  - "TC-eedb233d-11b6-4f21-9d21-ff6984a1bd46"
  - "TC-923217bc-dbc8-402c-b575-3450375e29a2"
  - "TC-7a0bce70-66f1-4ff9-91eb-387b9b64d830"
  - "TC-7267e6ae-2bf7-4e1c-9770-22ba23badff9"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T11:29:19+09:00"
---

# verify の受け入れテスト

## 確かめること

`tests/verify.rs` の受け入れテストは、fixture の写しを一時ディレクトリの中で git リポジトリにし、ビルドしたバイナリを疑似端末で実行して、
`verify <item>` と、対話の `verify -i` を確かめる。対話は、画面の文を待ってから入力とシグナルを送って進める。次の test_condition の規則を確かめる。

- [識別子のコマンドの出力が空・複数行・二重引用符やバックスラッシュを含むか、コマンドが失敗したとき、verify は何も書かずにエラーで終わる](human-id-rejected-on-invalid-command-output.md) の、`<item>` を渡した実行と、拒む class の対話
- [verify は同じ人の最後の verified の要素の at だけを書き換え、無ければ要素を 1 つ足し、ほかの要素とキーを保って YAML として読める frontmatter を残す](verify-appends-verified-preserving-frontmatter.md) の、`<item>` を渡した実行
- [verify は渡された item を ID の完全一致、パスの順に決め、決まらない指し方と、引数の形やオプションの併用の誤りを、何も書かずに exit code 2 で拒む](verify-item-argument-resolved-and-option-combinations-rejected.md) の、`-e` を除く部分
- [verify は有効な item の時刻を読めないとき、generated が無いとき、verified がリストでないときに、item を表示せず何も書かずに exit code 2 で終わる](verify-stops-on-unreadable-timestamps.md)
- [verify は記録した item をどの終わり方でもファイルごとにコミットし、確認の対象のファイルに未コミットの変更があれば表示の前に拒む](verify-commits-recorded-items-per-file.md) の、ビューアとエディタを使う部分と、対話でコメントを入力する規則と、入力の読み取りの失敗を除く部分
- [verify は solution と use_case に人の確認を記録する前に、その型を指す quality の確認の問いをすべて表示し、答えをグラフに書かない](verify-shows-review-questions-before-recording.md) の、`<item>` を渡した実行で、エディタの文面を除く部分
- [verify は、item を渡した実行では渡した item にだけ、対話では人が記録すると選んだ item にだけ人の確認を書く](verify-records-only-chosen-items.md) の、コメントのエディタを開くことを除く部分
- [verify は起点の型を solution・adr・ubiquitous_term から選ばせ、adr と用語はファイル名の順の一覧から選ばせる](verify-starts-from-root-type-and-lists-adr-and-term.md)
- [verify の対話はビューアとエディタの設定が無くても警告を 1 回ずつ出して記録でき、item を渡した実行はエディタの設定が要るときだけ拒む](verify-dialogue-falls-back-with-warnings-without-viewer-or-editor.md) の、対話でどちらのキーも無い規則と、`-e` を渡さない `<item>` の実行の規則と、キーの有無ごとの警告
- [verify の対話は確認済みの item を表示せず一覧からも外し、下に確認の対象が残るときだけ印を付けて枝の候補に出し、deprecated の item は出さない](verify-offers-unconfirmed-items-and-marks-confirmed.md) の、一覧と根の候補と、表示するかどうか
- [人の確認には、by が human: で始まり at が generated.at 以降の verified の要素だけを数え、間隔の起点もその要素から決める](human-verification-counted-by-actor-and-time.md) の、対話が確認済みとする確認
- [再確認待ちの判定は、下流の generated.at と generated.at 以降の verified の時刻のうち最も新しいものを基準時刻にして、上流の generated.at と比べる](stale-judged-against-reference-time.md) の、対話が再確認待ちとする item
- [設定ファイルは、--config を省いた実行では作業ディレクトリからだけ読まれ、上のディレクトリは探されない](../foundation/config-read-from-working-directory.md)
- [どのサブコマンドの --json も、exit code 2 でなければ results[] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes[] を出し、exit code 2 なら results[] を空にして誤りをトップレベルの errors[] に置く](../foundation/envelope-shape-by-subcommand-kind.md) の、ファイルを書く規則と exit code 2 の規則
- [人の確認と human: の generated.by は、標準入力と標準出力の両方が端末である実行でだけ書かれる](../foundation/human-record-only-from-terminal.md)
- [エンベロープは作業ディレクトリを workingDirectory に出し、読んだ設定ファイルの絶対パスと実際に使った暗黙の入力の値だけを info に記録する](../foundation/implicit-inputs-recorded-in-info.md)
- [exit code 2 で終わるときの診断の文は、原因のオプション・環境変数・ファイルのパス・ref を名指す](../foundation/input-error-diagnostic-names-its-cause.md) の、オプションと、ファイルのパスの class
- [文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる](../foundation/item-key-and-label.md) の、書いたファイル
- [どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる](../foundation/subcommand-common-interface.md) の、`verify` の規則のうち、ビューアとエディタを使うものと、入力の読み取りの失敗のほか
- [既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る](../foundation/text-output-in-english.md)
- [new と verify は、実行した環境のローカルの UTC オフセットを付けた秒までの同じ形で時刻を書く](../foundation/timestamp-written-in-local-offset.md)
- [ファイルの読み飛ばしとモデルを読めないことは強さの設定に依らず読み込みの前提として扱われ、sara check の項目の違反は gap・fresh・verify を止め、欠けたグラフのまま検査も書き込みも進まない](../foundation/unreadable-input-stops-processing.md) の、読み飛ばしと `sara check` の項目の違反で `verify` が止まること

fixture は、`solution` を指す確認の問いと `use_case` を指す確認の問いを持つ `quality` を 1 本ずつ、ほかの型の item を 1 本ずつ持ち、どの item の `generated.at` も同じ時刻で、識別子のコマンドが `alice` を出力するグラフである。
各テストは、写しを書き換えてから最初のコミットにして入力を作る。記録した実行では、対象のファイルの全文が、書いた時刻のほかは期待の
とおりであること、ほかのファイルが変わらないこと、増えたコミットが 1 つで対象のファイルだけを含むことを確かめる。記録の前に拒む実行では、ファイルもコミットも増えないことを確かめ、
その多くは `--json` と text の両方で流して、text の診断が `errors[]` と同じ文になることも確かめる。

| 入力 | 結果 |
|---|---|
| `--json` の記録 | exit code 0 で、`command` が `verify`、`dryRun` が偽、`results[]` は `documents` の 1 つの要素になる。item は書いたファイル 1 つで `label` が相対パス、`changes[]` はその item の `modify` 1 つになる。`info` は設定ファイルの絶対パスと人の識別子を持つ。`at` は実行の前後の時刻の間にある |
| text の記録 | `## file` と `## changes` の節だけが標準出力に出る。全文で確かめる |
| `verified` の、キーが無い、値の無い、コメントの付いた、null、空のリスト | 要素 1 つのブロックの形になり、コメントが残る |
| `by` が一致する要素が 1 つ（末尾にあるもの、後ろに別の人の要素が続きほかのキーと行末のコメントを持つもの）と 2 つ | 一致する最後の要素の `at` の行の値だけが変わる |
| 前方だけ一致する別の人の要素と、`human:` でない要素だけを持つ | 末尾に要素が 1 つ足される |
| 要素のある `verified` と、値の無い `verified` が、frontmatter の最後のキーであるものと、後ろに `generated` が続くもの | どちらも同じになる |
| 改行が CRLF のファイル | 足した行も CRLF になる |
| インラインのリスト、ブロックのリストの中のインラインの要素、リストでない `verified` | 初めの 2 つは `E_PRECONDITION`、リストでない値は時刻の確かめが先に拒んで `E_INPUT` になり、文が ID とファイルのパスを名指す |
| 識別子のコマンドの、改行の無い・LF・CRLF で終わる 1 行と、最後でない段が SIGPIPE で終わる組 | `human:alice` を記録する |
| 識別子のコマンドの、空・LF か CR が残る・二重引用符・バックスラッシュを含む出力、受け付けられる 1 行を出力してから失敗する最後の段と途中の段、起動できないコマンド | 出力の誤りは `E_PRECONDITION`、失敗は `E_IO` で、`info` に人の識別子を記録しない |
| 設定ファイルと別のディレクトリで `--config` を渡し、ID、ID と同じ名前のファイルがあるときの ID、相対パス、絶対パス、途中にシンボリックリンクのある絶対パスで指す | どれも同じ item に記録し、`label` は設定ファイルのあるディレクトリからの相対パスになる |
| 同じ実行で、設定ファイルのあるディレクトリからの相対パスで指す | `E_NOTFOUND` になる |
| ID の一部、item でないファイル、ディレクトリ、無いファイル、空の文字列 | `E_NOTFOUND` で、文が引数を名指す |
| 確認済みの item と、`deprecated` の item | 確認済みの item には記録し、`deprecated` は `E_PRECONDITION` で拒む |
| adr・ubiquitous_term・test_condition・use_case と、ファイル名の途中に `.` を持つ独自の型の item | 件名が `docs(<型>): <ファイル名から .md を除いたもの>` で本文の無いコミットになり、未コミットの変更が残らない |
| 前後の空行（空白だけの行を含む）と `#` で始まる行を持つコメントを、`-m`・`--message`・`-f`・`--file` で渡す。`-f` のパスは、設定ファイルと別の実行したディレクトリからの相対パスと絶対パス | 前後の空行だけを除いたコメントが、件名と空行のあとの本文になる。標準エラーには何も出ない |
| `--message=-x` と `-m=-x` | `-x` が本文になる |
| 空の `-m`、空白だけの行の `-m`、空のファイルの `-f`、オプションの無い実行 | 本文の無いコミットになる |
| `solution` の item に `-f` で渡す、無いファイル、読む権限の無いファイル、ディレクトリ、UTF-8 でないファイル | 順に `E_NOTFOUND`・`E_PERMISSION`・`E_IO`・`E_INPUT` で、文がファイルの絶対パスを名指し、確認の問いは出ない |
| `solution` と `use_case` の item と、その型を指す `quality` が 1 本か 3 本（`draft` を含み、ID の順がファイル名の順とも slug の順とも name の順とも食い違う。`deprecated` のものがもう 1 本ある）のグラフ。本文の形は、「## 仕様」節の後ろに別の節がある、「## 仕様」節が 2 つある、節が末尾まで続く、節が無いの 4 つで、型と本文の形のすべての組を 1 本か 3 本のどちらかで流す | 有効な `quality` の問いが、`quality` の name の見出しを付けて ID の順に標準エラーに出る。`--json` の標準出力はエンベロープだけで、問いを載せない |
| `solution`・`use_case`・`design` の item と、どの型を指す有効な問いも無いグラフ（`quality` が `deprecated` か、`review_question_for` を持たない） | 問いを出さずに記録する |
| `design` と `quality` の item と、`solution` と `use_case` を指す問いが 1 本ずつと 2 本ずつあるグラフ | 問いを出さずに記録する |
| `solution` の item と、`review_question_for` の名前のフィールドを持つ独自の型の item があるグラフ | `quality` の問いだけが出る |
| `solution` の item が、未コミットの変更を持つ・`deprecated`・`verified` がインラインのリスト、または有効なほかの item の時刻を読めないグラフで、`-f` に無いファイルを渡す | それぞれの理由の誤り 1 つだけになり、コメントのファイルの誤りも確認の問いも出ない |
| 標準エラーに書く `pre-commit` の hook | 確認の問いが hook の出力より前に出て、item には人の確認だけが書かれる |
| `solution` の item を、標準エラーのファイルに書けなくして記録する | `E_IO` で、何も書かずコミットもしない |
| ほかのファイルに、ステージ済み・作業ツリーだけ・追跡していない変更がある | 記録でき、それらの変更はコミットに入らず元の状態で残る |
| 対象のファイルが、変更した・ステージした・追跡していない・ignore されたもの | ファイル 1 つにつき `E_PRECONDITION` の誤り 1 つになり、文が git リポジトリの根からの相対パスで名指す。設定ファイルが根の下のディレクトリにあっても同じになる |
| git リポジトリでないディレクトリと、`PATH` に git が無い実行 | `E_IO` になる |
| 失敗する `pre-commit` の hook | `E_IO` で、ファイルが元の内容に戻り、コミットも未コミットの変更も残らない。hook の出力は標準エラーに出る |
| 対象のファイルをディレクトリに替えてから失敗する hook | exit code 2 で、文がコミットの失敗と、戻せなかったファイルのパスを示す |
| 読み取り専用のファイル | `E_PERMISSION` で、文が書けなかったファイルのパスを名指し、書き戻しの失敗は出ない |
| 書けるファイルの大きさを 0 にした実行 | exit code 2 で、文が書き込みの失敗と書き戻しの失敗を示し、コミットしない |
| `PATH` の先頭に置いた代わりの git が、状態を調べ終えた直後に対象のファイルを書き換える | `E_PRECONDITION` で、書き換えた中身がそのまま残る |
| 標準入力と標準出力の両方か片方が端末でない実行（判定を外す環境変数を置いても） | `E_PRECONDITION` で、設定を読まないので `info` を出さない |
| `TZ` の違う実行 | `at` が、正・負・ゼロのオフセットを付けた秒までの形になる |
| 対象の item か、ほかの有効な item（`draft` を含む）が、`generated` が無いか、`generated.at`・`verified[].at`・`stale_after` が時刻でないか、`verified` がリストでない | `E_INPUT` で、文が ID・ファイルのパス・キーを名指す |
| 読めない時刻を持つ 2 つの有効な item と 1 つの `deprecated` の item | 有効な 2 つだけが ID の順に誤りになる。`deprecated` の item だけなら記録できる |
| 接続漏れ、壊れた参照、空の `stale_after`、読み飛ばすファイル（既定の強さと、報告に下げた設定） | どちらの設定でも `E_INPUT` で、`detail` がファイルの絶対パスと、違反では契約名を持つ |
| 作業ディレクトリに設定が無い（上のディレクトリにある、どこにも無い）、`--config` が無いファイルを指す | `E_NOTFOUND` で、文が設定ファイルのパスを名指し、`info` を出さない |
| 作業ディレクトリに不正な設定、上のディレクトリに正しい設定がある | `--config` を省くと作業ディレクトリの設定の誤りになり、上の設定を指すと記録できる。上の設定を指した対話でも記録できる |
| 記録と item の無い誤りと `--help` を、`C` と日本語の言語の設定で実行する | 出力が一致し、「…」のほかは ASCII の文字だけになる |
| 設定の無いディレクトリでの `--help` と `-h`（`--json` との組と、後ろに引数の誤りがある組を含む） | 使い方だけを出して exit code 0 で終わる |
| 設定の無いディレクトリでの、`<item>` の無い実行、`--all`、余分な引数、知らないオプション（後ろに `--help` がある組を含む）、値の無い `--config`・`-m`・`-f`、`-m "-x"`、`-m` と `-f` の併用、2 回の `-m` と 2 回の `-f`（短い形と長い形を 1 回ずつ書く組を含む）、`-f -` | exit code 2 で、診断が原因の引数を名指す。`--json` では `E_INPUT` で、`detail.argument` がその引数になる |
| `verify <item>` のコミットの git が、コミットせずに 130 か SIGINT で終わる | 記録する前の内容に戻り、exit code 130 になる。text では標準エラーに、`--json` ではエンベロープの `E_MITODOKE_INTERRUPTED` の 1 つだけの誤りに、中断したことが出る |
| 同じ git が、コミットを終えてから 130 か SIGINT で終わる | 記録できたものとして exit code 0 になる。対話でも、コミットの失敗に数えない |
| 同じ git が割り込みで終わり、対象のファイルがディレクトリに替わっていて戻せない | exit code 2 で、文が割り込みと、戻せなかったファイルのパスを示す |
| 同じ git が割り込みで終わり、コミットできたかを調べる git も失敗する | コミットの失敗になる。`<item>` を渡した実行では元の内容に戻し、対話では記録を残す |
| Ctrl-C のキー。`verify <item>` と対話の識別子のコマンドの実行中と、`verify <item>` のコミットの hook の実行中 | 識別子のコマンドの実行中では何も書かずにその場で終わり、hook の実行中では元の内容に戻して exit code 130 になる |
| コミットの hook の実行中に、mitodoke だけに送った SIGINT | 終わらずに、記録してコミットする |

対話は、次の入力で確かめる。画面の全文を比べる行では、候補の番号と並び、入力を促す行、item の中身、コミットを知らせる行が、標準出力にそのとおりに出ることも確かめる。

| 入力 | 結果 |
|---|---|
| `adr` か `ubiquitous_term` を選び、ファイル名のバイト順が ID の順とも辞書の順とも違う 4 本の一覧からすべてを選ぶ | 一覧の順に 4 本を表示する。どれも記録しなければ、何も書かれずに exit code 0 で終わる。画面の全文を比べる |
| `--interactive` で始め、一覧から、改行で終わらない 1 本を選んで記録する。ほかの item に未コミットの変更がある | その 1 本だけを表示して記録し、本文の無いコミットにする。ほかの item の変更は、拒まれずコミットにも入らない。画面の全文を比べる |
| 空の行、0、候補に無い番号、文字、符号の付いた番号、2 つの番号、桁の多い番号 | 番号の範囲を示して訊き直し、そのあとの正しい番号（前後に空白のあるものを含む）で続く。画面の全文を比べる |
| `draft` と `deprecated` の `adr`、人の確認が `generated.at` より前・同じ時刻の `adr`、`human:` でない確認だけの `adr`、確認を伝える独自の relation の上流が、確認のあと・同じ時刻・前に変わった `adr`（人の確認のあとにエージェントの確認があるものと、最も新しい確認が中央にあるものを含む） | 一覧に、有効で、確認済みでない item だけが、印を付けずに出る |
| `adr` か `ubiquitous_term` のただ 1 本が、確認済みか `deprecated` のグラフ | 対象が無いことを表示して exit code 0 で終わる |
| 確認の対象が自分に残る `solution` が 1 本と、確認済みの `solution` と `deprecated` の `solution` | 選ばせずに根にして表示する |
| 根になる `solution` が確認済みで、下流にだけ確認の対象が残る | 対象が無いことを表示して exit code 0 で終わる |
| 確認の対象が残る `solution` が 3 本（うち 1 本は確認済みで、下流に対象が残る）と、対象の残らない `solution` が 1 本。ID の順とファイル名の順が食い違う | 3 本が ID の順に並び、確認済みのものにだけ印が付く。選んだ `solution` だけを表示する |
| 確認の対象へ、`deprecated` の item を経由してしか届かない `solution` だけのグラフ | 根の候補が無く、対象が無いことを表示して exit code 0 で終わる |
| 同じ `solution` と、自分が確認の対象の `solution` | 後の `solution` を、選ばせずに根にして表示する |
| 4 本を順に表示し、1 本めを記録し、2 本めで次へ進み、3 本めで中断を選ぶか、Ctrl-D を送るか、記録する番号のあとに Enter でなく Ctrl-D を 2 回送る | 1 本めにだけ、選んだときの時刻で確認が書かれて、コミットされる。4 本めは表示されず、exit code 0 になる |
| 起点の型の入力待ちか、2 本を記録したあとの入力待ちに、Ctrl-C のキー（行の途中を含む）か SIGINT を送る | そこまでの記録を、ID の順でなく記録の順にファイルごとにコミットし、診断を出さずに exit code 130 になる |
| 1 本を記録したあと、2 本めを表示している間に、読み取り専用にするか書き換えてから記録を選ぶ | 2 本めを変えず、1 本めをコミットして、exit code 2 で理由を示す。3 本めは表示しない |
| 3 本を記録し、最後の 1 本のほかのコミットを、hook が失敗させるか git に SIGINT を送るか、代わりの git が exit code 130 で終わって失敗させる。最後まで終えるときと、Ctrl-C で中断するとき | 失敗した 2 本を順に診断に並べて exit code 2 になる。その 2 本は記録が作業ツリーに残り、最後の 1 本はコミットされる |
| 1 本を記録したあと、2 本めを書き換えてから記録を選び、1 本めのコミットも hook が失敗させる | 2 本めの誤り、1 本めのコミットの失敗の順に診断に並べて exit code 2 になり、1 本めの記録が作業ツリーに残る |
| 一覧の 3 本のうち 2 本の `verified` がインラインのリスト | どの item も表示せず、2 本を並べて exit code 2 で終わる |
| 一覧の 2 本が、変更した・追跡していない・ignore されたもの | 同じ |
| git リポジトリでないディレクトリと、`PATH` に git が無い実行 | どの item も表示せずに exit code 2 で終わる |
| 拒む識別子のコマンド、有効な item の読めない時刻、`sara check` の項目の違反、読み飛ばすファイル、無い設定、端末でない実行 | 標準出力に何も出さず、`<item>` を渡した実行と同じ文を標準エラーに出して exit code 2 で終わる |
| 設定のキー `viewer_command` と `editor_command` の有無の 4 つの組 | 無いキーの警告だけが、初めの画面より前に 1 行ずつ出る |
| どちらのキーも無い設定と、起動を記録するコマンドを指す環境変数 `EDITOR`・`VISUAL`・`PAGER` で、2 本以上を表示する対話と、何も記録しない対話 | 警告は繰り返されず、環境変数のコマンドは起動しない。コミットの本文は無い |
| `-i` と、`<item>`・`-m`・`-f`・`--json` の併用、2 回の `-i` | 設定を探す前に exit code 2 で拒む。`--json` との併用では、エンベロープの `detail.argument` が `--json` になる |

## 範囲

次のものは範囲の外とする。

- ビューアとエディタの起動（`verify <item>` の `-e` を含む）と、対話で出す確認の問い
- 根の `solution` から枝を選ぶこと。起点に `solution` を選んだ対話は、根だけを対象にする
- 環境変数が原因の誤りと、基準のリビジョン。`verify` はどちらも読まない
- モデルを読めないこと。独自の定義の誤りは、設定の検証が先に拒む

番号の入力の読み方の細部と、端末を読めないことと書けないことは [対話のモジュールの単体のテスト](dialogue-module-unit-tests.md) が、
候補の並びの細部は [対話の候補を計算するモジュールの単体のテスト](walk-module-unit-tests.md) が、
git の状態の出力の読み方と、同じ秒のうちに記録し直してコミットする変更が無いときの失敗は [git のモジュールの単体のテスト](git-module-unit-tests.md) が、
誤りの種類ごとの共通コードは [サブコマンドに共通の部分のモジュールの単体のテスト](../foundation/cli-module-unit-tests.md) が、
確認の問いとコメントの文字列の切り出しの細部は [verify のモジュールの単体のテスト](verify-module-unit-tests.md) が持つ。
テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
