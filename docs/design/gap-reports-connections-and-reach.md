---
id: "DSG-cc9cd8c7-6f9a-4d6a-8f84-aa5331987f9c"
type: design
name: "gap は読み込みの前提を確かめてから契約を呼び、欠けを失敗の item に、一覧と到達率を result.info と text に出す"
description: "gap の引数と処理の順、失敗の強さの item と exit code、result.info のキー、text 出力の節の順と行、sara check の項目の違反で止まるときの誤り、外へ公開する関数と型と共通コードを決める"
section: product-scope
status: stable
satisfies:
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
  - "REQ-d97dc7f2-36d9-4677-ab39-5cae92843bc5"
depends_on:
  - "DSG-9a4e8702-51dc-4336-8444-772f9c3c0d54"
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
  - "DSG-4e5433cd-56bb-4008-a16b-f42f236f19c4"
  - "DSG-ba614ade-8866-4b49-9568-02e476dd8c4b"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-23T23:45:43+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:51+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:51+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:31+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:07+09:00"
---
# gap は読み込みの前提を確かめてから契約を呼び、欠けを失敗の item に、一覧と到達率を result.info と text に出す

## 設計

サブコマンド `gap` のモジュール `src/gap.rs` が、読み込みの前提を確かめて契約を呼び、結果を組み立てる手順と、出力と誤りを決める。
契約の判定と到達率の数え方は [つながりの欠けの契約と到達率を契約のモジュールに置き、強さを持たない指摘を check と gap に返す](connection-contracts-shared-by-check-and-gap.md) が、
エンベロープの形は [結果エンベロープを outturn のモジュールで組み立てる](result-envelope-assembly.md) が持つ。この設計の表に無い関数と型は、
モジュールの外へ公開しない。

### 引数

形は `mitodoke gap` とし、共通の `--json`・`--config`・`--help` だけを受け付ける。固有のオプションと位置の引数は持たない。
使い方の文は `Report missing connections between items and how far the items are connected` にする。

### 処理の順

`run` は次の順に進め、2〜4 番目で誤りがあれば、契約を呼ばずに exit code 2 で終える。

| 順 | 処理 | 使う関数 | 止める誤り |
|---|---|---|---|
| 1 | 設定ファイルを選ぶ（`src/cli.rs` が呼ぶ） | `config::locate` | 設定ファイルが無い |
| 2 | 設定を読んで検証し、モデルを組み立て、item を読む | `generate::prepare`、`load::load` | 不正な設定、モデルと読み込みの誤り |
| 3 | 読み飛ばしが無いことを確かめる | `load::readable` | 読み飛ばし |
| 4 | 「`sara check`」の項目の違反が無いことを確かめる | `load::conforming` | 違反 |
| 5 | つながりの欠けを、失敗の強さの item にする | `connection::violations`、`Violation::into_item` | なし |
| 6 | 情報の一覧と到達率を `GapInfo` にする | `connection::summary` | なし |

- 読み飛ばしと違反の両方があるグラフでは、3 番目で止まるので、読み飛ばしだけを出す
- `status` が `deprecated` の item の違反でも止める
- ファイルは書かない

### item と exit code

- つながりの欠けは、強さの設定に依らずすべて `Strength::Failure` で item にする。item が 1 つでもあれば exit code 1、無ければ 0 で
  終える。情報の一覧と到達率は exit code を変えない
- item は契約の順に並べ、契約の中では文書を ID の順に、品質特性を 9 つの並びの順に置く
- item が 0 件のグラフも同じ手順で扱う。対象外に宣言していない品質特性があれば exit code 1、9 つとも宣言していれば 0 で終える

### result.info

情報の一覧と到達率は、`outturn::gap_report` が `result.info` に置く。キーはスネークケースにする。

| キー | 値 |
|---|---|
| `exempt`・`exempt_quality`・`human_judgement` | `id`・`name`・`file` を持つ要素の配列。該当が無ければ空の配列 |
| `reach` | `requirement`・`test_plan`・`quality` のキーごとに `total`・`reached`・`ratio` |

`file` は、設定ファイルのあるディレクトリからの相対パスにする。`ratio` は常に浮動小数の数値で書き、1 は `1.0` にする。丸めない。

### text 出力

item の節のあとに、情報の一覧と到達率の節を続ける。

- item の節は汎用の text 出力のままにし、見出しを `kind` にする。item が無いときは、先頭に `No findings.` の 1 行を出す
- 情報の一覧は `## exempt`・`## exempt_quality`・`## human_judgement` の順に置き、行を `id`・`name`・`file` のタブ区切りにして
  ID の順に並べる。空の一覧は、見出しも出さない
