---
id: "DSG-8f6fb613-a3d0-401f-8703-8f803d269c76"
type: design
name: "check は読み込みの結果から働かせる契約を決め、設定の強さを付けた指摘を契約の順の item にする"
description: "check の引数と処理の順、読み飛ばしと前段の違反があるグラフで働かせる契約、強さの付け方、sara の指摘の対象、item の並び、result.info と text の行、誤りの型、sara check と合否を比べる単体のテストを決める"
section: product-scope
status: stable
satisfies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
  - "REQ-76368939-a62b-47cb-b334-8bd7d7ee8389"
depends_on:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
  - "DSG-4e5433cd-56bb-4008-a16b-f42f236f19c4"
  - "DSG-db8bc56e-f98f-41c5-94f7-1eaeebdbc55b"
  - "DSG-ffb10a4e-2815-4179-b197-8f68d408e1d4"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T14:13:39+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:40+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:40+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:23+09:00"
---
# check は読み込みの結果から働かせる契約を決め、設定の強さを付けた指摘を契約の順の item にする

## 設計

サブコマンド `check` のモジュール `src/check.rs` が、読み込みの結果から働かせる契約を決め、違反に強さを付け、item を並べる手順を
決める。構造の契約の判定と指摘の文は [構造の契約を契約のモジュールに置き、item 1 つで判定できる契約と、ほかの item かファイルが要る契約に分ける](structural-contracts-judged-per-item-or-on-whole-graph.md) が、つながりの欠けの判定は
[つながりの欠けの契約と到達率を契約のモジュールに置き、強さを持たない指摘を check と gap に返す](connection-contracts-shared-by-check-and-gap.md) が、見直しの義務の判定と git の呼び方は
[見直しの義務の 6 つの契約を契約のモジュールに置き、基準の側の内容は決まった回数の git で読んで、check と fresh に同じ指摘を返す](review-obligation-contracts-shared-by-check-and-fresh.md) が、エンベロープの形は [結果エンベロープを outturn のモジュールで組み立てる](result-envelope-assembly.md) が持つ。この設計の表に
無い関数と型は、モジュールの外へ公開しない。

### 引数

形は `mitodoke check [--base <revision>]` とし、ほかに共通の `--json`・`--config`・`--help` を受け付ける。位置の引数は持たない。
`--base` の説明と、2 回書いたときの扱いは [fresh は前提と時刻を確かめてから見直しの義務の契約を呼び、該当をすべて失敗の item にする](fresh-checks-premises-then-reports-review-obligations.md) の「引数」と同じにする。
使い方の文は `Check the items, their connections and the generated index.md files against every contract` にする。

### 処理の順

`check` の実行は次の順に進め、2 番目からを `run` が持つ。1・2・3・8・9・10 番目の誤りでは、item を出さずに exit code 2 で終える。

| 順 | 処理 | 使う関数 |
|---|---|---|
| 1 | 設定ファイルを選び、現在時刻を 1 度だけ読む（`src/cli.rs` が呼ぶ） | `config::locate`、`time::read_clock` |
| 2 | 設定を読んで検証し、モデルを組み立て、item を読む | `generate::prepare`、`load::load` |
| 3 | `--base` があれば、グラフが欠けていても、リビジョンを解決して `HEAD` との merge-base を決める | `git::merge_base` |
| 4 | 働かせる契約を決める | なし |
| 5 | 読み飛ばしを item にする | `Violation::into_item` |
| 6 | item 1 つで判定できる契約を働かせる | `sara::model_schema`、`frontmatter::violations`、`item::violations`、`freshness::item_violations` |
| 7 | 読み飛ばしが無ければ、sara-core の指摘を違反にする | なし |
| 8 | グラフが揃っていれば、辺の契約とつながりの欠けと再確認待ちの契約を働かせ、`index.md` の差分を調べる | `link::violations`、`connection::violations`、`freshness::stale_violations`、`index::differences` |
| 9 | グラフが揃っていれば、対の JSON を読んで契約を働かせる。`--base` もあれば、基準の側の内容を読んで更新漏れの契約を働かせる | `test_design::read`、`contract::test_design::violations`、`git::read_base`、`generated_update::violations` |
| 10 | グラフが揃っていれば、テスト資産の一覧を読んで 2 つの契約を働かせる | `inventory::read`、`contract::test_asset::violations` |
| 11 | 違反に強さを付けて item にし、並べる | `Config::strength_of`、`Violation::into_item` |

