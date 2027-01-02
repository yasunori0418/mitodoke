---
id: "CASE-f87de8df-f986-4fc8-accb-c174ff567326"
type: test_case
name: "index の受け入れテスト"
description: "index が設定の置き場所の表と区分の一覧から index.md を生成して違うファイルだけを書き、--check で差分と残ったファイルを failed の item にして exit code 1 で終わり、見出しの無い section の値と読み飛ばしで書かずに止まり、コミットした model.yaml を読まず、引数と出力が共通の規則と実行環境の言語に依らない英語に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる"
resource: "tests/index.rs"
status: stable
covers:
  - "TC-901aacf2-a604-42eb-8a91-f8d54817f2fc"
  - "TC-664e7bad-607c-49f6-84a9-6c1172352062"
  - "TC-d01f7b5e-72fb-44e8-90ce-6df39f771d45"
  - "TC-0dd7b0d1-bc0e-4b31-8fc4-f7846eb7137d"
  - "TC-853582fb-2cd3-4583-b516-1fa848b0f971"
  - "TC-50a2acaa-2622-439b-afe1-e0075d8d0f26"
  - "TC-6895a267-2d1b-40d9-870c-cb33e54f1c96"
  - "TC-e783a222-5755-4f32-aac6-288c2af4c352"
  - "TC-b7fe16e9-59eb-4a01-b592-1b82b3264f42"
  - "TC-a16de2d2-88d7-42af-83b9-bdbfcac01594"
  - "TC-efbbcaa3-fb21-41ac-94a3-b8f8127cd058"
  - "TC-029535e9-7355-4191-8257-c97ad07bff5b"
  - "TC-6e804e8e-bd0f-4bfc-b526-23573005050e"
  - "TC-60c61199-5d73-4bc4-9387-87521c61a288"
  - "TC-a3456052-3173-473f-9f7d-f731d3e820e1"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T17:59:16+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:20:59+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:41:56+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:08+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:07+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:45+09:00"
---

# index の受け入れテスト

## 確かめること

`tests/index.rs` の受け入れテストは、ビルドしたバイナリを fixture の写しで実行し、`index` を確かめる。次の test_condition の、
`index` で展開する規則を確かめる。

- [index の見出しと節は型ごとの置き場所の表とテストの区分の一覧から導かれ、節は表の順に、節の中はファイル名順に並ぶ](index-sections-follow-location-and-category-tables.md)
- [index.md の行は name と説明（無ければ本文の最初の段落）と adr の status を出し、角括弧をエスケープし、用語には設定で選んだ言語の名前を添える](index-line-shows-name-description-and-adr-status.md)
- [index.md は deprecated の item を主題の節から外し、末尾の節にまとめる](index-deprecated-items-in-trailing-section.md)
- [index の検査の実行は、生成した結果とコミットされた index.md の差分を該当として報告し、差分が無ければ該当なしで終わる](index-check-detects-diff-from-committed-file.md)
- [index は --check が無いとき、生成した内容と違う index.md だけを書き、同じ内容のファイルを item にしない](index-writes-only-differing-files.md)
- [index は見出しを持たない section の値の item があると、index.md を書かずに exit code 2 で終わる](index-stops-on-section-value-without-heading.md)
- [グラフを読むサブコマンドは、コミットした model.yaml を読まず、設定から組み立てたモデルを読む](../config-model/graph-commands-read-model-built-from-config-not-committed-model-yaml.md)
- [設定ファイルは、--config を省いた実行では作業ディレクトリからだけ読まれ、上のディレクトリは探されない](../foundation/config-read-from-working-directory.md)
- [どのサブコマンドの --json も、exit code 2 でなければ results[] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes[] を出し、exit code 2 なら results[] を空にして誤りをトップレベルの errors[] に置く](../foundation/envelope-shape-by-subcommand-kind.md)
- [エンベロープは作業ディレクトリを workingDirectory に出し、読んだ設定ファイルの絶対パスと実際に使った暗黙の入力の値だけを info に記録する](../foundation/implicit-inputs-recorded-in-info.md) の、設定ファイルの絶対パスを記録し、読めなかった設定ファイルを記録しないこと
- [exit code 2 で終わるときの診断の文は、原因のオプション・環境変数・ファイルのパス・ref を名指す](../foundation/input-error-diagnostic-names-its-cause.md)
- [文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる](../foundation/item-key-and-label.md)
- [どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる](../foundation/subcommand-common-interface.md)
- [既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る](../foundation/text-output-in-english.md)
- [ファイルの読み飛ばしとモデルを読めないことは強さの設定に依らず読み込みの前提として扱われ、sara check の項目の違反は gap・fresh・verify を止め、欠けたグラフのまま検査も書き込みも進まない](../foundation/unreadable-input-stops-processing.md) の、読み飛ばしで `index` と `index --check` が止まること

