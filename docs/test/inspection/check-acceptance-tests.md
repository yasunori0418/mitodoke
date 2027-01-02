---
id: "CASE-c0d588d0-53b5-4ef7-b537-9a270d17d405"
type: test_case
name: "check の受け入れテスト"
description: "check が構造の契約の違反を失敗、つながりの欠けと見直しの義務を報告の item にし、契約ごとの強さの設定に従い、読み飛ばしか検証の前段の違反があるグラフで働かせなかった契約と、基準のリビジョンが無くて検査しなかった更新漏れを記録し、直す文書かファイルを契約の順と key の順に並べ、引数と出力が共通の規則と実行環境の言語に依らない英語に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる"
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
  - "TC-9ec20376-149c-4ac0-84c0-3c9ed7b89b33"
  - "TC-6acf986f-f330-4f53-afa9-f1ee59236733"
  - "TC-f1d6277c-72ad-4437-827e-da218f1312d1"
  - "TC-8aa386b1-50a6-4278-bda5-82f3f5c9d8c8"
  - "TC-9505d7a6-ee68-4dbf-bcb5-907bc6cb6eef"
  - "TC-852964a2-e380-4711-a59b-243efb27b14f"
  - "TC-242354a0-54fb-4454-8185-2939e16caa6f"
  - "TC-4351a998-cde9-4e14-b09b-e8745b4bf78b"
  - "TC-d9c1e287-0c25-4e74-9bcb-539287790ff2"
  - "TC-4f89961d-6b72-4b95-b1bc-f9a97ca840f6"
  - "TC-5c1b3586-aa5e-4098-bae4-62e7bc9f8515"
  - "TC-0bbb7fca-72eb-4e4b-9f4c-a1f7117c5868"
  - "TC-f869882c-08d9-49f9-a842-8b2161bf6d81"
  - "TC-888bce98-ad23-4b7b-9509-bef05821c91e"
  - "TC-53f4ffa6-7145-4e1d-ab39-a6773c68f606"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T21:30:26+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:57+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:41+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:59+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:41+09:00"
---

# check の受け入れテスト

## 確かめること

`tests/check.rs` の受け入れテストは、ビルドしたバイナリを fixture の写しで実行し、`check` を確かめる。次の test_condition の、`check` で
展開する規則のうち、「`sara check`」の項目の 8 つの契約、frontmatter の 4 つの契約（`malformed_frontmatter`・
`undeclared_frontmatter_key`・`invalid_okf_key`・`okf_constraint_violation`）、item 単体の 3 つの契約（`misplaced_id`・
`mismatched_risk_level`・`misplaced_item`）、辺の 2 つの契約（`supersedes_non_deprecated_adr`・
`test_case_without_covers_or_follows`）、対の JSON の契約（`inconsistent_test_design_json`）、テスト資産の 2 つの契約（`test_asset_not_one_to_one`・
`duplicate_test_asset`）、`index.md` の差分、つながりの欠けの 8 つの契約、見直しの義務の 6 つの契約（`stale_item`・`generated_not_updated`・
`unverified_high_risk`・`unverified_validation`・`expired_item`・`stale_after_beyond_interval`）で確かめられるものを確かめる。

