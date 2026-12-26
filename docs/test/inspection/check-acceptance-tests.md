---
id: "CASE-c0d588d0-53b5-4ef7-b537-9a270d17d405"
type: test_case
name: "check の受け入れテスト"
description: "check が構造の契約の違反を失敗、つながりの欠けを報告の item にし、契約ごとの強さの設定に従い、読み飛ばしか検証の前段の違反があるグラフで働かせなかった契約を記録し、直す文書かファイルを契約の順と key の順に並べ、引数と出力が共通の規則と実行環境の言語に依らない英語に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる"
resource: "tests/check.rs"
status: stable
covers:
  - "TC-c04af9e4-8f4f-49b9-bd2c-8262b1ced746"
  - "TC-4b172d22-ab28-4310-8132-e794eaac2dd3"
  - "TC-1d2ae2b0-0c1a-4bc1-8d9b-206b713acf84"
  - "TC-cbf9412d-3ca8-4523-b696-bed20fe1ed22"
  - "TC-e783a222-5755-4f32-aac6-288c2af4c352"
  - "TC-b7fe16e9-59eb-4a01-b592-1b82b3264f42"
  - "TC-d6c541e3-cdb3-407b-8010-0f2e25a5a963"
  - "TC-efbbcaa3-fb21-41ac-94a3-b8f8127cd058"
  - "TC-029535e9-7355-4191-8257-c97ad07bff5b"
  - "TC-6e804e8e-bd0f-4bfc-b526-23573005050e"
  - "TC-60c61199-5d73-4bc4-9387-87521c61a288"
  - "TC-a3456052-3173-473f-9f7d-f731d3e820e1"
  - "TC-b4b40a2a-0405-4aa4-8cb1-0ccbcf479670"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-26T01:00:07+09:00"
---

# check の受け入れテスト

## 確かめること

`tests/check.rs` の受け入れテストは、ビルドしたバイナリを fixture の写しで実行し、`check` を確かめる。次の test_condition の、`check` で
展開する規則のうち、「`sara check`」の項目の 8 つの契約、frontmatter の 4 つの契約（`malformed_frontmatter`・
`undeclared_frontmatter_key`・`invalid_okf_key`・`okf_constraint_violation`）、item 単体の 3 つの契約（`misplaced_id`・
`mismatched_risk_level`・`misplaced_item`）、辺の 2 つの契約（`supersedes_non_deprecated_adr`・
`test_case_without_covers_or_follows`）、対の JSON の契約（`inconsistent_test_design_json`）、`index.md` の差分、つながりの欠けの 8 つの契約で確かめられるものを確かめる。

- [check は指摘ごとに、その検査の強さの設定か既定の強さで失敗か報告かを決め、単体の gap と fresh は該当をすべて失敗にする](check-applies-strength-per-inspection.md) の、`check` が既定の強さと設定の強さに従うことと、`gap`・`index --check`・`model --check` が強さの設定に従わないこと
- [check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない](check-fails-each-structural-contract-violation.md) の、「`sara check`」の項目と `index.md` の差分のクラス、frontmatter の 4 つの契約と item 単体の 3 つの契約と辺の 2 つの契約の代表のクラス 1 つずつ、テスト設計の対の JSON の 5 つの違反と揃った対のクラス、UUIDv7 と連番の ID の形・`item_ref` のフィールド・置き場所を設定に持たない独自の型のクラスと、読めない `index.md` と対の JSON
- [check は、読み飛ばしたファイルか検証の前段の違反があるグラフで item 1 つで判定できる契約だけを働かせ、働かせなかった契約の名前を結果に記録する](check-runs-single-item-contracts-on-partial-graph.md) の、item 1 つで判定できる 7 つの契約の指摘が出ること、働かせない契約の指摘が出ないことと、その名前の記録
- [check の item は、直す文書か、文書に結べない指摘のファイルを対象にし、契約の順と key の順に並ぶ](check-items-target-document-to-fix-in-contract-order.md)
- [設定ファイルは、--config を省いた実行では作業ディレクトリからだけ読まれ、上のディレクトリは探されない](../foundation/config-read-from-working-directory.md)
- [どのサブコマンドの --json も、exit code 2 でなければ results[] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes[] を出し、exit code 2 なら results[] を空にして誤りをトップレベルの errors[] に置く](../foundation/envelope-shape-by-subcommand-kind.md)
- [指摘のコードの接頭辞、item の status、指摘の置き場所は、その指摘が exit code を 0 でなくするかで揃って決まり、契約名は強さに依らず同じになる](../foundation/finding-code-and-status-follow-strength.md) の、失敗の指摘だけの組、報告の指摘だけの組、成り立った組と、強さだけを変えた実行の比較
- [exit code 2 で終わるときの診断の文は、原因のオプション・環境変数・ファイルのパス・ref を名指す](../foundation/input-error-diagnostic-names-its-cause.md) の、オプションとファイルのパスのクラス
- [文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる](../foundation/item-key-and-label.md) の、文書、読み飛ばしたファイル、ID が重複したファイル、`index.md`、test_condition の無い対の JSON、品質特性の item
- [どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる](../foundation/subcommand-common-interface.md)
- [既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る](../foundation/text-output-in-english.md)
- [ファイルの読み飛ばしとモデルを読めないことは強さの設定に依らず読み込みの前提として扱われ、sara check の項目の違反は gap・fresh・verify を止め、欠けたグラフのまま検査も書き込みも進まない](../foundation/unreadable-input-stops-processing.md) の、読み飛ばしで `check` が強さの設定に依らず失敗することと、「`sara check`」の項目の違反を `check` が item で報告し、報告に下げても `gap` が止まること
- [時刻の読み取りは UTC オフセット付きの ISO 8601 を小数の秒と Z も含めて受け付け、現在時刻より先の generated.at と verified\[\].at を違反にする](../foundation/timestamp-accepted-formats.md) の、`generated.at` と `verified` の `at` が現在時刻と同じクラスと、`generated.at` が現在時刻より前と先のクラス

