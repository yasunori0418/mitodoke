---
id: "CASE-81f607e0-c3a0-448d-80dc-856b7f189dd1"
type: test_case
name: "new の受け入れテスト"
description: "new が置き場所と型の照合を通った起票だけを、型の ID の書式の ID と選んだ出どころの generated.by とローカルのオフセットの時刻で書いて id: と file: を出し、使えない引数と値を書かずに拒み、コミットした model.yaml を読まず、引数と出力が共通の規則と実行環境の言語に依らない英語に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる"
resource: "tests/new.rs"
status: stable
covers:
  - "TC-3d327cc4-ebf7-45de-8297-23ed7702956d"
  - "TC-a5852368-03a3-48df-aa8b-8b64a36daa8a"
  - "TC-24ab4707-d565-4a31-b886-52af07ae491e"
  - "TC-5edde429-3676-482f-8c8a-e2880ca0a4e5"
  - "TC-758d6dc5-d9ea-4bad-8147-6a2870b50b37"
  - "TC-03c93006-cbd9-4aee-a441-a21d9851f990"
  - "TC-4de3cf88-d7c7-43f7-8a23-bfa4641dc2b2"
  - "TC-9505d7a6-ee68-4dbf-bcb5-907bc6cb6eef"
  - "TC-6895a267-2d1b-40d9-870c-cb33e54f1c96"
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
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-26T01:23:16+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:20:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:41:36+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:52+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:39:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:43+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:38+09:00"
---

# new の受け入れテスト

## 確かめること

`tests/new.rs` の受け入れテストは、ビルドしたバイナリを fixture の写しで実行し、`new` を確かめる。端末からの実行は疑似端末で作り、
識別子のコマンドには、どの実行環境にもある `printf`・`sort`・`head`・`sh` などだけを使う。次の test_condition の、`new` で展開する
規則を確かめる。

- [new は区切りの後のオプションで frontmatter の値と relation を受け取り、型の名前の別の綴りを受け、name を省けば slug を name にして、検査に違反しない frontmatter を書く](new-accepts-arguments-and-field-options.md)
- [new は型ごとの置き場所と合い、置き場所の無い独自の型では走査の範囲の下でほかの置き場所の外にあり、テスト系の item では設定にある区分のディレクトリにあり、description を持つ起票だけを受け付ける](new-accepts-only-matching-location-and-description.md)
- [new は generated.by の出どころを引数、環境変数、端末からの実行に限る人の識別子の順に指定があるかで選び、選んだ出どころから値を得られなければ起票を拒む](new-generated-by-source-precedence.md)
- [new は型の ID の書式に従って採番するか --id の ID を使い、ほかのファイルが持つ ID を拒み、frontmatter の id と同じ ID と書いたファイルのパスを id: と file: の 2 行で出す](new-prints-id-and-file-of-written-item.md)
- [new は使えない slug と既にある出力先を拒み、成功した起票は置き場所と slug から決まるファイルのほかに何も残さない](new-refuses-invalid-slug-and-existing-output.md)
- [new は section を持つ型の section、solution の stale_after、risk の quality_characteristic を省いた起票を拒み、持たない型ではそれらを省ける](new-rejects-missing-section-stale-after-quality-characteristic.md)
- [new は区切りの後の型に無いオプションと使えない値、区切りの前の 2 回の --by を拒み、区切りの前の --json だけで誤りの出し方を決める](new-rejects-unusable-field-options.md)
- [generated.by は空の値と二重引用符・バックスラッシュ・改行を含む値だけを、new の入力と check の既存の item で同じく拒む](generated-by-rejects-only-empty-quote-backslash-newline.md) の、`new` の入力の経路
- [グラフを読むサブコマンドは、コミットした model.yaml を読まず、設定から組み立てたモデルを読む](../config-model/graph-commands-read-model-built-from-config-not-committed-model-yaml.md)
- [設定ファイルは、--config を省いた実行では作業ディレクトリからだけ読まれ、上のディレクトリは探されない](../foundation/config-read-from-working-directory.md)
- [どのサブコマンドの --json も、exit code 2 でなければ results[] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes[] を出し、exit code 2 なら results[] を空にして誤りをトップレベルの errors[] に置く](../foundation/envelope-shape-by-subcommand-kind.md)
- [人の確認と human: の generated.by は、標準入力と標準出力の両方が端末である実行でだけ書かれる](../foundation/human-record-only-from-terminal.md)
- [エンベロープは作業ディレクトリを workingDirectory に出し、読んだ設定ファイルの絶対パスと実際に使った暗黙の入力の値だけを info に記録する](../foundation/implicit-inputs-recorded-in-info.md)
- [exit code 2 で終わるときの診断の文は、原因のオプション・環境変数・ファイルのパス・ref を名指す](../foundation/input-error-diagnostic-names-its-cause.md)
- [文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる](../foundation/item-key-and-label.md)
- [どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる](../foundation/subcommand-common-interface.md)
- [既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る](../foundation/text-output-in-english.md)
- [new と verify は、実行した環境のローカルの UTC オフセットを付けた秒までの同じ形で時刻を書く](../foundation/timestamp-written-in-local-offset.md)
- [ファイルの読み飛ばしとモデルを読めないことは強さの設定に依らず読み込みの前提として扱われ、sara check の項目の違反は gap・fresh・verify を止め、欠けたグラフのまま検査も書き込みも進まない](../foundation/unreadable-input-stops-processing.md) の、読み飛ばしで `new` が書かずに止まること