- [check は指摘ごとに、その検査の強さの設定か既定の強さで失敗か報告かを決め、単体の gap と fresh は該当をすべて失敗にする](check-applies-strength-per-inspection.md) の、`check` が既定の強さと設定の強さに従うことと、`gap`・`fresh`・`index --check`・`model --check` が強さの設定に従わないこと
- [check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない](check-fails-each-structural-contract-violation.md) の、「`sara check`」の項目と `index.md` の差分のクラス、frontmatter の 4 つの契約と item 単体の 3 つの契約と辺の 2 つの契約とテスト資産の 2 つの契約の代表のクラス 1 つずつ、テスト設計の対の JSON の 5 つの違反と揃った対のクラス、UUIDv7 と連番の ID の形・`item_ref` のフィールド・置き場所を設定に持たない独自の型のクラスと、読めない `index.md` と対の JSON
- [check は、読み飛ばしたファイルか検証の前段の違反があるグラフで item 1 つで判定できる契約だけを働かせ、働かせなかった契約の名前を結果に記録する](check-runs-single-item-contracts-on-partial-graph.md) の、item 1 つで判定できる 11 の契約（構造の契約の 7 つと見直しの義務の 4 つ）の指摘が出ること、働かせない契約の指摘が出ないことと、その名前の記録
- [check の item は、直す文書か、文書に結べない指摘のファイルを対象にし、契約の順と key の順に並ぶ](check-items-target-document-to-fix-in-contract-order.md) の、範囲の節に挙げる水準のほか
- [設定ファイルは、--config を省いた実行では作業ディレクトリからだけ読まれ、上のディレクトリは探されない](../foundation/config-read-from-working-directory.md)
- [どのサブコマンドの --json も、exit code 2 でなければ results[] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes[] を出し、exit code 2 なら results[] を空にして誤りをトップレベルの errors[] に置く](../foundation/envelope-shape-by-subcommand-kind.md)
- [指摘のコードの接頭辞、item の status、指摘の置き場所は、その指摘が exit code を 0 でなくするかで揃って決まり、契約名は強さに依らず同じになる](../foundation/finding-code-and-status-follow-strength.md) の、失敗の指摘だけの組、報告の指摘だけの組、成り立った組と、強さだけを変えた実行の比較
- [exit code 2 で終わるときの診断の文は、原因のオプション・環境変数・ファイルのパス・ref を名指す](../foundation/input-error-diagnostic-names-its-cause.md) の、オプションとファイルのパスと ref のクラス
- [文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる](../foundation/item-key-and-label.md) の、文書、読み飛ばしたファイル、ID が重複したファイル、`index.md`、test_condition の無い対の JSON、品質特性、テスト資産の item
- [どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる](../foundation/subcommand-common-interface.md)
- [既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る](../foundation/text-output-in-english.md)
- [ファイルの読み飛ばしとモデルを読めないことは強さの設定に依らず読み込みの前提として扱われ、sara check の項目の違反は gap・fresh・verify を止め、欠けたグラフのまま検査も書き込みも進まない](../foundation/unreadable-input-stops-processing.md) の、読み飛ばしで `check` が強さの設定に依らず失敗することと、「`sara check`」の項目の違反を `check` が item で報告し、報告に下げても `gap` が止まること
- [時刻の読み取りは UTC オフセット付きの ISO 8601 を小数の秒と Z も含めて受け付け、現在時刻より先の generated.at と verified\[\].at を違反にする](../foundation/timestamp-accepted-formats.md) の、`generated.at` と `verified` の `at` が現在時刻と同じクラスと、`generated.at` が現在時刻より前と先のクラス
- [組み込みの名前を条件に持つ契約は組み込みの型の item だけに働き、型と置き場所の一致を含むそれ以外の契約は独自の型の item にも働く](../config-model/contract-scope-for-custom-types.md) の、範囲の節に挙げる水準のほか
- [check は構造の契約を、status が deprecated の item にも有効な item と同じく働かせる](structural-contracts-apply-to-deprecated-items.md) の、`index.md` の差分とテスト資産の 2 つの契約を除く構造の契約 18 個の代表の違反
- [生成したモデルが risk の section に許す値は設定の区分の一覧と一致し、一覧に無い section の値を持つ risk は誤りとして報告される](../config-model/section-values-follow-test-categories.md) の、`check` で読む規則と、`gap` が読み飛ばしで止まること
- [check と fresh は git と設定のコマンドを文書の数に依らない回数だけ呼び、検査の時間は item の数にほぼ比例して伸びる](inspection-time-scales-linearly-with-graph.md) の、`check` と `check --base` が git と設定の列挙のコマンドを呼ぶ回数と、人が見る所要時間の記録
- [テスト資産の一覧の各行は、資産識別子・種別・テスト名のタブ区切りとして読まれ、手順書とテストチャーターの種別がほかの資産と区別される](inventory-line-read-as-id-kind-and-name.md) の、`check` で、範囲の節に挙げる水準のほか
- [テスト資産の一覧はすべての出どころを合わせて外した資産を除いた 1 つの一覧になり、同じ資産識別子が 2 か所以上の出どころから出れば失敗になる](inventory-merges-sources-and-fails-on-duplicates.md) の、`check` のすべての規則
- [外した資産を除くすべてのテスト資産は resource で自身を指す test_case をちょうど 1 本持ち、matrix の対応表に載る](test-case-and-asset-one-to-one.md) の、`check` のすべてのクラス
- [テスト資産の出どころは設定ファイルのあるディレクトリを基点にすべて読まれ、読めない出どころと崩れた行の誤りはすべて出どころを名指して並び、契約を働かせないグラフでは読まれない](test-asset-sources-read-fully-or-all-errors-reported.md) の、`check` で、範囲の節に挙げる水準のほか
- [generated.by は空の値と二重引用符・バックスラッシュ・改行を含む値だけを、new の入力と check の既存の item で同じく拒む](../authoring/generated-by-rejects-only-empty-quote-backslash-newline.md) の、`check` が検査する既存の item の経路
- [check は、判定に使う時刻を読めない有効な item を見直しの義務の判定で数えず、構造の契約の違反としてだけ報告する](../freshness/check-leaves-out-items-with-unreadable-timestamps-from-review-obligations.md)
- [基準のリビジョンを渡さない check と fresh は、generated の更新漏れを検査せず、検査しなかったことを結果に記録し、基準のリビジョンを渡した実行ではその記録のキーを出さない](../freshness/generated-update-skip-recorded-without-base.md) の、`check` の規則
- [generated の更新漏れは、本文に数える範囲が変わり generated.at が時刻として変わっていない item だけを挙げる](../freshness/generated-update-judged-by-body-and-instant.md) の、`check` の、範囲の節に挙げる水準のほか
- [時刻は文字列ではなく時刻として比べられ、UTC オフセットの違う時刻の順序を誤らず、表記だけが違う同じ時刻を同じとみなす](../foundation/timestamp-compared-as-instant.md) の、`check` で働く 3 つの比較
- [sara の挙動に依る入力の fixture に対して、mitodoke の結果と exit code は固定した期待と一致する](../foundation/sara-dependent-results-match-expectations.md)
- [check は sara-core が item として返したファイルだけを item として数え、frontmatter の無い文書を item にしない](../foundation/items-are-loader-returned-files.md)

