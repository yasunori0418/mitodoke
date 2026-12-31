---
id: "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
type: test_plan
name: "mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる"
description: "mitodoke 自身のテストを 7 つの区分に分けて単体のテストと受け入れテストの 2 つのレベルで確かめ、受け入れテストは fixture だけに依って、写した契約テストの期待を種類ごとに引き継ぐ。"
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:08:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:46:43+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:00:47+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:24+09:00"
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

性能の test_case は受け入れテストのレベルに置く。ほかの受け入れテストが使う fixture に、テストの中で item を 10 件加えた
実行と 1000 件加えた実行で、`check`・`check --base`・`fresh --base` のそれぞれが git と設定のコマンドを呼ぶ回数が
等しければ合格とする。呼ぶ回数は、
呼ばれたことを記録するテスト用のコマンドで数える。git は、`PATH` の先頭に置いた代わりのコマンドが、記録してから本物の git を
起動する。item の数の 2 乗で伸びる向きは機械の合否にせず、その実行で記録した時間を人が見て確かめる。

### 受け入れテストの fixture

受け入れテストは fixture だけに依る。fixture は自分の `mitodoke.yaml` を持ち、実物の
`docs/model.yaml` を重ねない。実物の文書は mitodoke 自身の文書に対する `mitodoke check` で
別に確かめる。

### 写した契約テストから引き継ぐ範囲

写した契約テスト（`dev/tests/*.sh`）の期待を、種類ごとに受け入れテストへ引き継ぐかを次の表で決める。種類が
重なる期待は、「引き継がない」の行を優先する。たとえば、`sara-new` が書いたファイルの中身を確かめる期待でも、
開発用のスクリプトの実装の都合に依るものは引き継がない。ただし、
[CLI の受け入れは、写した契約テストで確かめる](acceptance-by-copied-contract-tests.md) が読み替えると挙げた期待は、
この優先によらず、その一覧のとおりに読み替えて引き継ぐ。

| 契約テストの期待の種類 | 扱い |
| --- | --- |
| `sara-new`・`sara-gap`・`sara-fresh` の、exit code、JSON、`id:` と `file:` の 2 行で確かめる期待 | 引き継ぐ。報告の節の該当は `results[]` の item で、情報の節と到達率は `result.info` の下で確かめる |
| `sara-new` が書いたファイルの中身を確かめる期待 | 引き継ぐ |
| `okf-index` が生成した `index.md` の中身を確かめる期待と、`--check` の exit code | 引き継ぐ |
| `sara-verify` の期待 | 引き継ぐ。疑似端末で流し、ビューアとエディタは設定のコマンドをテスト用のコマンドに差し替える |
| `okf-frontmatter`・`link-text`・`test-doc-map` の、違反を持つ fixture で判定を確かめる期待（次の行の 3 つの検査を除く） | 引き継ぐ。`check` の契約ごとの受け入れテストにする |
| 文書の書き方の 3 つの検査（`name`・H1・リンク文字列の、コードスパンに入っていない山括弧、リンクの直後か直前での同じ `name` の括弧の繰り返し、`sources` の空の `resource` と `id` の重複）の判定を確かめる期待 | 引き継がない。mitodoke 自身のリポジトリの検査として `dev/tests` に残る |
| text 出力の見出しと行の形式、診断の文言だけを確かめる期待 | 引き継がない |
| 偽の sara に差し替える期待 | 引き継がない |
| 実物の `docs/` を読んで違反が 0 件であることを確かめる期待 | 引き継がない。mitodoke 自身の文書に対する `mitodoke check` が代わりに確かめる |
| mitodoke 自身のリポジトリに固有の走査の範囲と例外の場所に依る期待 | 引き継がない。製品は sara-core が返したファイルだけを item として見る |
| 現在時刻に依る期待（実際の現在時刻に依る期待と、環境変数で現在時刻を差し替える期待） | 引き継がない |
| 開発用のスクリプトの実装の都合に依る期待（環境変数・TSV・一時ディレクトリの名前、sara の CLI に合わせた型名の綴り、generated を末尾に置く書き方、テスト用のコマンドに渡す引数、スクリプトの自己テスト） | 引き継がない |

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
- [写した契約テストから受け入れテストに引き継ぐ範囲を、行数を持たない期待の種類ごとに決める](../adr/acceptance-scope-inherited-by-expectation-kind.md)
- [mitodoke 自身が対象外にする品質特性を safety だけにする](../adr/safety-excluded-from-quality-characteristics.md)
- [mitodoke 自身の手順書とテストチャーターを tests/manual/ の下に置く](../adr/own-manual-test-assets-under-tests-manual.md)
- [現在時刻との境界は、時刻のモジュールの単体のテストで現在時刻を引数で渡して確かめる](../adr/current-time-boundary-checked-by-unit-test.md)
- [端末の判定を外す環境変数が無いことは網羅せず、2 つの確かめ方に限る](../adr/terminal-override-absence-checked-on-limited-scope.md)
- [性能は fixture に加える item の数を変えた 2 つの実行で外部のコマンドを呼ぶ回数を比べて合否を決め、2 乗の伸びは記録した時間を人が見る](../adr/performance-judged-by-command-call-counts-with-added-items.md)
- [mitodoke 自身のリポジトリのファイルを読む検査は、テストのレベルの外のリポジトリの検査として dev/tests/ に置く](../adr/repository-checks-outside-test-levels.md)