| 入力 | 結果 |
|---|---|
| 置き場所の表・区分の一覧・`sections`・用語の言語を持つ設定で `index` | 型ごとの置き場所、区分ごとのディレクトリ、`docs/test` の index.md だけを `add` で書いて exit code 0、`dryRun` は偽。置き場所の下の入れ子のディレクトリと走査の根には書かない。item は `file` の `success` で、`label` は設定ファイルのディレクトリからの相対パス |
| コミットした model.yaml が型を持たず、sara.toml が別のディレクトリを走査する fixture で `index` | exit code 0 で、設定にだけある独自の型の item の行を書き、model.yaml と sara.toml を書き換えない |
| `section` を持つ型の item（値の順と違うファイル名、空の節、deprecated、直下でない item） | 節を設定の値の順に並べ、item の無い節を出さず、節の中をファイル名のバイト列の順に並べ、deprecated の item を末尾の節にまとめ、直下でない item を載せない。全文で確かめる |
| adr と用語の item | adr の行に status を添え、用語の行に設定の言語の順で空でない名前を添え、リンク文字列の角括弧をエスケープする。全文で確かめる |
| 区分の item（あり・なし）と `docs/test` | 区分の index.md は item が無くても test_condition と test_case の 2 つの見出しを持ち、`docs/test` の index.md は区分を一覧の順に並べる |
| 1 度書いたあとの `index`、1 つを書き換え 1 つを消したあとの `index` | 2 度目は item が無く `No findings.`。違うファイルだけを `modify`、無いファイルだけを `add` で書き、同じ内容のファイルの更新時刻を変えない |
| 差分の無い `index --check`、差分・無いファイル・型の置き場所と `docs/test` の下のそれぞれで 1 段と 2 段以上深い所に残った index.md がある `index --check --json` | 差分が無ければ exit code 0 で `No findings.`。あれば、どれも `outdated_file` の `failed` の item にして exit code 1、`dryRun` は真、残ったファイルは `changes[]` に並べず、範囲の外の index.md は出さず、ファイルを変えない |
| まだ 1 度も書いていない写しで `index --check --json` | 無いディレクトリを飛ばして、生成の対象のすべてを `add` の変更を持つ `outdated_file` の item にし、exit code 1 で書かない |
| 置き場所の下に、index.md を持つ範囲の外のディレクトリへのシンボリックリンクがある | `index --check` はリンクを降りず、exit code 0 で終わる |
| 失敗した `index --check` の text | `## outdated_file` の見出しとファイルごとの指摘の文、`## changes` の行。全文で確かめる |
| 見出しの無い `section` の値の item（stable と deprecated） | exit code 2 で index.md を 1 本も書かず、診断がファイルのパスと値を名指す。`--json` では `errors[0].code` が `E_INPUT`、`detail.path` がそのファイル。`--check` でも exit code 2 で同じ診断を出す |
| 読み飛ばしになるファイルが 2 つ | `index` も `index --check` も exit code 2 で書かず、2 つの `E_INPUT` の誤りがそれぞれのパスと理由を名指す。`results[]` は空で、`info.configFile` に読んだ設定ファイルを記録する |
| 別の設定を置いた作業ディレクトリから、相対パスの `--config` で上のディレクトリの設定を指す | 置き場所を設定ファイルのディレクトリから読み、`info.configFile` に設定ファイルの絶対パスを記録する |
| 設定が無い、設定の無いサブディレクトリ（上のディレクトリにある）、`--config` が無いファイルを指す | exit code 2、`E_NOTFOUND`、`info` に `configFile` を出さず、書かない |
| 設定ファイルを開けない、設定が不正 | exit code 2 で書かない。開けなければ `E_PERMISSION` で `configFile` を出さず、不正なら `E_INPUT` で `configFile` に設定ファイルを記録する |
| 走査の根がまだ無いプロジェクト | exit code 0 で、型の index.md は題だけ、区分の index.md は 2 つの見出しだけになり、`docs/test` の index.md は区分へのリンクを並べる |
| 設定の無いディレクトリで `--help` か `-h`（`--json` との組、引数の誤りが後ろにある組を含む） | 使い方を標準出力に出して exit code 0 で終わり、エンベロープを出さない |
| 知らないオプション（後ろに `--help` がある組を含む）、余分な引数 | exit code 2 で書かず、診断が原因の引数を名指す。`--json` では `errors[0].code` が `E_INPUT` |
| `LANG`・`LC_ALL`・`LANGUAGE` を `ja_JP.UTF-8` と `de_DE.UTF-8` にした `--check`・`--help`・読み飛ばしの実行 | 出力・診断・exit code が `C` のときと同じで、ASCII の文字だけになる |
| 2 つの item が同じ ID を持つ | exit code 0 で、両方の行を書く |
| 置き場所の直下にある、その置き場所の型でない item | どの index.md にも載せない |
| index.md と同じ名前のディレクトリがあり、既にある index.md を読めない | `index` も `index --check` も exit code 2、`E_IO` で、診断がそのパスを名指し、順が前のファイルも含めて 1 本も書かない |
| 置き場所の下に、`.` で始まる名前の読めないディレクトリがある | `index --check` は exit code 2、`E_PERMISSION` で、診断がそのディレクトリを名指す。`--check` の無い `index` は exit code 0 で終わる |
| 書く順の途中の index.md を書けない | exit code 2、`E_PERMISSION`、診断がそのパスを名指し、それより前に書いたファイルは残り、後のファイルは書かない |

## 範囲

index.md の行と節の組み立ての細部は [index のサブコマンドのモジュールの単体のテスト](index-module-unit-tests.md) が持つ。
テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