fixture は、どの契約の違反も無く、solution・use_case・risk が人の確認を持つグラフと、その test_case が指す資産 1 つを持つテスト資産の一覧のファイルである。各テストは、その写しの item を書き換えるか、item を足して違反を作る。足す item の
ファイル名の順は、ID の順と逆にし、足す use_case には、見直しの義務を試す item を除いて人の確認を持たせる。足す test_case には 1 つずつ別のテスト資産を指させ、その資産を一覧に加える。

| 入力 | 結果 |
|---|---|
| 違反の無いグラフ | exit code 0 で item が無く、`dryRun` は真、`changes[]` を出さない。`result.info` は `generated_update_check_skipped` だけを持ち、text 出力は `No findings.` と `generated_update_check_skipped: true` の 2 行になる |
| 前段の 2 つを除く 33 の契約の違反をすべて持つ git リポジトリ。`--base` を渡した実行と渡さない実行 | どちらも exit code 1 になる。渡した実行は 33 の契約の item が契約の順に並び、`result.info` も text 出力の記録の行も出さない。渡さない実行は `generated_not_updated` の item を出さず、`result.info` が `generated_update_check_skipped` だけを持つ。構造の契約は `failed` の item の `error` に `E_MITODOKE_` のコードで、つながりの欠けと見直しの義務は `success` の item の `warnings` に `W_MITODOKE_` のコードで出る。`E_PRECONDITION` は出ず、`gap` の情報の一覧と到達率も出ない |
| つながりの欠けの 8 つのそれぞれに 1 つだけ反するグラフ | exit code 0 で、その契約の `success` の item が 1 つだけ出る |
| 33 の契約の違反を持つリポジトリと、前段の 2 つの違反を持つグラフで、契約 1 つだけの強さを既定と逆にした設定 | その契約の item だけの `status` が変わり、`kind` と `label` と並びは変わらない |
| 35 の契約をすべて報告にした設定 | `check` は、`--base` を渡しても exit code 0 で終わり、すべての item が `success` になる。同じ設定で、`gap` は「`sara check`」の項目の違反で exit code 2、つながりの欠けだけのグラフで exit code 1、`index --check` と `model --check` は差分で exit code 1 のままになる |
| 見直しの義務の 6 つのそれぞれに 1 つだけ反するリポジトリ。強さは既定、報告、失敗の 3 つ。`check --base` と `fresh --base` | `check` は、既定と報告では `success` の item の `warnings` に `W_MITODOKE_` のコードで出して exit code 0、失敗では `failed` の item の `error` に `E_MITODOKE_` のコードで出して exit code 1 になる。`fresh` はどの設定でも同じ契約名の `failed` の item を出して exit code 1 になる。文と、`info` のファイルと上流は 2 つのサブコマンドで同じになる |
| 見直しの義務の 6 つのそれぞれに 2 つずつ反するリポジトリ | exit code 0 で、6 つの契約の順に、同じ契約の中は ID の順に並ぶ。再確認待ちの item は `info.upstreams` に上流の `id`・`relation`・`at` を持つ |
| 見直しの義務に当たる 2 つの item のうち 1 つに、読めない値（`generated` の欠け、時刻でない `generated.at`・`verified` の `at`・`stale_after`、リストでない `verified`）を持たせたもの。1 つは `draft` にし、再確認待ちでは下流の端と上流の端のそれぞれに持たせる | 書き換える前は 2 つとも報告に出る。後は、読めない item が構造の契約の `failed` の item だけになり、もう 1 つの item の見直しの義務の報告は残る。上流の端を読めないときは、その下流も再確認待ちに出ない |
| 基準のコミットのあとに、requirement の本文、test_condition の対の JSON、本文と `generated.at`、H1 と `description` だけを変えたもの、本文を変えて改名したもの、item を足したもの、消したもの、何も変えないもの | 本文か対の JSON を変えて `generated.at` を据え置いた item と、改名した item だけが `generated_not_updated` の報告に出る。どの実行も exit code 0 で、`result.info` を出さない |
| 作業ツリーの側の対の JSON を読めない test_condition（差分に出たもの、改名したもの、基準の側に無いもの）。test_condition と別の requirement の本文も変える | exit code 1 で、test_condition は `inconsistent_test_design_json` の `failed` の item だけが出て、requirement の `generated_not_updated` の報告は出る |
| 基準の側の対の JSON、frontmatter、`generated` を読めないもの、旧パスを探す ID が 2 つのファイルにあるもの、両側とも読めず中身の違う対の JSON。`generated_not_updated` は報告に下げる | exit code 2 で `results[]` が空になり、`E_INPUT` の誤り 1 つが基準の側のファイルを名指す |
| 違反の無いグラフ、読み飛ばすファイルのあるグラフ、必須の値の欠けたグラフで、git リポジトリの外の `--base`、解決できないリビジョン、`HEAD` との merge-base が無いリビジョン | どれも exit code 2 で `results[]` が空になる。リポジトリの外は `E_IO`、ほかの 2 つは `E_NOTFOUND` で、文がリビジョンを名指す |
| 同じ値か違う値で 2 回書いた `--base` | exit code 2 で `results[]` が空になり、`E_INPUT` の誤りが `--base` を名指し、`detail.argument` が `--base` になる |
| 上流の `generated.at` と、下流の `generated.at` か 2 つの `verified` の `at` を、文字列の順と時刻の順が逆になる表記や、同じ時刻の違う表記で書いたもの。基準の側と `generated.at` の表記か時刻だけが違い、本文の変わった item | 時刻として比べた結果になる。上流のほうが新しいときだけ `stale_item` が出て、同じ時刻の違う表記にした item だけが `generated_not_updated` に出る |
| 知らない名前か、`unreadable_file` の強さを書いた設定 | どちらも exit code 2 で `results[]` が空になり、`E_INPUT` の誤りが設定ファイルのパスとその名前を名指す |
| 33 の契約の違反と ID の重複を持つリポジトリの、2 つのファイルを読めなくしたもの（必須の `level` の欠け、一覧に無い `status`）。強さは既定と、すべて報告。既定の強さでは `--base` を渡した実行も確かめる | どちらの強さでも exit code 1 で、読み飛ばした 2 つのファイルの `failed` の item がパスの順に出て、続けて構造の契約のうち item 1 つで判定できる 7 つと、見直しの義務の 4 つの item だけが設定の強さで出る。文は `cannot be read: ` で始まり、理由を持つ。`contracts_not_run` は、その 11 を除く名前を item の並びの順に持ち、text 出力の行も同じ名前を並べる。`generated_not_updated` は `--base` を渡した実行だけが並べて 24 個になり、渡さない実行は 23 個と `generated_update_check_skipped` を持つ |
| 33 の契約の違反を持つリポジトリに、ID の重複（同じ ID の 2 つの risk が別々の requirement を覆う）か、空の `stale_after` のどちらかを加えたもの。前段の契約の強さと item 1 つで判定できる 7 つの契約の強さは、片方だけが失敗と、両方が報告。両方が報告の設定では `--base` を渡した実行も確かめる | 前段の契約と、構造の契約のうち item 1 つで判定できる 7 つと、見直しの義務の 4 つの item だけが出る。`contracts_not_run` は、text 出力の行でも、残りの名前になり、`--base` を渡した実行は 22 個、渡さない実行は `generated_not_updated` の無い 21 個になる。exit code は、どちらかが失敗なら 1、両方が報告なら 0 になる |
| 壊れた参照、不正な relation、両側に書いた辺、書式に合わない ID | 壊れた参照と不正な relation は relation を張る側の文書、両側に書いた辺は逆向きの名前で書いた側の文書、書式に合わない ID はその文書の item が 1 つだけ出る |
| 無い requirement 2 つを、文の順と逆の順で指す文書 | 1 つの item にまとまり、文が張る側の ID と先の ID を持ち、文の順に `error` と `error.detail.additional` に並ぶ |
| 3 つの requirement の循環 | 3 つの文書の item が ID の順に 1 つずつ出る |
| 1 つの契約の違反を 2 つ以上持つグラフ（2 つの接続漏れ、2 つの `index.md` の差分、3 つの品質特性） | 接続漏れは ID の順、`index.md` はパスの順、品質特性はモデルの enum の順に並ぶ |
| 同じ ID の 2 つの solution の、両方か片方の `stale_after` が空のグラフ | ID の重複と必須の値の欠けが、どちらもファイルごとの item になる。片方だけが空なら、必須の値の欠けはそのファイルだけに出る |
| `stale_after` が空の solution 1 つ | その文書の item が出て、`label` は文書の name、`info.file` は相対パスになる |
| 文字列でない `risk_exempt`、宣言の無いキー、現在時刻より先の `generated.at`、空の `generated.by` のどれか 1 つを持つ requirement | その契約の `failed` の item が 1 つだけ出て、決めた文を持つ |
| H1 にフル ID を持つ requirement、導出表と合わない `level` を持つ risk、置き場所の下のサブディレクトリにある requirement を 1 つずつ持つグラフ | 3 つの契約の `failed` の item が契約の順に 1 つずつ出て、決めた文と、直す文書の相対パスを持つ |
| `deprecated` でない ADR に、別の ADR を先にした `superseded_by` を書いたものと、`follows` の無い test_case を持つグラフ。それを、古い ADR を `deprecated` にし、test_case に `follows` を足して直し、`covers` か `follows` の片方を `is_covered_by` か `is_followed_by` で反対の側にだけ書いた test_case を 1 つずつ足したもの | 2 つの契約の `failed` の item が契約の順に 1 つずつ出て、決めた文と、直す文書の相対パスを持つ。`supersedes` の違反は、張る側の新しい ADR に出る。直したグラフは exit code 0 で item が無い |
| test_case の無い 2 つのテスト資産を、資産識別子の順と逆に一覧へ加え、fixture の資産とその片方を 2 つ目の一覧のファイルにも書いたもの | `test_asset_not_one_to_one` と `duplicate_test_asset` の `failed` の item が資産ごとに、契約の順、資産識別子の順に出る。`key` と `label` は資産識別子で、決めた文を持ち、`info` を持たない。重複の文は 2 つのファイルを名指す |
| fixture の資産の行を、テスト名のある行、テスト名が空の行、前後に長さ 0 の行を持つ行、種別の揃った 2 行のどれかにした一覧。種別は 3 通りの文字列を使う | exit code 0 で item が無い |
| 正しい行と長さ 0 の行に続く 3 行目が、2 列、`#` で始まる 1 列、4 列、空の資産識別子、空の種別のどれかである一覧 | exit code 2 で `results[]` が空になり、`E_INPUT` の 1 つの誤りが、一覧のファイルと行番号 3 を名指す |
| fixture の資産を別の種別で書いた行を、同じ一覧のファイルか、2 つ目の一覧のファイルに足したもの | exit code 2 で `results[]` が空になり、重複の item は出ない。`E_INPUT` の 1 つの誤りが、両方の行の出どころと行番号を名指す |
| 0 でない exit code で終わるコマンド、起動できないコマンド、UTF-8 でない出力を出すコマンド、無い一覧のファイル、一覧のファイルの場所のディレクトリ、UTF-8 でない一覧のファイル | どれも exit code 2 で `results[]` が空になり、1 つの誤りが出どころを名指す。コードは順に `E_IO`・`E_IO`・`E_INPUT`・`E_NOTFOUND`・`E_IO`・`E_INPUT` になる |
| 失敗するコマンドと、無い一覧のファイルの両方を書いた設定 | `errors[]` にコマンド、ファイルの順で 2 つの誤りが並ぶ。text 出力は標準出力が空で、同じ 2 つの文が標準エラーに `error: ` で始まる 2 行で出る |
| 中身の崩れた同じ名前の一覧を置いた作業ディレクトリから、相対パスの `--config` で上のディレクトリの設定を指す。設定は、相対パスのファイルを読むコマンドと一覧のファイルを持つ | exit code 0 で item が無い。どちらも設定ファイルのディレクトリのファイルを読む |
| 呼ばれた跡をファイルに残して失敗するコマンドと、無い一覧のファイルを書いた設定。違反の無いグラフ、読み飛ばすファイルのあるグラフ、必須の値の欠けたグラフで実行する | 違反の無いグラフでは exit code 2 になり、跡が残る。ほかの 2 つでは、読み飛ばしか必須の値の欠けの item だけが出て exit code 1 になり、跡が残らない |
| 同じ中身の一覧を、2 つのコマンド、2 つのファイル、2 回書いた同じファイル、コマンドとファイルから読む設定。test_case の無い資産は設定で外す | 外した資産を含むすべての資産に `duplicate_test_asset` の item だけが出て、文が 2 つの出どころを名指す |
| 一覧の `tests/20.rs` に対して `./tests/20.rs` を指す test_case、同じ資産を指す 2 本の test_case、test_case の無い 2 つの資産を持つグラフ。設定で、1 本目の test_case が指す一覧に無い資産と、fixture の資産を外す | `test_asset_not_one_to_one` の `failed` の item だけが、文書、設定ファイル、資産の順に、`key` の順で並ぶ。文書の item は `info.file` を持ち、2 本の test_case の文は互いの ID を名指す。一覧に無い資産の除外は、test_case を持つ資産の除外にも当たり、設定ファイルの 3 つの違反は 1 つの item にまとまる |
| 行の無い一覧のファイルを読む設定、出どころを 1 つも書かない設定 | どちらも、有効な test_case の文書に `test_asset_not_one_to_one` の item が出て exit code 1 になる |
| test_case が 0 件で、資産が 1 つあるグラフ | 資産の `test_asset_not_one_to_one` の `failed` の item と、覆う test_case を失った test_condition の報告が出る |
| test_case の無い資産を 1 つ持つグラフと、その資産を外したもの | 前は資産の `test_asset_not_one_to_one` が出る。後は exit code 0 で item が無い |
| `deprecated` の test_case だけが指す資産を持つグラフと、その資産を一覧から消したもの、設定で外したもの | 前は資産の `test_asset_not_one_to_one` が出る。後の 2 つは exit code 0 で item が無い |
| `technique` が同じ test_condition と JSON の組。区分のディレクトリの下の、test_condition の無いサブディレクトリにも JSON を置く | exit code 0 で item が無い |
| 上の組を、区分のディレクトリの直下でないサブディレクトリへ移したもの | test_condition の `misplaced_item` だけが出る |
| `technique` を持ち JSON の無い test_condition、`technique` を持たない test_condition と JSON の組、`technique` の違う組、JSON として読めないファイルとの組、`when` の中に同じキーが 2 回ある JSON との組、`technique` も違い同じキーも 2 回ある組 | どれも test_condition の `failed` の item が 1 つだけ出て、決めた文を持つ。JSON として読めなければ `technique` を比べず、2 つの違反に当たる組では両方の文が並ぶ |
| test_condition の無い、正しい JSON と空のファイル | JSON のファイルごとの `failed` の item がパスの順に出て、`info` を持たない。空のファイルは JSON として読めない違反だけになる |
| 対の JSON の場所にディレクトリがあり、読めない。それに、読み飛ばすファイルを 1 つ加えたもの | exit code 2 で `results[]` が空になり、`E_IO` の診断がそのパスを名指す。読み飛ばしがあれば対の JSON を読まず、読み飛ばしの item だけを出して exit code 1 で終わる |
| 置き場所を設定に持たない独自の型 2 つの item を、どの置き場所でもないディレクトリに置いたグラフ。UUIDv7 の ID を持つ item と、連番の ID を持ち、`item_ref` とそのリストのフィールドにフル ID を書き、本文に連番の ID を書いた item | exit code 0 で item が無い |
| 上のグラフの、UUIDv7 の ID を持つ item の本文に自身のフル ID と省略形を書き、連番の ID を持つ item を requirement の置き場所の下に移したもの | 前の item に `misplaced_id` が出て、文がフル ID、省略形の順に並ぶ。後の item に `misplaced_item` が出る |
| 組み込みの名前を条件に持たない契約のうちの 8 つ（`orphan_item`・`malformed_frontmatter`・`misplaced_id`・`outdated_file`・`undeclared_frontmatter_key`・`invalid_okf_key`・`okf_constraint_violation`・`misplaced_item`）に、独自の型の item か、その置き場所の `index.md` が 1 つずつ反するグラフ | 8 つの契約の `failed` の item が契約の順に 1 つずつ出る |
| `likelihood`・`impact`・`level`・`technique` と同じ名前のフィールドと、`supersedes` を持つ独自の型の item。`level` は導出表と合わず、`technique` に対の JSON が無く、`supersedes` の先は `deprecated` でなく、`covers` があって `follows` が無い | exit code 0 で item が無い |
| 前段の 2 つを除く構造の契約の違反と、対の JSON の無い `technique` を持つグラフと、前段の 2 つの違反を持つグラフの、違反のある文書をすべて `deprecated` にしたもの | テスト資産の 2 つを除く構造の契約の `failed` の item が、`deprecated` にする前と同じになる |
| 区分の一覧に無い `section` を持つ risk。その値を区分の一覧に加えたもの | 前は、risk のファイルの `unreadable_file` の `failed` の item だけが出て exit code 1 になり、文がその値を名指す。同じグラフで `gap` は exit code 2 になる。後は exit code 0 で item が無い |
| 空、同じ値を 2 回持つ、`/` を含む値・`.`・`..` を持つ区分の一覧 | どれも exit code 2 で `results[]` が空になり、文が `test_categories` を名指し、ファイルを書かない |
| requirement の `generated.by` の、空の値と、二重引用符・バックスラッシュ・LF・CR を含む値 | `okf_constraint_violation` の `failed` の item が 1 つだけ出て、理由の文を持つ |
| requirement の `generated.by` の、`human:` と `claude-code/` で始まる値、スラッシュ・空白・タブ・雛形の構文を含む値、空白だけの値、任意の文字列 | exit code 0 で item が無い |
| `covers` の無い test_case、宣言の無いキー、日付でない `stale_after`、文字列の `verified`、数値の `generated` を 1 つずつ持つグラフ | 順に `test_case_without_covers_or_follows`・`undeclared_frontmatter_key`・`invalid_okf_key`・`okf_constraint_violation`・`malformed_frontmatter` の item が 1 つだけ出る |
| 逆向きの `is_mitigated_by` だけを持つ risk、逆向きの `is_covered_by` だけを持つ test_condition、`covers` と `follows` の両方を反対の側にだけ書いた test_case を持つグラフ | 3 つの `orphan_item` だけが出る。辺の契約とつながりの欠けの違反にはならない |
| 相互に `references` を張る 2 つの ADR | 2 つの `circular_reference` だけが出る |
| 走査の範囲に置いた、frontmatter の無い文書と、本文にだけ `type:` を書いた文書 2 つ（地の文に書いたものと、H1 の後ろの `---` の間に書いたもの）。後の 2 つは、宣言の無いキーと省略形の ID も本文に持つ | exit code 0 で item が無い |
| 上のグラフに `.git` を置いてリポジトリの形にし、宣言の無いキーを持つ item を `.gitignore` に一致させたもの | その item の `undeclared_frontmatter_key` だけが出る |
| fixture に加える item を 10 件と 1000 件にしたグラフ。requirement と、それを覆い軽減される risk を半分ずつ加える。一覧は、呼ばれるたびにファイルへ 1 行を書き足すコマンドで列挙する | exit code 0 で item が無い。どちらの実行でも、書き足された行は 1 行だけである。それぞれの所要時間を標準エラーに書き、合否に使わない |
| fixture に item を 10 件と 1000 件加えて最初のコミットにしたグラフ。requirement と、対の JSON を持つ test_condition を半分ずつ加え、作業ツリーで requirement を改名して本文を変え、test_condition の本文と対の JSON を変える。git は、`PATH` の先頭に置いた、呼ばれるたびに 1 行を記録してから本物の git を起動するコマンドで数え、一覧は上と同じコマンドで列挙する | `--base` を渡すと、exit code 0 で、加えた item のすべてが `generated_not_updated` の報告になる。git を呼ぶ回数は 2 つの実行で等しく、列挙のコマンドはどちらでも 1 回だけ呼ぶ。それぞれの所要時間を標準エラーに書き、合否に使わない。`--base` を渡さなければ git を呼ばない |
| 実行を始めた時刻と同じ秒の `generated.at` と `verified` の `at` | exit code 0 で item が無い |
| 同じ ID の 2 つの requirement の片方だけが宣言の無いキーを持つグラフと、同じ ID の 2 つの use_case の片方だけが人の確認を持たないグラフ | ID の重複がファイルごとに、宣言の無いキーか `unverified_validation` が、それに当たるファイルだけに出る |
| 無い `index.md`、内容の違う `index.md`、生成の対象に無い `index.md` | `failed` の item がパスの順に並び、文が `does not exist`・`differs from the generated content`・`is not a generated file` になる |
| `index.md` の場所にディレクトリがあり、読めない | exit code 2 で `results[]` が空になり、`E_IO` の診断がそのパスを名指す |
| コミットした model.yaml が型を持たず、sara.toml が別のディレクトリを走査する fixture で、exit code が 0 と 1 になる実行と、`--base` を渡した実行 | 独自の型の item を読み、その壊れた参照を報告する。どの実行も、`.git` の中を含めて、ファイルを作らず書き換えない |
| item もテスト資産も 0 件のグラフ | exit code 0 で、対象外に宣言していない品質特性 1 つの報告だけが出る |
| 別の設定を置いた作業ディレクトリから、相対パスの `--config` で上のディレクトリの設定を指す。同じ所で `--config` を省く | 指した設定を読み、`info.configFile` に絶対パスを記録する。item のパスは設定ファイルのディレクトリからの相対パスになる。省けば作業ディレクトリの設定を読む |
| git リポジトリの外の作業ディレクトリから、`--config` でリポジトリの中の設定を指し、`--base` を渡す | 設定ファイルのディレクトリのリポジトリでリビジョンを解決し、本文の変わった item を `generated_not_updated` の報告に出す |
| 設定の無いサブディレクトリ（上のディレクトリにある）、どこにも設定が無い、`--config` が無いファイルを指す | exit code 2、`E_NOTFOUND` で、診断が設定ファイルのパスを名指し、`info` を出さない |
| 設定の無いディレクトリで `--help` か `-h`（`--json` との組と、後ろに引数の誤りがある組を含む） | 使い方だけを標準出力に出して exit code 0 で終わり、エンベロープを出さない |
| 知らないオプション（後ろに `--help` がある組を含む）、余分な引数、値の無い `--config` と `--base` | exit code 2 で、診断が原因の引数を名指す。`--json` では `E_INPUT` で、`detail.argument` がその引数になる |
| 環境変数の言語の設定を `C` と `ja_JP.UTF-8` にした、違反あり・違反なし・読み飛ばし・不正な設定・`--help` の実行 | exit code と出力と診断が、sara-core が ID の順を決めない循環の行を除いて同じで、item の name を除いた部分が ASCII の文字だけになる |