fixture は、どの契約の違反も無いグラフである。各テストは、その写しの item を書き換えるか、item を足して違反を作る。足す item の
ファイル名の順は、ID の順と逆にする。

| 入力 | 結果 |
|---|---|
| 違反の無いグラフ | exit code 0 で item が無く、`dryRun` は真、`changes[]` を出さない。`result.info` は `generated_update_check_skipped` だけを持ち、text 出力は `No findings.` と `generated_update_check_skipped: true` の 2 行になる |
| 前段の 2 つを除く 25 の契約の違反をすべて持つグラフ | exit code 1 で、25 の契約の item が契約の順に並ぶ。構造の契約は `failed` の item の `error` に `E_MITODOKE_` のコードで、つながりの欠けは `success` の item の `warnings` に `W_MITODOKE_` のコードで出る。`E_PRECONDITION` は出ず、`gap` の情報の一覧と到達率も出ない |
| つながりの欠けの 8 つのそれぞれに 1 つだけ反するグラフ | exit code 0 で、その契約の `success` の item が 1 つだけ出る |
| 25 の契約の違反を持つグラフと、前段の 2 つの違反を持つグラフで、契約 1 つだけの強さを既定と逆にした設定 | その契約の item だけの `status` が変わり、`kind` と `label` と並びは変わらない |
| 27 の契約をすべて報告にした設定 | `check` は exit code 0 で終わり、すべての item が `success` になる。同じ設定で、`gap` は「`sara check`」の項目の違反で exit code 2、つながりの欠けだけのグラフで exit code 1、`index --check` と `model --check` は差分で exit code 1 のままになる |
| 知らない名前か、`unreadable_file` の強さを書いた設定 | どちらも exit code 2 で `results[]` が空になり、`E_INPUT` の誤りが設定ファイルのパスとその名前を名指す |
| 25 の契約の違反と ID の重複を持つグラフの、2 つのファイルを読めなくしたもの（必須の `level` の欠け、一覧に無い `status`）。強さは既定と、すべて報告 | どちらの強さでも exit code 1 で、読み飛ばした 2 つのファイルの `failed` の item がパスの順に出て、続けて item 1 つで判定できる 7 つの契約の item だけが設定の強さで出る。文は `cannot be read: ` で始まり、理由を持つ。`contracts_not_run` は、その 7 つを除く 20 の名前を item の並びの順に持ち、text 出力の行も同じ名前を並べる |
| 25 の契約の違反を持つグラフに、ID の重複（同じ ID の 2 つの risk が別々の requirement を覆う）か、空の `stale_after` のどちらかを加えたもの。前段の契約の強さと item 1 つで判定できる 7 つの契約の強さは、片方だけが失敗と、両方が報告 | 前段の契約と item 1 つで判定できる 7 つの契約の item だけが出て、`contracts_not_run` は、text 出力の行でも、残りの 18 の名前になる。exit code は、どちらかが失敗なら 1、両方が報告なら 0 になる |
| 壊れた参照、不正な relation、両側に書いた辺、書式に合わない ID | 壊れた参照と不正な relation は relation を張る側の文書、両側に書いた辺は逆向きの名前で書いた側の文書、書式に合わない ID はその文書の item が 1 つだけ出る |
| 無い requirement 2 つを、文の順と逆の順で指す文書 | 1 つの item にまとまり、文が張る側の ID と先の ID を持ち、文の順に `error` と `error.detail.additional` に並ぶ |
| 3 つの requirement の循環 | 3 つの文書の item が ID の順に 1 つずつ出る |
| 1 つの契約の違反を 2 つ以上持つグラフ（2 つの接続漏れ、2 つの `index.md` の差分、3 つの品質特性） | 接続漏れは ID の順、`index.md` はパスの順、品質特性はモデルの enum の順に並ぶ |
| 同じ ID の 2 つの solution の、両方か片方の `stale_after` が空のグラフ | ID の重複と必須の値の欠けが、どちらもファイルごとの item になる。片方だけが空なら、必須の値の欠けはそのファイルだけに出る |
| `stale_after` が空の solution 1 つ | その文書の item が出て、`label` は文書の name、`info.file` は相対パスになる |
| 文字列でない `risk_exempt`、宣言の無いキー、現在時刻より先の `generated.at`、空の `generated.by` のどれか 1 つを持つ requirement | その契約の `failed` の item が 1 つだけ出て、決めた文を持つ |
| H1 にフル ID を持つ requirement、導出表と合わない `level` を持つ risk、置き場所の下のサブディレクトリにある requirement を 1 つずつ持つグラフ | 3 つの契約の `failed` の item が契約の順に 1 つずつ出て、決めた文と、直す文書の相対パスを持つ |
| `deprecated` でない ADR に、別の ADR を先にした `superseded_by` を書いたものと、`follows` の無い test_case を持つグラフ。それを、古い ADR を `deprecated` にし、test_case に `follows` を足して直し、`covers` か `follows` の片方を `is_covered_by` か `is_followed_by` で反対の側にだけ書いた test_case を 1 つずつ足したもの | 2 つの契約の `failed` の item が契約の順に 1 つずつ出て、決めた文と、直す文書の相対パスを持つ。`supersedes` の違反は、張る側の新しい ADR に出る。直したグラフは exit code 0 で item が無い |
| `technique` が同じ test_condition と JSON の組。区分のディレクトリの下の、test_condition の無いサブディレクトリにも JSON を置く | exit code 0 で item が無い |
| 上の組を、区分のディレクトリの直下でないサブディレクトリへ移したもの | test_condition の `misplaced_item` だけが出る |
| `technique` を持ち JSON の無い test_condition、`technique` を持たない test_condition と JSON の組、`technique` の違う組、JSON として読めないファイルとの組、`when` の中に同じキーが 2 回ある JSON との組、`technique` も違い同じキーも 2 回ある組 | どれも test_condition の `failed` の item が 1 つだけ出て、決めた文を持つ。JSON として読めなければ `technique` を比べず、2 つの違反に当たる組では両方の文が並ぶ |
| test_condition の無い、正しい JSON と空のファイル | JSON のファイルごとの `failed` の item がパスの順に出て、`info` を持たない。空のファイルは JSON として読めない違反だけになる |
| 対の JSON の場所にディレクトリがあり、読めない。それに、読み飛ばすファイルを 1 つ加えたもの | exit code 2 で `results[]` が空になり、`E_IO` の診断がそのパスを名指す。読み飛ばしがあれば対の JSON を読まず、読み飛ばしの item だけを出して exit code 1 で終わる |
| 置き場所を設定に持たない独自の型 2 つの item を、どの置き場所でもないディレクトリに置いたグラフ。UUIDv7 の ID を持つ item と、連番の ID を持ち、`item_ref` とそのリストのフィールドにフル ID を書き、本文に連番の ID を書いた item | exit code 0 で item が無い |
| 上のグラフの、UUIDv7 の ID を持つ item の本文に自身のフル ID と省略形を書き、連番の ID を持つ item を requirement の置き場所の下に移したもの | 前の item に `misplaced_id` が出て、文がフル ID、省略形の順に並ぶ。後の item に `misplaced_item` が出る |
| 実行を始めた時刻と同じ秒の `generated.at` と `verified` の `at` | exit code 0 で item が無い |
| 同じ ID の 2 つの requirement の、片方だけが宣言の無いキーを持つグラフ | ID の重複がファイルごとに、宣言の無いキーがそのキーを持つファイルだけに出る |
| 無い `index.md`、内容の違う `index.md`、生成の対象に無い `index.md` | `failed` の item がパスの順に並び、文が `does not exist`・`differs from the generated content`・`is not a generated file` になる |
| `index.md` の場所にディレクトリがあり、読めない | exit code 2 で `results[]` が空になり、`E_IO` の診断がそのパスを名指す |
| コミットした model.yaml が型を持たず、sara.toml が別のディレクトリを走査する fixture で、exit code が 0 と 1 になる実行 | 独自の型の item を読み、その壊れた参照を報告する。どちらの実行も、ファイルを作らず書き換えない |
| item が 0 件のグラフ | exit code 0 で、対象外に宣言していない品質特性 1 つの報告だけが出る |
| 別の設定を置いた作業ディレクトリから、相対パスの `--config` で上のディレクトリの設定を指す。同じ所で `--config` を省く | 指した設定を読み、`info.configFile` に絶対パスを記録する。item のパスは設定ファイルのディレクトリからの相対パスになる。省けば作業ディレクトリの設定を読む |
| 設定の無いサブディレクトリ（上のディレクトリにある）、どこにも設定が無い、`--config` が無いファイルを指す | exit code 2、`E_NOTFOUND` で、診断が設定ファイルのパスを名指し、`info` を出さない |
| 設定の無いディレクトリで `--help` か `-h`（`--json` との組と、後ろに引数の誤りがある組を含む） | 使い方だけを標準出力に出して exit code 0 で終わり、エンベロープを出さない |
| 知らないオプション（後ろに `--help` がある組を含む）、余分な引数、値の無い `--config` | exit code 2 で、診断が原因の引数を名指す。`--json` では `E_INPUT` で、`detail.argument` がその引数になる |
| 環境変数の言語の設定を `C` と `ja_JP.UTF-8` にした、違反あり・違反なし・読み飛ばし・不正な設定・`--help` の実行 | exit code と出力と診断が、sara-core が ID の順を決めない循環の行を除いて同じで、item の name を除いた部分が ASCII の文字だけになる |

