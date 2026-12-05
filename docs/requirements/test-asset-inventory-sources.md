---
id: "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
type: requirement
name: "テスト資産の一覧は設定のコマンドとファイルから読み、併用した一覧の重複は失敗とする"
description: "mitodoke はテスト資産の列挙を内蔵せず、設定に書いた列挙のコマンドの出力とコミットした一覧のファイルを合わせて 1 つの一覧にし、同じ資産識別子が 2 か所から出たら失敗にする。"
specification: |
  mitodoke SHALL NOT embed the enumeration of test assets. mitodoke SHALL read the inventory of test
  assets from the output of the enumeration commands and from the committed list files that the
  configuration declares, and the configuration SHALL be able to declare more than one command and
  more than one file together. Each line of a command output or a list file SHALL be one test in the
  tab-separated form `<asset identifier>\t<kind>\t<test name>`. The asset identifier SHALL use the
  same notation as the resource of a test case, and the test name MAY be empty. mitodoke SHALL skip
  only the lines of length zero, and SHALL NOT provide a notation for comment lines. mitodoke SHALL
  accept the same asset identifier on more than one line of one source as more than one test of one
  asset. mitodoke SHALL combine all sources into one inventory, and SHALL fail when the same asset
  identifier comes from more than one source; the key of this duplicate judgement SHALL be the asset
  identifier, and the judgement SHALL be made only between sources. mitodoke SHALL make this judgement
  on the inventory before the configured exclusions, so an excluded asset that comes from more than
  one source SHALL also fail. check SHALL report the duplicate as a violation of the structural
  contracts (exit code 1 at the default strength), and matrix SHALL end with exit code 2 as an error of the input. When the
  inventory cannot be built, check and matrix SHALL both end with exit code 2; the inventory cannot be
  built when an enumeration command fails, when a list file does not exist, when a line does not have
  three columns, when a line has an empty asset identifier or an empty kind, and when the lines with
  the same asset identifier have different kinds, whether those lines are in one source or in
  different sources. mitodoke SHALL make the duplicate judgement only on an inventory that it has
  built, so an asset identifier that comes from more than one source with different kinds SHALL NOT
  be reported as a duplicate and SHALL make check and matrix end with exit code 2. The configuration SHALL be able to declare the assets
  excluded from the inventory together with the reason for each exclusion, and a configuration that
  declares an exclusion with an empty reason SHALL be rejected as an invalid configuration (exit code
  2). check SHALL fail when the configuration excludes an asset that is not in the inventory or an
  asset that has a test case, and SHALL count both as violations of the structural contract item
  "one-to-one correspondence between test cases and test assets" without adding an item to the list
  of the structural contracts. The procedure and test charter files of tests
  that a person performs SHALL be listed in the inventory through the output of the enumeration
  commands or through the committed list files, like any other test asset, and their kind SHALL
  take one of two values, procedure or test charter. Each product decides the locations of the
  procedure and test charter files.
specification_ja: |
  mitodoke は、テスト資産の列挙を内蔵してはならない。mitodoke は、設定に書いた列挙のコマンドの出力と、
  コミットした一覧のファイルから、テスト資産の一覧を読まなければならず、設定にはコマンドとファイルを
  それぞれ複数、併せて書けなければならない。コマンドの出力と一覧のファイルの各行は、1 つのテストを
  タブ区切りの `<資産識別子>\t<種別>\t<テスト名>` の形で表さなければならない。
  資産識別子は、テストケースの resource と同じ表記でなければならない。テスト名は空でもよい。
  mitodoke は、長さ 0 の行だけを読み飛ばさなければならず、コメント行の書式を設けてはならない。
  mitodoke は、1 つの出どころの中で同じ資産識別子が複数の行に出ることを、1 つの資産の複数のテストとして
  受け付けなければならない。mitodoke は、すべての出どころを合わせて 1 つの
  一覧にし、同じ資産識別子が 2 か所以上の出どころから出たときは失敗にしなければならない。この重複を
  判定する鍵は資産識別子でなければならず、判定するのは出どころの間だけでなければならない。mitodoke は、
  この判定を設定で外す前の一覧に当てなければならず、外した資産でも 2 か所以上の出どころから出れば失敗に
  しなければならない。check はこの重複を構造の契約の違反（既定の強さでは exit code 1）として報告し、matrix は入力の
  誤りとして exit code 2 で終わらなければならない。テスト資産の一覧を作れないときは、check と matrix の
  どちらも exit code 2 で終わらなければならない。一覧を作れないのは、列挙のコマンドが失敗したとき、
  一覧のファイルが無いとき、列の数が 3 でない行があるとき、資産識別子か種別が空の行があるとき、同じ
  資産識別子の行の間で種別が食い違うときである。種別の食い違いは、その行が同じ出どころにあっても別の
  出どころにあっても、一覧を作れない場合に当たらなければならない。mitodoke は、重複の判定を作れた一覧に
  だけ当てなければならず、出どころをまたいで種別も食い違う資産識別子は、重複として報告せず、check と
  matrix のどちらも exit code 2 で終わらなければならない。設定には、
  一覧の対象から外す資産を、外す理由とともに書けなければならず、外す理由が空の除外を書いた設定は、
  不正な設定として拒まなければならない（exit code 2）。check は、一覧に無い資産を外しているときと、
  test_case を持つ資産を外しているときは失敗にしなければならず、どちらも構造の契約の「test_case と
  テスト資産の 1:1」の項目の違反として数え、構造の契約の列挙に項目を加えてはならない。人が行うテストの手順書とテストチャーターの
  ファイルは、ほかのテスト資産と同じく、列挙のコマンドの出力か、コミットした一覧のファイルからテスト資産の
  一覧に載せなければならず、その種別は手順書とテストチャーターの 2 つの値で表さなければならない。手順書と
  テストチャーターの置き場所は、製品が自分で決める。