## 範囲

この test_case が確かめるのは、`check` が今持つ 35 の契約だけである。同じ test_condition の次の水準は確かめていない。

- 構造の契約の、違反でないと定めた形のクラスのうち、独自の型の ID の形・`item_ref` のフィールド・置き場所と、対の JSON のクラスのほか
- 現在時刻と完全に同じ時刻と、その直後の時刻の境界。バイナリは実際の時計で動くので、同じ秒の時刻だけを確かめる
- 時刻の書式のクラスのうち、UTC オフセット付きで秒までの形と、`stale_after` の受け付けない書式の代表 1 つのほか
- テスト資産の一覧の test_condition のうち `matrix` で展開する分と、対応表に載ること。
  [matrix の受け入れテスト](matrix-acceptance-tests.md) が持つ
- 手順書とテストチャーターの種別がほかの資産と区別されること。`check` の出力に種別は現れず、テストは種別が任意の文字列で
  受け付けられることだけを確かめる
- 行の末尾の CR がテスト名に残ること。`check` の出力にテスト名は現れない
- 権限の無い一覧のファイル、最後でない段の SIGPIPE を失敗に数えないことを含むシグナルで終わるコマンド、1 行に 2 つ以上の誤りが
  ある行、1 つの出どころの中の誤りの並び、種別の食い違いが最後に並ぶことと、最初の行と種別の違う行が 2 つ以上あるとき行ごとに
  誤りが出ること