読み飛ばしがあっても止めないので、`load::readable` と `load::conforming` は通さない。ファイルは書かない。呼ぶ外部の
プロセスは、3 番目と 9 番目の git と、10 番目の `inventory::read` が実行する設定の列挙のコマンドだけである。`--base` の無い実行では git を
呼ばない。グラフが揃っていない実行では、基準の側の内容と一覧のファイルを読まず、列挙のコマンドも実行しない。

判定に使う時刻を読めない有効な item では止めない。見直しの義務の契約の関数がその item を数えず、`check` は構造の契約の違反としてだけ
報告する。更新漏れの契約が返す、作業ツリーの側の読めない対の JSON の列は見ない。同じファイルを `inconsistent_test_design_json` が違反にする。

### 働かせる契約

「グラフが揃っている」は、読み飛ばしが無く、読み込みの結果がグラフを持つことを指す。検証の前段の違反（`duplicate_identifier` と
`invalid_metadata`）があると、読み込みの結果はグラフを持たない。

| 契約 | 読み飛ばしがある | 読み飛ばしが無く、前段の違反がある | グラフが揃っている |
|---|---|---|---|
| `duplicate_identifier`・`invalid_metadata` | 働かせない | 働かせる | 働かせる |
| 「`sara check`」の項目のほかの 6 つ | 働かせない | 働かせない | 働かせる |
| 構造の契約のうち、item 1 つで判定できる 7 つ | 働かせる | 働かせる | 働かせる |
| `unverified_high_risk`・`unverified_validation`・`expired_item`・`stale_after_beyond_interval` | 働かせる | 働かせる | 働かせる |
| 構造の契約のほかの 6 つと、つながりの欠けの 8 つと、`stale_item` | 働かせない | 働かせない | 働かせる |
| `generated_not_updated` | 働かせない | 働かせない | `--base` があれば働かせる |

item 1 つで判定できる 11 の契約の名前は、`src/check.rs` の非公開の列に持つ。契約の関数は、働かなかったことを戻り値で表さない。

### 強さ

- 違反の強さは、契約名を `Config::strength_of` に渡して決める。設定に無い契約は、つながりの欠けと見直しの義務なら報告、構造の契約なら失敗になる
- 読み飛ばしの item は、強さの設定を引かずに、常に失敗にする
- `index.md` の差分は、`outdated_file` の強さを `index::differences` に渡す

### 指摘の対象

sara-core の指摘は、種類ごとに次の対象の違反にする。指摘の文は sara-core の文のままにする。

| 契約名 | 対象 |
|---|---|
| `duplicate_identifier` | 重複した ID を持つファイルごと |
| `invalid_metadata` | `Finding` のファイルの文書。文書を 1 つに絞れなければ、そのファイル（走査の根からの絶対パス） |
| `broken_reference`・`invalid_relationship` | relation を張る側の文書 |
| `redundant_relationship` | 逆向きの名前で書いた側の文書 |
| `circular_reference` | 循環に入る文書ごと |
| `orphan_item`・`invalid_id` | 指摘の文書 |

- ID を 2 つ持つ 3 種類の対象は、どれも `Finding` の 1 つ目の ID の文書である
- `invalid_metadata` の文書は、ID でなくファイルで決める。ID が重複したグラフでも、違反の無いほうのファイルを対象にしない
- 同じ ID を 2 つ以上のファイルが持つとき、その文書の違反は、どの契約でもファイルの対象に替える。この置き換えは、違反を item に
  する前の 1 か所で行う
- 読み飛ばしの item は、契約名 `unreadable_file`、読み飛ばしたファイルの対象、`cannot be read: <読み飛ばした理由>` の文で作る

