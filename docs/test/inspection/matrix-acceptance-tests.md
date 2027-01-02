---
id: "CASE-df9cd83f-2219-4ea5-a823-636cc28bca4a"
type: test_case
name: "matrix の受け入れテスト"
description: "matrix がテスト資産ごとに有効な test_case・test_condition・risk の対応を出し、対応の付かないものも載せ、sara check の項目の違反では止まらず、一覧を作れないとき・重複・読み飛ばしでは exit code 2 で終わり、引数と出力が共通の規則に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる"
resource: "tests/matrix.rs"
status: stable
covers:
  - "TC-a94158c4-dc6b-4163-be29-db3657ccf745"
  - "TC-4351a998-cde9-4e14-b09b-e8745b4bf78b"
  - "TC-d9c1e287-0c25-4e74-9bcb-539287790ff2"
  - "TC-4f89961d-6b72-4b95-b1bc-f9a97ca840f6"
  - "TC-5c1b3586-aa5e-4098-bae4-62e7bc9f8515"
  - "TC-6895a267-2d1b-40d9-870c-cb33e54f1c96"
  - "TC-f1d6277c-72ad-4437-827e-da218f1312d1"
  - "TC-e783a222-5755-4f32-aac6-288c2af4c352"
  - "TC-b7fe16e9-59eb-4a01-b592-1b82b3264f42"
  - "TC-a16de2d2-88d7-42af-83b9-bdbfcac01594"
  - "TC-efbbcaa3-fb21-41ac-94a3-b8f8127cd058"
  - "TC-6e804e8e-bd0f-4bfc-b526-23573005050e"
  - "TC-60c61199-5d73-4bc4-9387-87521c61a288"
  - "TC-a3456052-3173-473f-9f7d-f731d3e820e1"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T17:50:00+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:45+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:02+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:43+09:00"
---

# matrix の受け入れテスト

## 確かめること

`tests/matrix.rs` の受け入れテストは、ビルドしたバイナリを fixture の写しで実行し、`matrix` を確かめる。次の test_condition の、`matrix` で
展開する規則を確かめる。

- [matrix は、外していない資産と有効な test_case を対応の有無に依らず決まった一覧に出し、有効な test_condition と risk だけをつないで、決まった並びで --json と text に出す](matrix-lists-active-links-and-unmatched-assets-and-cases.md)
- [テスト資産の一覧の各行は、資産識別子・種別・テスト名のタブ区切りとして読まれ、手順書とテストチャーターの種別がほかの資産と区別される](inventory-line-read-as-id-kind-and-name.md) の、`matrix` での展開と、手順書とテストチャーターの種別がほかの資産と区別されること
- [テスト資産の一覧はすべての出どころを合わせて外した資産を除いた 1 つの一覧になり、同じ資産識別子が 2 か所以上の出どころから出れば失敗になる](inventory-merges-sources-and-fails-on-duplicates.md) の、`matrix` のすべての規則
- [外した資産を除くすべてのテスト資産は resource で自身を指す test_case をちょうど 1 本持ち、matrix の対応表に載る](test-case-and-asset-one-to-one.md) の、対応表に載ること
- [テスト資産の出どころは設定ファイルのあるディレクトリを基点にすべて読まれ、読めない出どころと崩れた行の誤りはすべて出どころを名指して並び、契約を働かせないグラフでは読まれない](test-asset-sources-read-fully-or-all-errors-reported.md) の、`matrix` で、範囲の節に挙げる水準のほか
- [グラフを読むサブコマンドは、コミットした model.yaml を読まず、設定から組み立てたモデルを読む](../config-model/graph-commands-read-model-built-from-config-not-committed-model-yaml.md)
- [生成したモデルが risk の section に許す値は設定の区分の一覧と一致し、一覧に無い section の値を持つ risk は誤りとして報告される](../config-model/section-values-follow-test-categories.md) の、一覧に無い `section` の値で `matrix` が止まること
- [設定ファイルは、--config を省いた実行では作業ディレクトリからだけ読まれ、上のディレクトリは探されない](../foundation/config-read-from-working-directory.md)
- [どのサブコマンドの --json も、exit code 2 でなければ results\[\] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes\[\] を出し、exit code 2 なら results\[\] を空にして誤りをトップレベルの errors\[\] に置く](../foundation/envelope-shape-by-subcommand-kind.md)
- [エンベロープは作業ディレクトリを workingDirectory に出し、読んだ設定ファイルの絶対パスと実際に使った暗黙の入力の値だけを info に記録する](../foundation/implicit-inputs-recorded-in-info.md) の、設定ファイルのパスの規則
- [exit code 2 で終わるときの診断の文は、原因のオプション・環境変数・ファイルのパス・ref を名指す](../foundation/input-error-diagnostic-names-its-cause.md) の、オプションとファイルのパスのクラス
- [どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる](../foundation/subcommand-common-interface.md)
- [既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る](../foundation/text-output-in-english.md)
- [ファイルの読み飛ばしとモデルを読めないことは強さの設定に依らず読み込みの前提として扱われ、sara check の項目の違反は gap・fresh・verify を止め、欠けたグラフのまま検査も書き込みも進まない](../foundation/unreadable-input-stops-processing.md) の、読み飛ばしで止まることと、`sara check` の項目の違反で止まらないこと

