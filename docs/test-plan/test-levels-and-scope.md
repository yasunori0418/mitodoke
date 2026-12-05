---
id: "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
type: test_plan
name: "mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる"
description: "mitodoke 自身のテストを 7 つの区分に分けて単体のテストと受け入れテストの 2 つのレベルで確かめ、受け入れテストは fixture だけに依って、写した契約テストの期待 141 行のうち 110 行を引き継ぐ。"
specification: |
  The test process SHALL divide the tests of mitodoke itself into seven test categories, in this
  order: foundation, config-model, authoring, inspection, freshness, result-handoff and
  distribution. The test process SHALL have two test levels, unit tests and acceptance tests. Unit
  tests SHALL check the modules inside the crate and SHALL be run by cargo test. Acceptance tests
  SHALL run the built binary against fixture repositories, and an end-to-end test SHALL be treated
  as an acceptance test. Tests that use different models SHALL run in separate processes, and a
  unit test that installs a model SHALL be placed in a separate test binary for each model. The
  acceptance tests of verify, and of new when it takes the human identifier from the configured
  command, SHALL run on a pseudo-terminal. The acceptance tests SHALL depend only on fixtures; each
  fixture SHALL have its own mitodoke.yaml and SHALL NOT overlay the real docs/model.yaml. The real
  documents SHALL be checked separately by mitodoke check run against mitodoke's own documents. Of
  the 141 expectations of the copied contract tests, the acceptance tests SHALL take over the 110
  that the table in the body marks as taken over. The expectations that check only the headings
  and the line format of the text output, those that replace sara with a fake one, those that
  read the real docs/ and expect no violations, and the one that depends on the actual current
  time SHALL NOT be taken over. The acceptance tests SHALL check, with an empty-graph fixture, that
  a graph with no items yields exit code 0. term-avoid.sh SHALL NOT be made an acceptance test and
  SHALL remain a check of mitodoke's own repository. Checks that read files of mitodoke's own
  repository SHALL NOT be counted as a test level; they SHALL be placed under dev/tests/ as
  repository checks outside the test levels, and the resource of a test_case for such a check SHALL
  point to that check. The boundary at which a timestamp equal to the current time is not a
  violation SHALL be checked by unit tests of the module that handles timestamps, passing the
  current time as an argument. The absence of an environment variable that disables the
  terminal-run detection SHALL NOT be checked exhaustively; it SHALL be checked only by acceptance
  tests in which verify and new reject a run that is not from a terminal with SARA_VERIFY_TTY=1
  and MITODOKE_VERIFY_TTY=1 set, and by unit tests of the detection module showing that its only
  inputs are whether standard input and standard output are terminals. Performance test cases
  SHALL be placed at the acceptance test level and SHALL replace the git and configured commands
  with test commands that count their calls. A performance test case SHALL pass when check and
  fresh --base call those commands the same number of times on a fixture of 10 items and on a
  fixture of 1000 items. Growth with the square of the number of items SHALL NOT be judged by the
  machine; the times recorded in those runs SHALL be reviewed by a person. Safety SHALL be the only quality
  characteristic for which no risk is raised. The procedures of mitodoke itself SHALL be placed
  under tests/manual/procedures/ and its test charters under tests/manual/charters/, and they
  SHALL be listed in the test asset inventory by the enumeration command, following
  [テスト資産の一覧は設定のコマンドとファイルから読み、併用した一覧の重複は失敗とする](../requirements/test-asset-inventory-sources.md).
  The two directories SHALL be created when the first file is placed in them.