## 範囲

この test_case が確かめるのは、`check` が今持つ 27 の契約だけである。同じ test_condition の次の水準は確かめていない。

- 構造の契約の、違反でないと定めた形のクラスのうち、独自の型の ID の形・`item_ref` のフィールド・置き場所と、対の JSON のクラスのほか
- 現在時刻と完全に同じ時刻と、その直後の時刻の境界。バイナリは実際の時計で動くので、同じ秒の時刻だけを確かめる
- 時刻の書式のクラスのうち、UTC オフセット付きで秒までの形と、`stale_after` の受け付けない書式の代表 1 つのほか
- test_case とテスト資産の 1:1 と、テスト資産の重複のクラス
- 見直しの義務の強さ、単体の `fresh` が強さの設定に従わないこと、`verify` が「`sara check`」の項目の違反で止まること
- 1 つの組が失敗と報告の両方の指摘を持つ規則。強さは契約名ごとに 1 つなので、`check` では起きない
- 必須の値の欠けの指摘で、文書を 1 つに絞れないときの item。走査の根が 1 つなので、`check` では起きない
- モデルを読めないこと。独自の定義の誤りは、設定の検証が先に拒む
- 読み飛ばしの原因のうち、`level` の欠けと一覧に無い `status` のほか
- 環境変数と ref を名指す診断。`check` はどちらも入力に取らない

frontmatter の 4 つの契約の違反の種類ごとの判定と、現在時刻との境界は
[frontmatter の契約のモジュールの単体のテスト](frontmatter-contract-module-unit-tests.md) が、item 単体の 3 つの契約の違反の種類ごとの判定は
[item 単体の契約のモジュールの単体のテスト](item-contract-module-unit-tests.md) が、辺の 2 つの契約の違反にする形としない形の判定は
[辺の契約のモジュールの単体のテスト](link-contract-module-unit-tests.md) が、対の JSON の違反の判定と、受け付けない形は
[対の JSON の契約のモジュールの単体のテスト](test-design-contract-module-unit-tests.md) と
[対の JSON を読むモジュールの単体のテスト](test-design-module-unit-tests.md) が、つながりの欠けの該当の条件の細部は
[つながりの欠けの契約のモジュールの単体のテスト](connection-contract-module-unit-tests.md) が、`index.md` の内容は `index` の受け入れテストが持つ。
テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
