---
id: "DSG-fb00686c-ba52-48e9-8d33-15a7e0dfa857"
type: design
name: "matrix は一覧の重複を確かめてから、資産ごとに test_case と risk までをたどり、対応表を result.info と text に出す"
description: "matrix の引数と処理の順、テスト資産と test_case・test_condition・risk の対応の付け方、外へ公開する関数と型、重複したテスト資産を含む誤りの文と共通コードを決める"
section: product-scope
status: stable
satisfies:
  - "REQ-815ed66d-90b4-46ea-8c8c-d381052d9a03"
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
  - "REQ-d97dc7f2-36d9-4677-ab39-5cae92843bc5"
depends_on:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
  - "DSG-4e5433cd-56bb-4008-a16b-f42f236f19c4"
  - "DSG-9b364233-91e6-4230-a7a4-f67ea532dfb5"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:44:23+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:37:10+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:15+09:00"
---
# matrix は一覧の重複を確かめてから、資産ごとに test_case と risk までをたどり、対応表を result.info と text に出す

## 設計

サブコマンド `matrix` のモジュール `src/matrix.rs` が、item とテスト資産の一覧を読んで対応表を作る手順と、公開の関数と型と誤りを決める。
対応表に載せるもの、`result.info` と text の形は
[matrix は、テスト資産ごとに test_case・test_condition・risk を並べ、対応の付かない資産と test_case も出す](../requirements/matrix-lists-test-cases-conditions-and-risks-per-asset.md) が、
一覧の読み方は [テスト資産の一覧を設定の出どころから読み、行と種別を確かめて 1 つにまとめ、誤りをすべて返す](test-asset-inventory-read-from-configured-sources.md) が、
エンベロープの形は [結果エンベロープを outturn のモジュールで組み立てる](result-envelope-assembly.md) が持つ。この設計の表に無い関数と型は、
モジュールの外へ公開しない。

### 引数

形は `mitodoke matrix` とし、共通の `--json`・`--config`・`--help` だけを受け付ける。固有のオプションと位置の引数は持たない。
使い方の文は `List the test cases, test conditions and risks behind each test asset` にする。

### 処理の順

`run` は 2 番目から始め、誤りがあれば、その段で exit code 2 で終える。

| 順 | 処理 | 使う関数 | 止める誤り |
|---|---|---|---|
| 1 | 設定ファイルを選ぶ（`src/cli.rs` が呼ぶ） | `config::locate` | 設定ファイルが無い |
| 2 | 設定を読んで検証し、モデルを組み立て、item を読む | `generate::prepare`、`load::load` | 不正な設定、モデルと読み込みの誤り |
| 3 | 読み飛ばしが無いことを確かめる | `load::readable` | 読み飛ばし |
| 4 | 検証せずにグラフを組み立てる | `Loaded::unchecked_graph` | 想定外の誤り（`LoadError::Internal`） |
| 5 | テスト資産の一覧を読む | `inventory::read` | 一覧の誤り |
| 6 | 一覧に重複が無いことを確かめる | 非公開の関数 | 重複 |
| 7 | 辺を引き、対応表を `MatrixInfo` にする | `DocGraph::links`、`contract::file_of` | なし |

- `load::conforming` は通さない。「`sara check`」の項目の違反があっても、検証の前段の違反（ID の重複と、必須のフィールドの空の値）が
  あっても、止めずに 5 番目へ進む
- 読み飛ばしがあれば 3 番目で終わるので、一覧のファイルを読まず、列挙のコマンドも実行しない
- 重複は、`TestAsset` の `sources` が 2 つ以上あることで判定する。設定の除外を当てる前の一覧に当てるので、外した資産の重複でも止まる
- 一覧の誤りがあれば 5 番目で終わり、重複は調べない
- ファイルは書かない

### 対応の付け方

対応表に使う文書は、型が test_case・test_condition・risk のどれかで、`LoadedDoc::is_active` が真のものだけである。

test_case と資産は、test_case の `resource` と資産識別子を、書かれたままの文字列で比べて対応させる。有効な test_case 1 本ごとに次の順に
見て、最初に当たる 1 か所へ載せる。

1. 設定の除外の `resource` と同じなら、`excluded_assets` のその除外の要素。外した資産が一覧に無くてもここに載せる
2. 一覧の資産の資産識別子と同じなら、`assets` のその資産の要素
3. どちらにも無ければ、`test_cases_without_asset` の要素。`resource` が空の文字列の test_case もここに入る

test_condition と risk は、`DocGraph::links` で `covers` と `mitigates` の辺を 1 度ずつ引いて得る。

- `links` は、逆の relation で書いた辺を同じ向きに揃え、重複を除いて返す。どちらの側に書いた辺も、両側に書いた辺も、1 本として数える
- 辺は張る側と先の両方を型で絞る。`covers` は test_case から test_condition、`mitigates` は test_condition から risk への辺だけを使い、
  ほかの型の文書につながる辺は捨てる。先が有効でない辺も捨てる
- 無い ID を指す辺は、グラフに入らない。壊れた参照を持つ文書は、実在する先だけを持つ
- 辺は ID の単位で、文書の単位ではない。同じ ID の有効な文書が 2 つ以上あれば、どの文書にも同じ先を付け、先の側も同じ ID の
  有効な文書をすべて載せる
