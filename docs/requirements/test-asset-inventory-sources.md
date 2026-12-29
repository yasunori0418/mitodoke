---
id: "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
type: requirement
name: "テスト資産の一覧は設定のコマンドとファイルから読み、併用した一覧の重複は失敗とする"
description: "mitodoke はテスト資産の列挙を内蔵せず、設定に書いた列挙のコマンドの出力とコミットした一覧のファイルを合わせて 1 つの一覧にし、同じ資産識別子が 2 か所から出たら失敗にする。"
section: commands
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:24:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:41:40+09:00"
  - by: "human:yasunori0418"
    at: "2026-11-28T20:46:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T21:59:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:27:14+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:19+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:51+09:00"
---
# テスト資産の一覧は設定のコマンドとファイルから読み、併用した一覧の重複は失敗とする

## 仕様

- `mitodoke` は、テスト資産の列挙を内蔵しない
- テスト資産の一覧は、設定に書いた列挙のコマンドの出力と、コミットした一覧のファイルから読む。設定にはコマンドとファイルをそれぞれ複数、併せて書ける
- コマンドの出力と一覧のファイルの各行は、1 つのテストをタブ区切りの `<資産識別子>\t<種別>\t<テスト名>` の形で表す。テスト名は空でもよい。資産識別子は、テストケースの `resource` と同じ表記にする
- 資産識別子は、書かれたままの文字列として `resource` と比べ、パスとして解釈しない
- 長さ 0 の行だけを読み飛ばす。コメント行の書式は設けず、`#` で始まる行もほかの行と同じ規則で読む
- 行は LF で分ける。CR は文字として残す
- 1 つの出どころの中で同じ資産識別子が複数の行に出ることは、1 つの資産の複数のテストとして受け付ける
- すべての出どころを合わせて 1 つの一覧にする。同じ資産識別子が 2 か所以上の出どころから出たときは失敗にする
- 一覧の対象から外す資産は、外す理由とともに設定に書く
- 人が行うテストの手順書とテストチャーターのファイルも、ほかのテスト資産と同じく、列挙のコマンドの出力か、コミットした一覧のファイルからテスト資産の一覧に載せる。種別は、手順書を `procedure`、テストチャーターを `charter` と書く。置き場所は製品が自分で決める
- ほかの種別の値は製品が決める。`mitodoke` は種別を書かれたままの文字列として持ち、値を検証しない

### 設定のキー

出どころと除外は、設定ファイルのトップレベルの次の 3 つのキーに書く。どのキーも省ける。

- `test_asset_commands`: 列挙のコマンドの列。コマンド 1 つは、
  [人の確認に書く識別子は設定のコマンドの出力から取り、不正な出力では何も書かない](human-id-command.md) の `human_id_command` と
  同じ段の列で書く
- `test_asset_files`: 一覧のファイルのパスの列
- `test_asset_exclusions`: 除外の列。除外は `resource`（外す資産の資産識別子）と `reason`（外す理由）を持ち、どちらも必須とする

出どころを 1 つも設定していないときは、特別に扱わない。一覧は 0 件で、`check` の 2 つの契約（「test_case とテスト資産の 1:1」と
「テスト資産の重複」）はほかと同じに働く。

### 列挙のコマンドの実行

- コマンドは、作業ディレクトリを除いて、`human_id_command` と同じ規則でシェルを通さずに実行する。失敗とみなす終わり方も同じである
- 作業ディレクトリは、設定ファイルのあるディレクトリにする
- コマンドは設定に書いた順に、1 回の実行で 1 回ずつ呼ぶ

### 一覧のファイルのパス

`test_asset_files` のパスは、設定ファイルのあるディレクトリを基点にした相対パスで書く。

### テスト資産の重複

- 重複を判定する鍵は資産識別子で、判定するのは出どころの間だけである
- 重複の判定は、設定で外す前の一覧に当てる。設定で外した資産でも、2 か所以上の出どころから出れば失敗にする
- 同じコマンドか同じファイルを 2 回書いた設定は拒まない。その出どころの資産が、すべて重複になる
- `check` は、重複を構造の契約の項目「テスト資産の重複」の違反（既定の強さでは exit code 1）として報告する
- `matrix` は、重複を入力の誤りとして exit code 2 で終わる。重複した資産 1 つを共通コード `E_INPUT` の誤り 1 つにし、資産識別子の順に
  すべて並べる。診断の文は、資産識別子と、その資産が出たすべての出どころを名指す

### test_case とテスト資産の 1:1

`check` は、次のものを、構造の契約の項目「test_case とテスト資産の 1:1」の違反（既定の強さでは exit code 1）として報告する。

- 設定で外していない資産に、`resource` で自身を指す test_case が無い
- test_case の `resource` が指す資産が、一覧に無い
- 同じ資産を指す test_case が 2 本以上ある
- 一覧に無い資産を外している
- `resource` で自身を指す test_case を持つ資産を外している

資産が一覧に有るか無いかは、設定で外す前の一覧で判定する。どの判定も、有効な test_case だけを数える。`deprecated` の test_case の `resource` は調べない。外した資産を指すのが `deprecated` の
test_case だけなら、違反にしない。1 つの資産が 2 つ以上の違反に当たるときは、当たる違反をすべて報告する。

除外の 2 つの違反は、構造の契約の列挙に項目を加えない。

### 一覧を読まないとき

`check` は、読み飛ばしたファイルか検証の前段の違反があって 2 つの契約を働かせないときは、一覧のファイルを読まず、列挙のコマンドも
実行しない。働かせる契約の範囲は
[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](default-inspection-strength.md) が定める。

`matrix` は、読み飛ばしたファイルがあるときは、一覧を読む前に exit code 2 で終わる。検証の前段の違反があるときは、止まらずに一覧を
読む。