specification_ja: |
  テストプロセスは mitodoke 自身のテストを foundation・config-model・authoring・inspection・
  freshness・result-handoff・distribution の 7 つの区分に、この順で分けなければならない。テストの
  レベルは単体のテストと受け入れテストの 2 つとしなければならない。単体のテストは crate の中の
  モジュールを確かめ、cargo test で流さなければならない。受け入れテストはビルドしたバイナリを
  fixture のリポジトリに対して実行しなければならず、e2e テストは受け入れテストとして扱わなければ
  ならない。別のモデルを使うテストはプロセスを分けなければならず、単体のテストのうちモデルを
  install するテストは、モデルごとに別のテストバイナリに置かなければならない。verify と、new が
  設定のコマンドから人の識別子を取る場合の受け入れテストは、疑似端末で流さなければならない。
  受け入れテストは fixture だけに依らなければならず、fixture は自分の mitodoke.yaml を持ち、実物の
  docs/model.yaml を重ねてはならない。実物の文書は mitodoke 自身の文書に対する mitodoke check で
  別に確かめなければならない。受け入れテストは写した契約テストの期待 141 行のうち、本文の表で
  引き継ぐとした 110 行を引き継がなければならない。text 出力の見出しと行の形式だけを確かめる
  期待、偽の sara に差し替える期待、実物の docs/ を読んで違反が 0 件であることを確かめる期待、
  実際の現在時刻に依る期待は、引き継いではならない。受け入れテストは item が 0 件のグラフで
  exit code 0 になることを、空のグラフの fixture で確かめなければならない。term-avoid.sh は受け入れ
  テストにしてはならず、mitodoke 自身のリポジトリの検査として残さなければならない。mitodoke 自身の
  リポジトリのファイルを読む検査は、テストのレベルに数えてはならず、レベルの外のリポジトリの検査と
  して dev/tests/ に置かなければならない。その検査で確かめる test_case の resource は、その検査を
  指さなければならない。現在時刻と同じ時刻を違反にしない境界は、時刻を扱うモジュールの単体のテスト
  で、現在時刻を引数で渡して確かめなければならない。端末からの実行の判定を外す環境変数を持たない
  ことは、網羅して確かめてはならず、受け入れテストで SARA_VERIFY_TTY=1 と MITODOKE_VERIFY_TTY=1 を
  付けて端末でない実行をしても verify と new が拒むことと、判定のモジュールの単体のテストで判定の
  入力が標準入力と標準出力の端末の判定だけであることの 2 つでだけ確かめなければならない。性能の
  test_case は受け入れテストのレベルに置かなければならず、git と設定のコマンドを、呼ばれた回数を
  数えるテスト用のコマンドに差し替えなければならない。性能の test_case は、item が 10 件の fixture
  と 1000 件の fixture で check と fresh --base がそのコマンドを呼ぶ回数が等しいときに合格としなけ
  ればならない。item の数の 2 乗で伸びる向きは機械の合否にしてはならず、その実行で記録した時間を
  人が見て確かめなければならない。risk を起こさ
  ない品質特性は safety だけとしなければならない。mitodoke 自身の手順書は tests/manual/procedures/
  に、テストチャーターは tests/manual/charters/ に置かなければならず、
  [テスト資産の一覧は設定のコマンドとファイルから読み、併用した一覧の重複は失敗とする](../requirements/test-asset-inventory-sources.md)
  に沿って、列挙のコマンドでテスト資産の一覧に載せなければならない。2 つのディレクトリは最初の
  ファイルを置くときに作らなければならない。
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:58:29+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:08:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:46:43+09:00"
---
# mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる

## 仕様

### テストの区分

mitodoke 自身のテストは次の 7 つの区分に分ける。並び順もこのとおりにする。区分の一覧は
`dev/tests/test-categories.tsv` が持つ。

| 区分 | 範囲 |
| --- | --- |
| `foundation` | sara-core を呼ぶこと、読み込みを 1 つにまとめること、設定ファイルの探し方、エンベロープとコードの共通の形、時刻の扱い、端末からの実行の判定 |
| `config-model` | `model`、`init`、`mitodoke.yaml` の検証、独自の定義、区分・導出表・言語・置き場所の設定 |
| `authoring` | `new`、`index` |
| `inspection` | `check`、`gap`、`matrix`、テスト資産の一覧の読み込み、検査の強さの設定 |
| `freshness` | `fresh`、`verify` |
| `result-handoff` | `export`、用語と避ける綴りの JSON、outturn への適合 |
| `distribution` | Nix flake での配布、sara の CLI を一緒に配ること、名前の導出 |

### テストのレベル

テストのレベルは次の 2 つである。

- 単体のテスト: crate の中のモジュールを確かめ、`cargo test` で流す
- 受け入れテスト: ビルドしたバイナリを fixture のリポジトリに対して実行する。e2e テストは
  受け入れテストと同じレベルを指す

別のモデルを使うテストはプロセスを分ける。受け入れテストはバイナリを実行するので、もともと
プロセスが分かれる。単体のテストでは、モデルを install するテストをモデルごとに別のテスト
バイナリに置く。

`verify` と、`new` が設定のコマンドから人の識別子を取る場合の受け入れテストは、疑似端末で流す。

mitodoke 自身のリポジトリのファイルを読む検査は、どちらのレベルにも数えない。レベルの外の「リポジトリの検査」
として `dev/tests/` に置き、この検査で確かめる test_case の `resource` は、その検査を指す。

### レベルを決めて確かめる 3 つの点

現在時刻と同じ時刻を違反にしない境界は、時刻を扱うモジュールの単体のテストで、現在時刻を引数で渡して確かめる。
実際の現在時刻に依る期待は受け入れテストに引き継がないので、受け入れテストではこの境界を確かめない。

端末からの実行の判定を外す環境変数を持たないことは、網羅して確かめない。確かめるのは次の 2 つに限る。

- 受け入れテストで、`SARA_VERIFY_TTY=1` と `MITODOKE_VERIFY_TTY=1` を付けて端末でない実行をしても、`verify` と
  `new` が拒むこと
- 判定のモジュールの単体のテストで、判定の入力が標準入力と標準出力の端末の判定だけであること