| 入力 | 結果 |
|---|---|
| 区切りの後のオプションで値を渡した起票 | 型の ID の書式の ID を採番し、`id:` と `file:` の 2 行をこの順に出し、frontmatter の欄を決まった順に、`type` のほかの値を二重引用符で囲んで書き、本文を name の H1 だけにする。全文で確かめる |
| `--name` の有無、`--opt value` と `--opt=value` の綴り | name を省けば slug を name にし、どちらの綴りも同じ値を書く |
| 組み込みのすべての型（adr を含む）と、連番の書式の独自の型 | UUID の書式の型は `<接頭辞>-<UUIDv4>` を採番する。連番の書式の型は、item が無ければ 001 から、001 と 007 があれば 008、同じ 007 が 2 つあっても 008 にする |
| `--json` の起票 | `command` が `new`、`dryRun` が偽、item は 1 つの `file` の `success` で `label` が書いたファイルの相対パス、`changes[]` に `add` が並び、`info` に設定ファイルの絶対パスを記録する。`results[]` は `subject.name` が `documents` の 1 つの要素だけになる |
| 置き場所の綴りと、置き場所と description の有無 | `./docs//requirements/` を畳んで `docs/requirements` と同じに受け、ディレクトリを作って畳んだ形を `file:` に出す。ほかの型の置き場所、置き場所の下、大文字の違い、`..` を含むパス、絶対パス、`.`、description の無い起票、`docs/test/<区分>` の形でないか区分が設定に無いテスト系の起票を拒み、ディレクトリを作らない |
| 走査の根がまだ無いプロジェクトでの最初の起票 | 置き場所のディレクトリを作って起票し、設定ファイルと書いたファイルのほかに何も残さない |
| 置き場所を設定に持たない独自の型 | 走査の根の下で、ほかの型の置き場所と `docs/test` の外に起票し、根の外・ほかの型の置き場所とその下・`docs/test` の下を拒む |
| 型の名前の綴り | 型の id、ハイフンの綴り、小文字の接頭辞で起票して `type:` に型の id を書き、誤りの文は型の id を名指す。大文字・ほかの綴り・無い名前を拒む |
| リストのフィールドと relation | 値を 1 つ以上受け、繰り返しを足し、ブロックの列で書く。先の無い ID も書く。必須で仮の値の無いリストを省いた起票を拒む |
| `--id` | 指定した ID を書く。ID の形でない値、いま書いた ID、既存の item とほかの型の item が持つ ID を拒み、ディレクトリを残さない |
| テンプレートの構文と二重引用符・バックスラッシュを含む値 | 書いた字のまま frontmatter と見出しに書き、YAML として読み戻すと同じ値になる。relation の値は ID の形でなければ拒む |
| slug のクラスと既にある出力先 | 末尾のハイフンと `index` で始まる slug を受け、作業ディレクトリの全体で、書いたファイルと作ったディレクトリのほかに何も増えない。空・空白・`/`・英大文字・下線・ドット・`index` を拒み、既にあるファイルを変えずに拒む。ハイフンで始まる slug は引数の読み取りで拒む（下の区切りの前の行） |
| section・stale_after・quality_characteristic と、仮の値の無い独自の必須のフィールドを省いた起票 | その欄を必須にする型では拒み、持たない型では受け付ける |
| 区切りの後の型に無いオプション、予約したキー（`--type`・`--generated`・`--verified`・`--json`・`--help`・`--by`・`--config`）、値が 1 つのオプションと `--id` の 2 回の指定、値の欠け、長さ 0 の値と要素、ID の形でない relation の値、改行・制御文字・U+2028・U+FEFF を含む値、選択肢に無い値、時刻でない値、オプションでない語 | 起票を拒み、診断がオプションと理由を名指し、ディレクトリを作らない。`--json` では `E_PRECONDITION` |
| 区切りの前の引数の誤り（位置引数の欠けと余り、知らないオプション、区切りの無いオプション、ハイフンで始まる slug、値の無い `--by`、2 回の `--by`） | exit code 2 の `E_INPUT` で、診断が原因を示し、`--json` では `results[]` が空になり、何も書かない。区切りの後にだけある `--json` ではエンベロープを出さず、text の診断を出す。`--json` の位置引数の欠けでは `errors[0].detail.argument` が欠けた引数の名前（`location`）に、位置引数の余りでは受け取れなかった側の引数の名前（`options`）になる |
| `--by` と `MITODOKE_GENERATED_BY` の有無と空の値 | `--by` を環境変数より先に、環境変数を人の識別子より先に、指定があるかで選ぶ。選んだ出どころの値が空なら拒む。使った環境変数の値だけを `info.generatedByEnv` に記録する |
| UTF-8 でない `--by` と、端末からの実行での UTF-8 でない `MITODOKE_GENERATED_BY` | `--by` は引数の誤り（`E_INPUT`）で、`--json` では `errors[0].detail.argument` が `by` になる。環境変数は `E_PRECONDITION` で拒む。次の出どころの値を使わず、何も書かない |
| `--by` の値の種類 | 空の値と二重引用符・バックスラッシュ・LF・CR を含む値だけを拒む。`human:` の値・スラッシュ・空白・空白だけ・日本語の値はそのまま書き、タブと U+0001 は escape して書く |
| 型と `--by` の値を変えて起票した 7 つの item（組み込みの型 5 つと独自の型 2 つ）を、同じ写しで `check` に読ませた実行 | 起票した item は、どれも `malformed_frontmatter`・`invalid_okf_key`・`okf_constraint_violation` の違反にならない。`generated` を持たない既存の item だけが `okf_constraint_violation` になる |
| 端末でない実行、標準入力か標準出力の片方だけが端末の実行（判定を外す環境変数を置いても） | `--by` も環境変数も無ければ拒み、何も書かない |
| 端末からの実行で `--by` も環境変数も無い起票 | 設定の識別子のコマンドの出力から `human:<id>` を書き、`info.humanId` に記録する。環境変数があれば環境変数を選び、識別子を取らない |
| 識別子のコマンドの出力を拒む場合、コマンドが失敗する場合、設定にコマンドが無い場合 | 何も書かず exit code 2 で、出力の誤りとコマンドが無いことは `E_PRECONDITION`、起動の誤りと失敗は `E_IO`。`info.humanId` を記録しない |
| 識別子のコマンドの段 | 段をつないで作業ディレクトリで実行する |
| `TZ` の違う実行 | `generated.at` を実行した環境のローカルの UTC オフセットを付けた秒までの形で書く |
| 別の作業ディレクトリから `--config` | 置き場所を設定ファイルのディレクトリから読み、作業ディレクトリに何も書かない。item の `label` は設定ファイルのディレクトリからの相対パスになる。設定ファイルの無い作業ディレクトリで `--config` を省くか、`--config` が無いファイルを指せば、`E_NOTFOUND` で `info` を出さない |
| 作業ディレクトリと上のディレクトリの両方に設定ファイルがある実行 | `--config` を省けば作業ディレクトリのものを、`--config` で上のディレクトリのものを指せば指したものを読み、読んだ設定ファイルのディレクトリの下に起票する |
| 設定ファイルの無いサブディレクトリから `--config` を省いた実行 | 上のディレクトリの設定ファイルを探さず、exit code 2 の `E_NOTFOUND` で `info` を出さず、何も書かない |
| 設定と食い違うコミットした model.yaml と、読み飛ばしになるファイル | コミットした model.yaml を読まずに設定から組み立てたモデルで起票し、model.yaml と sara.toml を変えない。読み飛ばしがあれば exit code 2 の `E_INPUT` で、`detail.path` がそのファイル、何も書かない |
| item のファイルを書く途中の失敗（ファイルサイズの上限で起こす） | exit code 2 の `E_IO` で、文が書けなかったファイルのパスを名指す。書きかけのファイルを消さずに残す |
| `new --help` と `LANG`・`LC_ALL` を変えた実行 | 使い方が `<location>` と `--by` を含み、言語に依らず同じ英語の出力と診断になる。使い方の出力は「…」のほかは ASCII の文字だけになる |
| 設定ファイルも必須の引数も無い `--help` と `-h`、`--json` との組、引数の誤りとの前後 | `--help` が先なら `--json` があっても使い方だけを出して exit code 0、引数の誤りが先なら exit code 2 の `E_INPUT` |

## 範囲

引数と値の検査の細部と、雛形への埋め込みは [new のサブコマンドのモジュールの単体のテスト](new-module-unit-tests.md) が持つ。
識別子のコマンドの出力のクラスは [識別子のコマンドを実行するモジュールの単体のテスト](../foundation/human-id-module-unit-tests.md) が持つ。
`check` の経路で既存の item の `generated.by` を拒むことは、[check の受け入れテスト](../inspection/check-acceptance-tests.md) が確かめる。
テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