### item の並び

読み飛ばしの item を先頭に置き、続く item を、組み込みの定義の `inspections` が返す契約名の順に並べる。同じ契約の中は `key` の順に
並べる。品質特性の item だけは、つながりの欠けの契約が返した順を保つ。テスト資産の item の `key` は資産識別子なので、
`test_asset_not_one_to_one` の中では、資産・文書・設定ファイルの item を `key` の順に混ぜて並べる。品質特性と資産の item はどちらも
`Target::Value` を対象に持つので、返した順を保つ例外は、対象の種類でなく契約名 `quality_characteristic_without_risk` で決める。
契約の関数を呼ぶ順は、並びに影響しない。

1 つの item の中の指摘は、sara-core の指摘なら文の順に、ほかの契約の指摘なら契約の関数が返した順にする。sara-core の検証は指摘の
並びを決めないので、`check` が並べ替える。

`inspections` に無い契約名の違反は、プログラムの誤りとして止める。契約を実装するときは、契約名を、組み込みの定義の 3 つの
契約名の列（`STRUCTURAL_CONTRACTS`・`CONNECTION_CONTRACTS`・`REVIEW_OBLIGATION_CONTRACTS`）のどれかの、要件の列挙の順に当たる位置に入れる。

### result.info と text 出力

| `result.info` のキー | 値 | text の行 |
|---|---|---|
| `contracts_not_run` | 欠けたグラフで働かせなかった契約の名前の列。`inspections` の順。`generated_not_updated` は、`--base` を渡したときだけ並べる。並べる契約が無い実行ではキーを出さない | `contracts_not_run: <契約名>, <契約名>` |
| `generated_update_check_skipped` | `--base` の無い実行で `true`。`--base` のある実行では、グラフが欠けていてもキーを出さない | `generated_update_check_skipped: true` |

text の行は、汎用の text 出力のあとに、この順に 1 行ずつ続ける。キーを出さない実行では、その行も出さない。item が 1 つも無い実行では、`No findings.` の行のあとに続ける。`gap` の情報の
一覧と到達率は出さない。

失敗の指摘を持つ item が 1 つでもあれば exit code 1、無ければ 0 で終える。前段の 2 つの契約を報告に下げた設定では、働かせなかった
契約があっても 0 で終わることがある。

### 公開の関数と型

| ファイル | 項目 | 引数 | 戻り値・中身 |
|---|---|---|---|
| `src/check.rs` | `run` | `file: &ConfigFile`、`now: &Timestamp`、`base: Option<&str>` | `Result<Checked, CheckError>` |
| `src/check.rs` | `Checked` | なし | `items: Vec<ResultItem>`、`info: CheckInfo` |
| `src/check.rs` | `CheckError` | なし | 下の表の 7 つの variant |

結果を組み立てる `check_report` と `CheckInfo` は [サブコマンドが共通に使うモジュールが外へ公開する関数と型](cli-common-module-surface.md) が、契約名の一覧は
[組み込みの定義と設定からモデルを組み立て、model と init がファイルを書く](model-assembly-and-generated-files.md) が持つ。

### 誤りの型と文と共通コード

| variant | 文 | 共通コード |
|---|---|---|
| `CheckError::Generate(GenerateError)` | transparent | `GenerateError` の写しのまま |
| `CheckError::Load(LoadError)` | transparent | `LoadError` の写しのまま |
| `CheckError::Index(IndexError)` | transparent | `IndexError` の写しのまま |
| `CheckError::TestDesign(TestDesignReadError)` | transparent | `io::ErrorKind` から選ぶ |
| `CheckError::Inventory(InventoryError)` | transparent | `InventoryError` の写しのまま（見つけた誤り 1 つを 1 つの誤りにする） |
| `CheckError::Git(GitError)` | transparent | `GitError` の写しのまま |
| `CheckError::GeneratedUpdate(GeneratedUpdateError)` | transparent | `GeneratedUpdateError` の写しのまま |