fixture は、「`sara check`」の項目の違反が無いグラフと、その test_case が指す資産 1 つを持つ一覧のファイルである。加える item のファイル名の順は、ID の順と逆にする。

| 入力 | 結果 |
|---|---|
| 1 つの資産を 1 本の test_case が指すグラフ | exit code 0 で item が無く、`dryRun` は真、`changes[]` を出さない。`result.info` の 3 つのキーを全文で確かめる |
| test_case の無い資産、2 本が指す資産、外した資産（一覧にあるものと無いもの、test_case が指すものと指さないもの）、一覧に無い資産を指す test_case、パスとしては同じで文字列の違う `resource`、空の文字列の `resource` | 有効な test_case がどれか 1 つの一覧に 1 回ずつ載る。資産は資産識別子の順、test_case は ID の順に並び、外した資産を 2 本が指すときも同じになる。外した資産は理由とともに出る |
| `deprecated` と `draft` の test_case・test_condition・risk。`deprecated` の test_case は、一覧の資産、外した資産、一覧に無い資産を 1 本ずつ指す | `deprecated` はどの一覧にも載らず、それだけが指す資産の `test_cases`、それだけを `covers` する test_case の `test_conditions`、それだけを `mitigates` する test_condition の `risks` は空になる。`draft` は載る |
| test_condition を 3 つ `covers` する test_case と、risk を 3 つ `mitigates` する test_condition。どちらも ID の順と違う順に書く | どちらの先もすべて、ID の順に並ぶ |
| 無い test_condition だけを `covers` する test_case | その test_case の `test_conditions` が空になり、ほかの test_case の対応は変わらない |
| `covers` と `mitigates` を、張り先の側にだけ書いたものと両側に書いたもの | 張る側に書いたときと同じ対応表になる |
| `covers` の先に risk、`mitigates` の先に requirement を加えた item と、`covers` を持つ独自の型の item | 対応表が変わらない |
| `procedure`・`charter`・`acceptance` の種別と、空のテスト名、末尾に CR のあるテスト名、長さ 0 の行 | 種別とテスト名が、書かれたまま、出た順に出る |
| 列の数が 3 でない行（資産識別子も空の行を含む）、資産識別子か種別が空の行（両方が空の行を含む） | exit code 2 で、`E_INPUT` の 1 つの誤りが一覧のファイルと行番号を名指す |
| 別の出どころで種別が食い違う 2 つの行 | exit code 2 で、行ごとの `E_INPUT` の誤りになり、重複の誤りは出ない |
| 失敗するコマンド（0 でない exit code、最後でない段の SIGTERM）、起動できないコマンド、UTF-8 でない出力とファイル、無いファイル、ディレクトリ | exit code 2 で、1 つの誤りが出どころを名指し、コードが原因に合う |
| 失敗するコマンド、崩れた 2 つの行と種別の食い違いのあるファイル、無いファイル | コマンド、ファイルの順にすべての誤りが並び、種別の食い違いは最後になる |
| 同じ一覧を 2 つのコマンド、2 つのファイル、2 回書いた同じファイル、コマンドとファイルから読む設定。1 つの資産は設定で外す | exit code 2 で、外した資産を含む資産ごとの `E_INPUT` の誤りが、2 つの出どころを名指す |
| 2 つのコマンドと 2 つのファイル | 1 つの一覧にまとまり、資産識別子の順に並ぶ |
| 壊れた参照、接続漏れ、空の `stale_after`、ID の重複のどれかを持つグラフ | fixture のグラフと同じ対応表が出る。`gap` は、これらのグラフでは exit code 2 になり、fixture のグラフではならない |
| 同じ ID の test_case・test_condition・risk を 2 つずつ持つグラフ。test_case の片方は `covers` を持たず、もう 1 つの同じ ID の test_case は一覧に無い資産を指す | 同じ ID の文書がすべて `file` の順に載る。どの test_case も同じ `covers` の先を持つ |
| `resource` の無い test_case と、一覧に無い `section` の risk と、呼ばれた跡を残して失敗するコマンド | exit code 2 で、読み飛ばした 2 つのファイルの `E_INPUT` の誤りだけがパスの順に出て、跡が残らない |
| コミットした model.yaml が型を持たず、sara.toml が別のディレクトリを走査する fixture | exit code 0 で、ファイルを作らず書き換えない |
| item も資産も 0 件のグラフと、出どころを 1 つも書かない設定 | exit code 0 で 3 つの一覧が空になり、text 出力は `## assets` の 1 行になる |
| 有効な test_case が 2 本あるグラフと、出どころを 1 つも書かない設定 | どちらの test_case も `test_cases_without_asset` に載り、ほかの 2 つの一覧は空になる |
| 別の設定と崩れた一覧を置いた作業ディレクトリから、相対パスの `--config` で上のディレクトリの設定を指す。同じ所で `--config` を省く | 指した設定の側の一覧とコマンドの入力を読み、`info.configFile` に絶対パスを、`workingDirectory` に作業ディレクトリを記録する。test_case・test_condition・risk の `file` は設定ファイルのディレクトリからの相対パスになる。省けば作業ディレクトリの設定を読む |
| 設定の無いサブディレクトリ、どこにも設定が無い、`--config` が無いファイルを指す | exit code 2、`E_NOTFOUND` で、診断が設定ファイルのパスを名指し、`info` を出さない |
| 設定の無いディレクトリで `--help` か `-h`（`--json` との組と、後ろに引数の誤りがある組を含む） | 使い方だけを標準出力に出して exit code 0 で終わる |
| 知らないオプション、余分な引数、値の無い `--config` | exit code 2 で、診断が原因の引数を名指す。`--json` では `detail.argument` がその引数になる |
| 3 つの一覧のどれにも test_case から risk までつながる行があるグラフ。除外の理由は日本語で書く | 同じグラフの `--json` の `result` と text 出力を全文で確かめる。text は 3 つの節と字下げした行だけを持ち、理由は書かれたまま出る |
| 改行とタブを含む、test_case の `name` と除外の理由 | text 出力に書かれたまま出る |
| 環境変数の言語の設定を `C` と `ja_JP.UTF-8` にした、対応表・読み飛ばし・重複・`--help` の実行。資産識別子・種別・除外の理由は ASCII で書く | exit code と出力と診断が同じで、item の name を除いた部分が ASCII の文字だけになる |

## 範囲

この test_case が確かめるのは `matrix` で確かめられる規則だけである。次のものは範囲の外とする。

- 同じ test_condition の、`check` で展開する規則と、`gap`・`index`・`new`・`fresh`・`verify`・`export` で展開する規則
- 権限の無い一覧のファイル。共通コードは [サブコマンドに共通の部分のモジュールの単体のテスト](../foundation/cli-module-unit-tests.md) が確かめる
- 最後の段がシグナルで終わるコマンド。SIGPIPE の場合は
  [テスト資産の一覧のモジュールの単体のテスト](inventory-module-unit-tests.md) が確かめる
- 最後でない段の SIGPIPE を失敗に数えないこと。
  [識別子のコマンドを実行するモジュールの単体のテスト](../foundation/human-id-module-unit-tests.md) が確かめる
- 不正な区分の一覧を持つ設定で `matrix` が止まること
- モデルを読めないこと。独自の定義の誤りは、設定の検証が先に拒む
- 読み飛ばしの原因のうち、`resource` の欠けと、一覧に無い `section` と `status` のほか
- 環境変数と ref を名指す診断。`matrix` はどちらも入力に取らない

テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