- 区切りが `-` でない UUID の ID の形の独自の型と、置き場所を設定に持たない独自の型の item を `docs/test/` の下に置いたもの。
  どちらも [item 単体の契約のモジュールの単体のテスト](item-contract-module-unit-tests.md) が持つ
- 独自の型の item が反する「`sara check`」の契約のうち、`orphan_item` と `broken_reference` のほか
- 更新漏れの規則のうち、設定に書いた行の先頭の文字列、コードフェンスの中の行、空白だけの差、対の JSON の追加と削除と
  配列やキーの順だけの差、コミットした改名、`HEAD` より前に分かれたリビジョン。
  [fresh の受け入れテスト](../freshness/fresh-acceptance-tests.md) が同じ契約の実装で確かめる
- `.gitignore` に一致する item を git が追跡していること。この組を試すテストは git を実行しない
- `verify` が「`sara check`」の項目の違反で止まること
- 1 つの組が失敗と報告の両方の指摘を持つ規則。強さは契約名ごとに 1 つなので、`check` では起きない
- 必須の値の欠けの指摘で、文書を 1 つに絞れないときの item。走査の根が 1 つなので、`check` では起きない
- モデルを読めないこと。独自の定義の誤りは、設定の検証が先に拒む
- 読み飛ばしの原因のうち、`level` の欠けと一覧に無い `status` のほか
- 環境変数を名指す診断。`check` は環境変数を入力に取らない