設定ファイルを読めた実行は、どの誤りで終わるときも `info` の `configFile` を記録する。

### 合否を比べる単体のテスト

既定の強さで `sara check` と `check` の合否が同じことを、`src/check.rs` の単体のテストで確かめる。

- 生成した sara.toml を sara-core の設定の読み取りで読み、その `strict_mode` で検証した合否を、`src/sara.rs` のテスト用の関数
  `passes_under_sara_toml` で取る。sara の CLI は実行しない
- 比べる相手は、同じ走査の結果の指摘に、`Config::strength_of` の既定の強さを当てた合否である
- 満たす集合、破る集合、warning だけを持つ集合の 3 つで比べる。`passes_under_sara_toml` は読み飛ばしを受け取らないので、どの集合にも
  読み飛ばしが無いことも確かめる
- このテストだけは、読み込みのモジュールを経ずに `src/sara.rs` の走査を直接呼ぶ。`load` は自分でモデルを install するので、同じ
  プロセスのほかのテストと一緒には使えないためである

`check` のほかの挙動は、受け入れテストで確かめる。

## 出典

根拠の決定は次の ADR が持つ。

- [check は、読み飛ばしたファイルがあるとき、見直しの義務の 4 つを含む、item 1 つで判定できる契約だけを働かせる](../adr/check-runs-single-item-contracts-with-review-obligations-when-files-skipped.md)
- [check は、検証の前段の違反があるグラフで、読み飛ばしたファイルがあるときと同じ契約だけを働かせる](../adr/prevalidation-violations-limit-check-like-skipped-files.md)
- [基準のリビジョンは check と fresh の --base で渡し、2 回書いた --base は引数の誤りにする](../adr/base-revision-option-taken-by-check-and-fresh.md)
- [check は、判定に使う時刻を読めない有効な item を、見直しの義務の判定で数えない](../adr/review-obligations-leave-out-items-with-unreadable-timestamps.md)
- [generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](../adr/generated-update-check-separates-unreadable-json-in-base-and-working-tree.md)
- [検査の強さは、契約名を単位に設定する](../adr/inspection-strength-set-per-contract-name.md)
- [契約の関数は強さを持たない指摘の列を返し、強さは呼ぶ側が付ける](../adr/contract-functions-return-findings-without-strength.md)
- [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](../adr/scan-skips-fail-check-and-block-graph-commands.md)
- [check は、sara の指摘を、relation を張る側の文書、循環に入る文書ごと、ID が重複したファイルごとの item にする](../adr/sara-findings-placed-on-declaring-document-cycle-members-and-files.md)
- [ID が重複した文書の違反は、どの契約でもファイルを表す item にする](../adr/violations-of-documents-with-duplicate-ids-keyed-by-file-path.md)
- [check の item は、見直しの義務を最後に置く契約の順に並べ、同じ契約の中は key の順に並べる](../adr/check-items-ordered-by-contract-with-review-obligations-last.md)
- [1:1 と重複の違反は、直す場所に当たる資産・test_case の文書・設定ファイルの item にする](../adr/one-to-one-violations-placed-on-asset-document-or-config-file.md)
- [1:1 と重複の契約を働かせないグラフでは、テスト資産の一覧を読まない](../adr/test-asset-inventory-not-read-on-partial-graph.md)
- [更新漏れを検査しなかったことと、欠けたグラフで働かせなかった契約の名前を、result.info の 2 つのキーに分けて記録する](../adr/update-check-skip-and-contracts-not-run-recorded-in-result-info.md)
- [check は、gap の情報の一覧と到達率を結果に出さない](../adr/check-leaves-out-gap-info-sections-and-reach.md)
- [生成する sara.toml は、model.yaml の場所・走査の範囲・既定の強さの check と合否が揃う検証の設定の 3 つだけを持つ](../adr/sara-toml-holds-scan-scope-and-validation-matching-default-strengths.md)
- [既定の強さでの sara check と check の合否の一致は、check のモジュールの単体のテストで確かめる](../adr/sara-check-parity-verified-by-check-module-unit-test.md)