### 一覧を作れないとき

テスト資産の一覧を読む実行で一覧を作れないときは、`check` と `matrix` のどちらも exit code 2 で終わる。一覧を作れないのは、次のときである。

- 列挙のコマンドが失敗した
- 一覧のファイルを読めない（ファイルが無い、権限が無いなど）
- コマンドの出力か一覧のファイルの中身が UTF-8 でない
- 列の数が 3 でない行がある
- 資産識別子か種別が空の行がある
- 同じ資産識別子の行の間で、種別が食い違う（その行が同じ出どころにあっても、別の出どころにあっても）

重複の判定は、作れた一覧にだけ当てる。出どころをまたいで種別も食い違う資産識別子は、重複として報告されず、`check` と `matrix` のどちらも exit code 2 で終わる。

一覧の誤りは、すべての出どころを読んでから、見つけたものをすべて報告する。

- 診断の文は、設定の位置（`test_asset_files[0]` など。番号は 0 から数える）と、ファイルのパスかコマンドの名前を名指す。行の誤りは、
  1 から数えた行番号も名指す。読み飛ばす行も行番号に数える
- 誤りは、コマンドを設定の順、続けてファイルを設定の順に並べ、1 つの出どころの中は行の順にする
- 1 行の誤りは 1 つにする。列の数、空の資産識別子、空の種別の順に調べ、最初のものを報告する
- 種別の食い違いは最後に置く。同じ資産識別子の最初の行と種別が違う行ごとに 1 つ報告し、両方の行の出どころと行番号を名指す

### 不正な設定

次の設定は、不正な設定として拒む（exit code 2）。

- 段を 1 つも持たないコマンド。段の規則に反するコマンドは、`human_id_command` と同じに拒む
- `test_asset_files` の空のパス、絶対パス、`..` を含むパス
- `resource` か `reason` を欠く除外
- `resource` が長さ 0 の除外と、`reason` が長さ 0 の除外。空白だけの `reason` は受け付ける
- 同じ `resource` を 2 回以上書いた除外

## 出典

根拠の決定は次の ADR が持つ。

- [テスト資産の列挙は内蔵せず、設定のコマンドかコミットしたファイルから読む](../adr/test-assets-listed-by-configured-sources.md)
- [テスト系 item をテスト資産・検証テーマ・脅威の 3 段で起こし、人が行うテストも CASE にする](../adr/test-items-in-three-tiers-by-asset-theme-threat.md)
- [手順書の種別は procedure、テストチャーターの種別は charter と書き、種別の値は検証しない](../adr/manual-test-asset-kinds-spelled-procedure-and-charter.md)
- [テスト資産の重複は資産識別子を鍵に出どころの間だけで判定し、1 つの出どころの中の同じ資産識別子は受け付ける](../adr/inventory-duplicates-judged-across-sources-by-asset-id.md)
- [テスト資産の重複の判定は、設定で外す前の一覧に当てる](../adr/inventory-duplicates-judged-before-exclusion.md)
- [テスト資産の一覧を読む実行で一覧を作れないときは、check と matrix が exit 2 で終える](../adr/unbuildable-test-asset-inventory-exits-as-input-error-when-read.md)
- [matrix はテスト資産の重複を、入力の誤りとして exit 2 で終える](../adr/matrix-duplicate-test-assets-exit-as-input-error.md)
- [matrix はテスト資産の重複のすべてを、資産 1 つにつき E_INPUT の誤り 1 つで出す](../adr/matrix-reports-every-duplicate-asset-as-input-error.md)
- [外す理由が空の除外の設定は、不正な設定として拒む](../adr/exclusion-without-reason-rejected-as-invalid-config.md)
- [一覧に無い資産の除外と、test_case を持つ資産の除外は、構造の契約の 1:1 の項目の違反として数える](../adr/exclusion-mismatches-counted-under-one-to-one.md)
- [テスト資産の出どころと除外は、test_asset_commands・test_asset_files・test_asset_exclusions の 3 つのキーに書く](../adr/test-asset-commands-files-and-exclusions-as-three-keys.md)
- [列挙のコマンドは段の列の列で書き、人の識別子のコマンドと同じ規則で実行する](../adr/test-asset-commands-as-lists-of-stages-without-shell.md)
- [列挙のコマンドの作業ディレクトリと一覧のファイルのパスの基点を、設定ファイルのあるディレクトリにする](../adr/test-asset-sources-based-on-config-directory.md)
- [テスト資産の出どころの設定が無いときは、0 件の一覧として 2 つの契約を働かせる](../adr/unconfigured-test-asset-sources-read-as-empty-inventory.md)
- [テスト資産の除外は、resource と reason を持つ組の列で書く](../adr/test-asset-exclusions-as-resource-and-reason-pairs.md)
- [テスト資産の除外の空の理由は長さ 0 の文字列だけとし、空白だけの理由は受け付ける](../adr/test-asset-exclusion-reason-empty-is-zero-length-only.md)
- [テスト資産の一覧の誤りは、すべての出どころを読んで出どころと行番号を名指し、すべて報告する](../adr/all-test-asset-inventory-errors-reported-with-source-and-line.md)
- [1:1 と重複の契約を働かせないグラフでは、テスト資産の一覧を読まない](../adr/test-asset-inventory-not-read-on-partial-graph.md)
- [matrix は、検証の前段の違反があるグラフでも止めず、検証せずに組み立てたグラフで対応表を出す](../adr/matrix-runs-on-graph-with-prevalidation-violations.md)
- [有効な item だけを gap・fresh・check の 1:1 で数え、構造の契約のほかの項目は deprecated の item にも働かせる](../adr/active-items-counted-in-gap-fresh-and-one-to-one.md)
