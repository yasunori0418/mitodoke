---
id: "REQ-815ed66d-90b4-46ea-8c8c-d381052d9a03"
type: requirement
name: "matrix は、テスト資産ごとに test_case・test_condition・risk を並べ、対応の付かない資産と test_case も出す"
description: "mitodoke matrix は、テスト資産ごとに、その資産を指す有効な test_case と、その先の有効な test_condition と risk を対応表に並べ、対応の付かない資産と test_case と、設定で外した資産も出す。対応表は result.info に置き、exit code を変えない。"
section: inspection
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:24:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:53+09:00"
---
# matrix は、テスト資産ごとに test_case・test_condition・risk を並べ、対応の付かない資産と test_case も出す

## 仕様

`mitodoke matrix` は、テスト資産ごとに、その資産を `resource` で指す test_case、その test_case が `covers` する test_condition、
その test_condition が `mitigates` する risk を並べた対応表を出す。テスト資産の一覧の読み方、設定で外す資産、資産の重複、種別の綴りは
[テスト資産の一覧は設定のコマンドとファイルから読み、併用した一覧の重複は失敗とする](test-asset-inventory-sources.md) が持つ。

### 載せるもの

- 設定で外していない資産は、test_case の有無に依らず、すべて載せる。同じ資産を指す test_case が 2 本以上あれば、すべて載せる
- 設定の除外は、外した資産が一覧に有るかに依らず、すべて理由とともに載せる
- 一覧に無い資産を指す test_case は、資産とは別の一覧に載せる
- 載せる test_case・test_condition・risk は、有効なものだけにする。「有効な」は、`status` が `deprecated` でないことを指し、`draft` を
  含む。`deprecated` の test_case だけが指す資産は、test_case の無い資産として載せる
- 有効な test_case は、どれか 1 つの一覧にちょうど 1 回載る。`resource` を、設定の除外、一覧の資産の順に突き合わせ、どちらにも
  無ければ、一覧に無い資産を指す test_case とする。設定で外した資産が一覧に無くても、それを指す test_case は除外の側に載せる
- `resource` が空の文字列の test_case は特別に扱わず、一覧に無い資産を指す test_case として載せる

### たどる辺

- test_condition は、test_case から `covers` の辺を 1 つたどった先とする。risk は、その test_condition から `mitigates` の辺を 1 つ
  たどった先とする
- 下流の文書に書いた辺も、上流の文書に逆の relation で書いた辺も、同じ辺として数える
- たどるのは、組み込みの型の test_case から test_condition への `covers` と、test_condition から risk への `mitigates` だけとする。
  ほかの型の文書につながる辺は、対応表に出さない

### result.info

対応表は item にせず、`results[].result.info` の次の 3 つのキーに置く。`items` は常に空にし、`status` は常に `success` にする。該当が
無いキーも、空の配列で出す。

| キー | 要素 | 要素のキー | 並び |
|---|---|---|---|
| `assets` | 設定で外していない資産 | `resource`（資産識別子）・`kind`（種別）・`tests`（テスト名の配列）・`test_cases` | 資産識別子の順 |
| `excluded_assets` | 設定の除外 1 つ | `resource`・`reason`（外す理由）・`test_cases` | 資産識別子の順 |
| `test_cases_without_asset` | 一覧に無い資産を指す test_case | test_case の要素のキーと `resource` | test_case の ID の順 |

- test_case の要素は、どの一覧でも `id`・`name`・`file`・`test_conditions` を持つ。`test_conditions` の要素は `id`・`name`・`file`・`risks` を、
  `risks` の要素は `id`・`name`・`file` を持つ
- `file` は、設定ファイルのあるディレクトリからの、文書のファイルの相対パスとする
- `tests` は、テスト名を書かれたままの文字列で、一覧に出た順に並べる。空のテスト名も 1 つに数える
- `test_cases`・`test_conditions`・`risks` は、文書の ID の順に並べる
- 同じ ID の有効な文書が 2 つ以上あるときは、すべて載せ、`file` の順に並べる

### text 出力

`--json` の無い実行は、`result.info` のキーを見出しにした節を、`## assets`・`## excluded_assets`・`## test_cases_without_asset` の順に
出す。行の欄はタブで区切り、並びは `result.info` と同じにする。

| 節 | 行の欄 | その下の行 |
|---|---|---|
| `## assets` | 資産識別子、種別、テストの数 | タブ 1 つの字下げで test_case、2 つで test_condition、3 つで risk |
| `## excluded_assets` | 資産識別子、外す理由 | `## assets` と同じ |
| `## test_cases_without_asset` | test_case の ID、`name`、`resource` | タブ 1 つの字下げで test_condition、2 つで risk |

- 字下げした行の欄は、文書の ID と `name` とする
- `## assets` の見出しは常に出す。ほかの 2 つの節は、該当が無ければ見出しも出さない
- テスト名と文書のファイルのパスは出さない。`No findings.` の行も出さない
- `name` と外す理由は、タブか改行を含んでいても、書かれたまま出す

### 引数と終わり方

- 引数は、共通の `--json`・`--config`・`--help` だけにする
- 対応の付かない資産か test_case があっても、exit code は 0 とする。1:1 の違反として指摘するのは `check` である
- ドキュメントグラフが構造の契約の「`sara check`」の項目に違反していても、止めずに対応表を出す。検証の前段の違反（ID の重複と、
  必須のフィールドの空の値）があるときは、検証せずに組み立てたグラフを使い、テスト資産の一覧も読む
- 読み飛ばしたファイルがあるときの終わり方は
  [検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](default-inspection-strength.md) が、
  テスト資産の一覧を作れないときと、資産が重複しているときの終わり方は
  [テスト資産の一覧は設定のコマンドとファイルから読み、併用した一覧の重複は失敗とする](test-asset-inventory-sources.md) が持つ

## 出典

根拠の決定は次の ADR が持つ。

- [matrix は、検証の前段の違反があるグラフでも止めず、検証せずに組み立てたグラフで対応表を出す](../adr/matrix-runs-on-graph-with-prevalidation-violations.md)
- [matrix は、対応の付かない資産と test_case も出し、exit code を変えない](../adr/matrix-shows-unmatched-assets-and-test-cases.md)
- [matrix の対応表に載せる test_case・test_condition・risk は、有効なものだけにする](../adr/matrix-lists-only-active-items.md)
- [matrix の対応表は item にせず result.info に置く](../adr/matrix-table-in-result-info-with-empty-items.md)
- [matrix は test_case から covers を、その先から mitigates を 1 つずつたどり、どちらの側に書いた辺も同じに数える](../adr/matrix-follows-one-covers-and-one-mitigates-edge.md)
- [matrix の result.info は、3 つの一覧に test_case から risk までを入れ子で持つ](../adr/matrix-info-nested-under-assets-in-three-lists.md)
- [matrix の text 出力は、result.info のキーを見出しにし、つながる item をタブの字下げで並べる](../adr/matrix-text-indents-linked-items-under-assets.md)
- [matrix の引数は、共通の --json・--config・--help だけにする](../adr/matrix-takes-only-common-options.md)