- `## reach` は最後に常に出し、`requirement`・`test_plan`・`quality` の順に 3 行を置く。行は型・`reached`・`total`・`ratio` の
  タブ区切りにし、`ratio` は `--json` と同じ綴りにする

該当が無く、理由を書いて外した requirement が 1 つと、どの test_case にも `follows` されない test_plan が 2 つあるときは、次のようになる。

```text
No findings.
## exempt
REQ-…	<name>	docs/requirements/exempt.md
## reach
requirement	4	4	1.0
test_plan	1	3	0.3333333333333333
quality	0	0	1.0
```

### 公開の関数と型

| ファイル | 項目 | 引数 | 戻り値・中身 |
|---|---|---|---|
| `src/gap.rs` | `run` | `file: &ConfigFile` | `Result<Gaps, GapError>` |
| `src/gap.rs` | `Gaps` | なし | `items: Vec<ResultItem>`、`info: GapInfo` |
| `src/gap.rs` | `GapError` | なし | 下の表の 4 つの variant |

結果を組み立てる `gap_report` と `GapInfo` は [サブコマンドが共通に使うモジュールが外へ公開する関数と型](cli-common-module-surface.md) が、
違反で止める `conforming` と `ViolationError` は [sara-core を呼ぶモジュールが包む関数と外へ渡す型](sara-core-module-surface.md) が持つ。
`src/gap.rs` には単体のテストを置かず、受け入れテストで確かめる。

### 誤りの型と文と共通コード

| variant | 文 | 共通コード |
|---|---|---|
| `GapError::Generate(GenerateError)` | transparent | `GenerateError` の写しのまま |
| `GapError::Load(LoadError)` | transparent | `LoadError` の写しのまま |
| `GapError::Unreadable(UnreadableError)` | transparent | 読み飛ばしたファイルごとに `E_INPUT` |
| `GapError::Violation(ViolationError)` | transparent | 違反ごとに `E_INPUT` |

違反 1 つを誤り 1 つにし、sara-core の検証が返した違反のすべてを契約名・ID・sara-core の文の順に並べて出す。検証の前段（ID の重複と
必須の文字列か日付のフィールドの空の文字列）に違反があるグラフでは、検証が前段の違反だけを返すので、出るのもそれだけになる。

- 誤りの `message` は `<契約名>: <ID> (<パス>): <sara-core の文>` にする。ID が複数あれば空白で並べる。パスは絶対パスで、ファイルが
  分かるときだけ添える。ID の無い違反では ID を省く。ID もファイルも無い違反では `<契約名>: <sara-core の文>` にする
- 誤りの `detail` には、契約名の `contract` と、ファイルが分かるときはその絶対パスの `path` を置く

設定ファイルを読めた実行は、4 つのどの誤りで終わるときも `info` の `configFile` を記録する。

## 出典

根拠の決定は次の ADR が持つ。

- [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](../adr/cli-split-into-role-modules-combined-by-subcommands.md)
- [gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](../adr/gap-info-sections-and-reach-in-result-info-not-items.md)
- [gap と fresh の結果の item と、fresh が添える上流は、ID の順に並べる](../adr/gap-and-fresh-items-ordered-by-id.md)
- [有効な risk を持たない品質特性は、モデルの enum の順に並べる](../adr/quality-characteristics-without-risk-in-enum-order.md)
- [構造の契約の sara check の項目に違反するグラフでは、gap・fresh・verify が処理を始めずに終える](../adr/sara-check-violations-stop-gap-fresh-and-verify.md)
- [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](../adr/scan-skips-fail-check-and-block-graph-commands.md)
- [gap の到達率を連鎖の到達と分母の数え方で定め、exit code には効かせない](../adr/gap-reach-ratios-defined-by-chain-follows-and-satisfies.md)
- [グラフを読むサブコマンドはコミットした model.yaml を読まず、設定から組み立てたモデルを install する](../adr/graph-commands-install-model-built-from-config.md)
- [契約の関数は強さを持たない指摘の列を返し、強さは呼ぶ側が付ける](../adr/contract-functions-return-findings-without-strength.md)
- [gap は item が 0 件のグラフでも、対象外に宣言していない品質特性を報告する](../adr/gap-reports-characteristics-on-graph-without-items.md)
- [gap の text 出力は、item のあとに情報の一覧と到達率を result.info のキーと同じ見出しで出す](../adr/gap-text-shows-info-sections-after-items.md)
- [gap は sara check の項目の違反のすべてを、違反 1 つにつき E_INPUT の誤り 1 つで出す](../adr/gap-reports-every-sara-check-violation-as-input-error.md)
- [info のキーのキャメルケースの綴りは、トップレベルの info に置く暗黙の入力の記録に限る](../adr/implicit-input-info-keys-in-camel-case.md)