性能の test_case は受け入れテストのレベルに置き、git と設定のコマンドを、呼ばれた回数を数えるテスト用のコマンド
に差し替える。item が 10 件の fixture と 1000 件の fixture で、`check` と `fresh --base` がそのコマンドを呼ぶ回数
が等しければ合格とする。item の数の 2 乗で伸びる向きは機械の合否にせず、その実行で記録した時間を人が見て確かめる。

### 受け入れテストの fixture

受け入れテストは fixture だけに依る。fixture は自分の `mitodoke.yaml` を持ち、実物の
`docs/model.yaml` を重ねない。実物の文書は mitodoke 自身の文書に対する `mitodoke check` で
別に確かめる。

### 写した契約テストから引き継ぐ範囲

写した契約テストの期待 141 行のうち、110 行を受け入れテストに引き継ぐ。行数は別の製品から写した契約テスト
（`dev/tests/*.sh` の 11 本）の期待を、下位のシナリオの単位で数えたものである。内訳は次の表のとおりで
ある。

| 契約テストの期待の種類 | 行数 | 扱い |
| --- | --- | --- |
| `sara-new`・`sara-gap`・`sara-fresh` の、exit code、JSON のキー、`id:` と `file:` の 2 行で確かめる期待 | 52 | 引き継ぐ。JSON のキーは `result.info` の下で確かめる |
| `sara-new` が書いたファイルの中身を確かめる期待 | 7 | 引き継ぐ |
| `okf-index` が生成した `index.md` の中身を確かめる期待と、`--check` の exit code | 17 | 引き継ぐ |
| `sara-verify` の期待 | 26 | 引き継ぐ。疑似端末で流し、ビューアとエディタは設定のコマンドをテスト用のコマンドに差し替える |
| `okf-frontmatter`・`link-text`・`test-doc-map` の、違反を持つ fixture で判定を確かめる期待 | 8 | 引き継ぐ。`check` の契約ごとの受け入れテストにする |
| text 出力の見出しと行の形式だけを確かめる期待 | 9 | 引き継がない |
| 偽の sara に差し替える期待 | 6 | 引き継がない |
| 実物の `docs/` を読んで違反が 0 件であることを確かめる期待 | 15 | 引き継がない。mitodoke 自身の文書に対する `mitodoke check` が代わりに確かめる |
| 実際の現在時刻に依る期待 | 1 | 引き継がない |

item が 0 件のグラフで exit code 0 になることは、空のグラフの fixture で新しく確かめる。

`term-avoid.sh` は受け入れテストにせず、mitodoke 自身のリポジトリの検査として残す。

### 対象外の品質特性

mitodoke 自身が risk を起こさない品質特性は `safety` だけである。`dev/tests/quality-characteristic-exclusions.tsv`
に次の理由を書く。

> mitodoke は手元と CI で文書を読み書きする CLI で、人の生命、健康、財産、環境に害を及ぼす動作を持たない。

### 手順書とテストチャーターの置き場所

mitodoke 自身の手順書は `tests/manual/procedures/` に、テストチャーターは `tests/manual/charters/` に
置く。テスト資産の一覧には、[テスト資産の一覧は設定のコマンドとファイルから読み、併用した一覧の重複は失敗とする](../requirements/test-asset-inventory-sources.md)
に沿って、列挙のコマンドで載せる。2 つのディレクトリは最初のファイルを置くときに作る。

## 出典

根拠の決定は次の ADR が持つ。

- [mitodoke 自身のテストのレベルを、単体のテストと受け入れテストの 2 つにする](../adr/two-test-levels-unit-and-acceptance.md)
- [mitodoke 自身のテストの区分を、CLI の子の epic の範囲に 1 つずつ合わせる](../adr/own-test-categories-follow-cli-epics.md)
- [受け入れテストは fixture だけに依り、実物のモデルを重ねない](../adr/acceptance-tests-depend-on-fixtures-only.md)
- [写した契約テストの期待 141 行のうち 110 行を、受け入れテストに引き継ぐ](../adr/acceptance-scope-inherited-from-copied-contract-tests.md)
- [mitodoke 自身が対象外にする品質特性を safety だけにする](../adr/safety-excluded-from-quality-characteristics.md)
- [mitodoke 自身の手順書とテストチャーターを tests/manual/ の下に置く](../adr/own-manual-test-assets-under-tests-manual.md)
- [現在時刻との境界は、時刻のモジュールの単体のテストで現在時刻を引数で渡して確かめる](../adr/current-time-boundary-checked-by-unit-test.md)
- [端末の判定を外す環境変数が無いことは網羅せず、2 つの確かめ方に限る](../adr/terminal-override-absence-checked-on-limited-scope.md)
- [性能は受け入れテストで外部のコマンドを呼ぶ回数で合否を決め、2 乗の伸びは記録した時間を人が見る](../adr/performance-judged-by-command-call-counts.md)
- [mitodoke 自身のリポジトリのファイルを読む検査は、テストのレベルの外のリポジトリの検査として dev/tests/ に置く](../adr/repository-checks-outside-test-levels.md)