- `excluded_assets` は、設定に書いた順でなく、資産識別子の順に並べ替える。一覧は `inventory::read` が資産識別子の順で返すので、`assets` は
  その順のまま並べる
- 文書は、どの配列でも ID の順に並べ、同じ ID の中は `file` の順に並べる

対応表を作る非公開の型は、`DocGraph` でなく、`links` が返す ID の組の列を受ける。モデルは 1 つのプロセスで 1 度しか install できないので、
単体のテストがグラフを組み立てずに確かめられるようにするためである。

### 公開の関数と型

| ファイル | 項目 | 引数 | 戻り値・中身 |
|---|---|---|---|
| `src/matrix.rs` | `run` | `file: &ConfigFile` | `Result<MatrixInfo, MatrixError>` |
| `src/matrix.rs` | `MatrixError` | なし | 下の表の 5 つの variant |
| `src/matrix.rs` | `DuplicateAssetError` | なし | `assets: Vec<DuplicateAsset>`（重複のすべて。資産識別子の順） |
| `src/matrix.rs` | `DuplicateAsset` | なし | `resource: String`、`sources: Vec<Source>`（その資産が出たすべての出どころ） |

結果を組み立てる `matrix_report` と、`MatrixInfo` とその要素の型は
[サブコマンドが共通に使うモジュールが外へ公開する関数と型](cli-common-module-surface.md) が、`unchecked_graph` と `links` は
[sara-core を呼ぶモジュールが包む関数と外へ渡す型](sara-core-module-surface.md) が持つ。

### 誤りの型と文と共通コード

| variant | 文 | 共通コード |
|---|---|---|
| `MatrixError::Generate(GenerateError)` | transparent | `GenerateError` の写しのまま |
| `MatrixError::Load(LoadError)` | transparent | `LoadError` の写しのまま |
| `MatrixError::Unreadable(UnreadableError)` | transparent | 読み飛ばしたファイルごとに `E_INPUT` |
| `MatrixError::Inventory(InventoryError)` | transparent | `InventoryError` の写しのまま（見つけた誤り 1 つを 1 つの誤りにする） |
| `MatrixError::Duplicate(DuplicateAssetError)` | transparent | 重複した資産ごとに `E_INPUT` |

重複した資産 1 つを誤り 1 つにし、資産識別子の順にすべて並べる。誤りの `message` は `DuplicateAsset` の文で、資産識別子とすべての
出どころを名指す。出どころは `Source` の文で、読んだ順に並べる。`detail` は置かない。

```text
`src/a.rs` is listed by test_asset_commands[0] (`sh`), test_asset_files[0] (/abs/list.tsv)
```

`DuplicateAssetError` の文は `<n> test assets are listed by more than one source` で、結果には出さず、写しは `assets` を使う。
`DuplicateAsset` は `DuplicateAssetError` の中身で、関数の戻り値の誤りにはしない。

設定ファイルを読めた実行は、どの誤りで終わるときも `info` の `configFile` を記録する。

### 単体のテスト

`src/matrix.rs` の単体のテストは、item と ID の組の列を渡して対応表の中身を確かめる。確かめるのは、行の中身、有効な test_case が 1 か所だけに
載ること、有効な item と型で絞ること、設定の除外の並び、同じ ID の文書の扱いと並び、重複のすべてが資産識別子の順に誤りに
入ることである。誤りの写しは `src/cli.rs` の、`--json` と text の組み立ては `src/outturn.rs` の単体のテストが確かめる。`run` の処理の順は
受け入れテストで確かめる。

## 出典

根拠の決定は次の ADR が持つ。

- [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](../adr/cli-split-into-role-modules-combined-by-subcommands.md)
- [matrix の引数は、共通の --json・--config・--help だけにする](../adr/matrix-takes-only-common-options.md)
- [グラフを読むサブコマンドはコミットした model.yaml を読まず、設定から組み立てたモデルを install する](../adr/graph-commands-install-model-built-from-config.md)
- [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](../adr/scan-skips-fail-check-and-block-graph-commands.md)
- [matrix は、検証の前段の違反があるグラフでも止めず、検証せずに組み立てたグラフで対応表を出す](../adr/matrix-runs-on-graph-with-prevalidation-violations.md)
- [matrix は、対応の付かない資産と test_case も出し、exit code を変えない](../adr/matrix-shows-unmatched-assets-and-test-cases.md)
- [matrix の対応表に載せる test_case・test_condition・risk は、有効なものだけにする](../adr/matrix-lists-only-active-items.md)
- [matrix は test_case から covers を、その先から mitigates を 1 つずつたどり、どちらの側に書いた辺も同じに数える](../adr/matrix-follows-one-covers-and-one-mitigates-edge.md)
- [matrix がたどる辺は、sara-core の対応表の生成を包まず、グラフの辺を relation ごとに引いて得る](../adr/matrix-edges-read-through-graph-links.md)
- [テスト資産の重複の判定は、設定で外す前の一覧に当てる](../adr/inventory-duplicates-judged-before-exclusion.md)
- [matrix はテスト資産の重複を、入力の誤りとして exit 2 で終える](../adr/matrix-duplicate-test-assets-exit-as-input-error.md)
- [matrix はテスト資産の重複のすべてを、資産 1 つにつき E_INPUT の誤り 1 つで出す](../adr/matrix-reports-every-duplicate-asset-as-input-error.md)