frontmatter の 4 つの契約の違反の種類ごとの判定と、現在時刻との境界は
[frontmatter の契約のモジュールの単体のテスト](frontmatter-contract-module-unit-tests.md) が、item 単体の 3 つの契約の違反の種類ごとの判定は
[item 単体の契約のモジュールの単体のテスト](item-contract-module-unit-tests.md) が、辺の 2 つの契約の違反にする形としない形の判定は
[辺の契約のモジュールの単体のテスト](link-contract-module-unit-tests.md) が、対の JSON の違反の判定と、受け付けない形は
[対の JSON の契約のモジュールの単体のテスト](test-design-contract-module-unit-tests.md) と
[対の JSON を読むモジュールの単体のテスト](test-design-module-unit-tests.md) が、テスト資産の 2 つの契約の違反の種類ごとの判定は
[テスト資産の契約のモジュールの単体のテスト](test-asset-contract-module-unit-tests.md) が、一覧の行の読み方と誤りの挙げ方の細部は
[テスト資産の一覧のモジュールの単体のテスト](inventory-module-unit-tests.md) が、権限の無い一覧のファイルのコードは
[サブコマンドに共通の部分のモジュールの単体のテスト](../foundation/cli-module-unit-tests.md) が、つながりの欠けの該当の条件の細部は
[つながりの欠けの契約のモジュールの単体のテスト](connection-contract-module-unit-tests.md) が、`index.md` の内容は `index` の受け入れテストが持つ。
テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