section: commands
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T08:06:26+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:41:40+09:00"
  - by: "human:yasunori0418"
    at: "2026-11-28T20:46:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T21:59:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:27:14+09:00"
---
# テスト資産の一覧は設定のコマンドとファイルから読み、併用した一覧の重複は失敗とする

## 仕様

- `mitodoke` は、テスト資産の列挙を内蔵しない
- テスト資産の一覧は、設定に書いた列挙のコマンドの出力と、コミットした一覧のファイルから読む。設定にはコマンドとファイルをそれぞれ複数、併せて書ける
- コマンドの出力と一覧のファイルの各行は、1 つのテストをタブ区切りの `<資産識別子>\t<種別>\t<テスト名>` の形で表す。テスト名は空でもよい。資産識別子は、テストケースの `resource` と同じ表記にする
- 長さ 0 の行だけを読み飛ばす。コメント行の書式は設けず、`#` で始まる行もほかの行と同じ規則で読む
- 1 つの出どころの中で同じ資産識別子が複数の行に出ることは、1 つの資産の複数のテストとして受け付ける
- すべての出どころを合わせて 1 つの一覧にする。同じ資産識別子が 2 か所以上の出どころから出たときは失敗にする
- 一覧の対象から外す資産は、外す理由とともに設定に書く
- 人が行うテストの手順書とテストチャーターのファイルも、ほかのテスト資産と同じく、列挙のコマンドの出力か、コミットした一覧のファイルからテスト資産の一覧に載せる。種別は手順書とテストチャーターの 2 つの値で表す。置き場所は製品が自分で決める

### テスト資産の重複

- 重複を判定する鍵は資産識別子で、判定するのは出どころの間だけである
- 重複の判定は、設定で外す前の一覧に当てる。設定で外した資産でも、2 か所以上の出どころから出れば失敗にする
- `check` は、重複を構造の契約の項目「テスト資産の重複」の違反（既定の強さでは exit code 1）として報告する
- `matrix` は、重複を入力の誤りとして exit code 2 で終わる

### 一覧を作れないとき

テスト資産の一覧を作れないときは、`check` と `matrix` のどちらも exit code 2 で終わる。一覧を作れないのは、次のときである。

- 列挙のコマンドが失敗した
- 一覧のファイルが無い
- 列の数が 3 でない行がある
- 資産識別子か種別が空の行がある
- 同じ資産識別子の行の間で、種別が食い違う（その行が同じ出どころにあっても、別の出どころにあっても）

重複の判定は、作れた一覧にだけ当てる。出どころをまたいで種別も食い違う資産識別子は、重複として報告されず、`check` と `matrix` のどちらも exit code 2 で終わる。

### 除外の設定の誤り

- 外す理由が空の除外を書いた設定は、不正な設定として拒む（exit code 2）
- 一覧に無い資産を外しているときと、`resource` で自身を指す test_case を持つ資産を外しているときは、`check` が失敗にする。どちらも構造の契約の「test_case とテスト資産の 1:1」の項目の違反として数え、構造の契約の列挙に項目を加えない

## 出典

根拠の決定は次の ADR が持つ。

- [テスト資産の列挙は内蔵せず、設定のコマンドかコミットしたファイルから読む](../adr/test-assets-listed-by-configured-sources.md)
- [テスト系 item をテスト資産・検証テーマ・脅威の 3 段で起こし、人が行うテストも CASE にする](../adr/test-items-in-three-tiers-by-asset-theme-threat.md)
- [テスト資産の重複は資産識別子を鍵に出どころの間だけで判定し、1 つの出どころの中の同じ資産識別子は受け付ける](../adr/inventory-duplicates-judged-across-sources-by-asset-id.md)
- [テスト資産の重複の判定は、設定で外す前の一覧に当てる](../adr/inventory-duplicates-judged-before-exclusion.md)
- [テスト資産の一覧を作れないときは、check と matrix が exit 2 で終える](../adr/unbuildable-test-asset-inventory-exits-as-input-error.md)
- [matrix はテスト資産の重複を、入力の誤りとして exit 2 で終える](../adr/matrix-duplicate-test-assets-exit-as-input-error.md)
- [外す理由が空の除外の設定は、不正な設定として拒む](../adr/exclusion-without-reason-rejected-as-invalid-config.md)
- [一覧に無い資産の除外と、test_case を持つ資産の除外は、構造の契約の 1:1 の項目の違反として数える](../adr/exclusion-mismatches-counted-under-one-to-one.md)
