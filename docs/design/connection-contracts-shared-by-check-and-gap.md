---
id: "DSG-9a4e8702-51dc-4336-8444-772f9c3c0d54"
type: design
name: "つながりの欠けの契約と到達率を契約のモジュールに置き、強さを持たない指摘を check と gap に返す"
description: "契約のモジュールの形と、つながりの欠けの 8 つの契約名・該当の条件・指摘の文、数える辺、免除の欄の読み方、情報の一覧と到達率、外へ公開する関数と型を決める"
section: product-scope
status: stable
satisfies:
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
depends_on:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-ba614ade-8866-4b49-9568-02e476dd8c4b"
  - "DSG-4e5433cd-56bb-4008-a16b-f42f236f19c4"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T14:13:39+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-23T23:45:23+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:42+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:45+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:25+09:00"
---
# つながりの欠けの契約と到達率を契約のモジュールに置き、強さを持たない指摘を check と gap に返す

## 設計

契約のモジュール（`src/contract/`）の形と、つながりの欠けの 8 つの契約、情報の一覧、到達率を決める。`check` と `gap` は、
同じ契約をこのモジュールの同じ実装で判定する。モジュールの役割と依存の向きは
[CLI のモジュールを役割で分け、依存の向きを決める](module-roles-and-dependency-direction.md) が持つ。この設計の表に無い関数と型は、モジュールの外へ公開しない。

| 役割 | ファイル |
|---|---|
| 契約のモジュールに共通の型と関数 | `src/contract/mod.rs` |
| つながりの欠けのモジュール | `src/contract/connection.rs` |

構造の契約のファイルは [構造の契約を契約のモジュールに置き、item 1 つで判定できる契約と、ほかの item かファイルが要る契約に分ける](structural-contracts-judged-per-item-or-on-whole-graph.md) が、見直しの義務のファイルは
[見直しの義務の 6 つの契約を契約のモジュールに置き、基準の側の内容は決まった回数の git で読んで、check と fresh に同じ指摘を返す](review-obligation-contracts-shared-by-check-and-fresh.md) が持つ。

### 契約の関数

- 契約 1 つを、非公開の関数 1 つで持つ。公開の `violations` は、8 つの契約の関数の結果を下の表の順に並べて返す
- 契約の関数は、設定の宣言と読み込んだ item と辺を受けて、契約名・対象・指摘の文を持つ `Violation` の列を返す
- 契約のモジュールは強さを持たない。強さの既定値も置かない。呼ぶ側が `Violation::into_item` に強さを渡し、結果の item に
  する。`gap` は一律に失敗を、`check` は強さの設定から決めた強さを渡す
- item と強さの型は、outturn のモジュールの `ResultItem` と `Strength` を使う。`kind` とコードは、outturn のモジュールが
  契約名から作る

### つながりの欠けの 8 つの契約

| 順 | 契約名 | 該当 | 指摘の文 |
|---|---|---|---|
| 1 | `uncovered_test_condition` | test_case に `covers` されない test_condition | `is not covered by an active test_case` |
| 2 | `unmitigated_risk` | test_condition に `mitigates` されない risk | `is not mitigated by an active test_condition` |
| 3 | `unthreatened_requirement` | risk に `threatens` されず、`risk_exempt` を持たない requirement | `is not threatened by an active risk and has no risk_exempt` |
| 4 | `unsatisfied_quality` | infrastructure に `satisfies` されず、`infrastructure_exempt` を持たない quality | `is not satisfied by an active infrastructure and has no infrastructure_exempt` |
| 5 | `use_case_without_requirement` | requirement に `derives_from` されない use_case | `has no active requirement` |
| 6 | `requirement_under_deprecated_use_case` | `derives_from` の先を 1 つ以上持ち、そのすべてが `deprecated` の use_case である requirement | `derives only from deprecated use_cases` |
| 7 | `test_case_under_deprecated_test_plan` | `follows` の先を 1 つ以上持ち、そのすべてが `deprecated` の test_plan である test_case | `follows only deprecated test_plans` |
| 8 | `quality_characteristic_without_risk` | どの risk の `quality_characteristic` にも無く、設定で対象外に宣言していない品質特性 | `has no active risk and is not excluded in the config file` |

- 該当を調べるのは有効な item だけで、相手の item も有効なものだけを数える。有効かの判定は
  [ドキュメントグラフの読み込みを 1 つの結果にまとめる](unified-graph-loading.md) が持つ
- 6 番目と 7 番目は、親の use_case を持たない requirement と、`follows` を持たない test_case を該当にしない
- 1〜7 番目の契約の対象は文書で、契約の中では ID の順に並べる。8 番目の対象は品質特性の値で、9 つの品質特性の定数の順に並べる
- item が 0 件のグラフにも分岐を置かない。文書を対象にする契約は該当が無く、8 番目の契約は、対象外に宣言していない品質特性を
  すべて該当にする

### 数える辺

- 辺は `DocGraph::links` が返すものを使う。下流の item に書いた relation と、上流の item に逆の relation で書いた relation は、
  同じ向きの同じ辺になる
- 張る側が、上の表の名指す組み込みの型の有効な item である辺だけを数える。独自の型の item が組み込みの relation で張った辺は、
  欠けを埋めたことにしない
- 接続漏れの判定は sara-core の規則のままで、item 自身が書いた上流の relation を見る。上流の item の側にだけ辺を書き、自分では
  上流の relation を 1 つも書かない item は `orphan_item` の違反になる。同じ辺を両側に書くと `redundant_relationship` の違反に
  なる。どちらのグラフも、`gap` は契約を呼ぶ前に止める
- 型・relation・フィールドの名前と 9 つの品質特性は、組み込みの定義のモジュールの定数を使う

### 免除の欄と人が判断する印の欄

`risk_exempt`・`infrastructure_exempt`・`human_judgement` は、`Doc` が持つ文字列の値で判定する。長さ 0 の文字列と null は、欄を
持たないものとして扱う。空白だけの値は値として扱う。`risk_exempt: 5` のような文字列でない値は `Doc` が持たないので、欄を
持たないものになる。

### 情報の一覧と到達率

`summary` は、欠けに数えない 3 つの一覧と 3 つの到達率を返す。一覧は有効な文書を ID の順に並べる。

| 項目 | 中身 |
|---|---|
| `exempt` | `risk_exempt` を持つ requirement |
| `exempt_quality` | `infrastructure_exempt` を持つ quality |
| `human_judgement` | `human_judgement` を持つ test_condition |
| `requirement`・`test_plan`・`quality` | 型ごとの到達率 |

到達率の分母と分子の定義は [gap は、要件の無い要求、廃止した要求の下の要件、リスクを持たない品質特性を報告し、人が判断するテスト条件を一覧にする](../requirements/gap-reports-upstream-and-quality-characteristic-gaps.md) が
持つ。辺は「数える辺」と同じものを数え、契約の判定と同じ関数で読む。

### 公開の関数と型

| ファイル | 項目 | 引数 | 戻り値・中身 |
|---|---|---|---|
| `src/contract/mod.rs` | `Subject<'a>` | なし | 契約に反したもの。`Document(&'a LoadedDoc)`、`Value(&'static str)`、文書の ID で表せないファイルの `File(PathBuf)`（絶対パス）、テスト資産の `TestAsset(String)`（資産識別子） |
| `src/contract/mod.rs` | `Violation<'a>` | なし | 指摘 1 つ。`contract: &'static str`、`subject: Subject<'a>`、`message: String`、`upstreams: Vec<Upstream>`（再確認待ちの契約が添える上流。ほかの契約では空）を持つ |
| `src/contract/mod.rs` | `Violation::into_item` | `self`、`file: &ConfigFile`、`strength: Strength` | `Option<ResultItem>`（`File` のパスは、設定ファイルのあるディレクトリからの相対パスにする。その外のファイルは絶対パスのまま。`TestAsset` は、資産識別子を値に持つ `Target::Value` にする。`upstreams` は、順を保って `ResultItem` に渡す） |
| `src/contract/mod.rs` | `file_of` | `doc: &LoadedDoc`、`file: &ConfigFile` | `PathBuf`（設定ファイルのあるディレクトリからの相対パス。その外の文書は絶対パスのまま） |
| `src/contract/connection.rs` | `violations` | `config: &Config`、`docs: &'a [LoadedDoc]`、`graph: &DocGraph` | `Vec<Violation<'a>>` |
| `src/contract/connection.rs` | `summary` | `docs: &'a [LoadedDoc]`、`graph: &DocGraph` | `Summary<'a>` |
| `src/contract/connection.rs` | `Summary<'a>` | なし | `exempt`・`exempt_quality`・`human_judgement`（`Vec<&'a LoadedDoc>`）と、`requirement`・`test_plan`・`quality`（`Reach`） |
| `src/contract/connection.rs` | `Reach` | なし | `total: usize`（分母）、`reached: usize`（分子） |
| `src/contract/connection.rs` | `Reach::ratio` | `self` | `f64`（丸めない比。分母が 0 なら 1） |

8 つの契約名の一覧は、組み込みの定義のモジュールの `CONNECTION_CONTRACTS` が持つ。契約のモジュールは契約名を公開しない。

### 単体のテスト

`violations` と `summary` は、辺を ID の組の列にしてから非公開の関数に渡すだけにする。単体のテストは
`src/contract/connection.rs` に置き、手で組み立てた `LoadedDoc` と辺の列を非公開の関数に渡して、モデルを install せずに確かめる。
`into_item` と `file_of` は `gap` の受け入れテストで確かめる。`into_item` の `File` の分は `check` の受け入れテストで確かめる。
`Subject::TestAsset` の `into_item` も、`check` の受け入れテストで確かめる。

## 出典

根拠の決定は次の ADR が持つ。

- [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](../adr/cli-split-into-role-modules-combined-by-subcommands.md)
- [有効な item だけを gap・fresh・check の 1:1 で数え、構造の契約のほかの項目は deprecated の item にも働かせる](../adr/active-items-counted-in-gap-fresh-and-one-to-one.md)
- [構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、stale_after の欠けを空の値に限って列挙を閉じる](../adr/default-strength-with-closed-lists-and-stale-after-limited-to-empty-value.md)
- [risk_exempt・infrastructure_exempt・human_judgement の空の値は、欄を持たないものとして扱う](../adr/empty-exempt-and-judgement-values-treated-as-absent.md)
- [gap の到達率を連鎖の到達と分母の数え方で定め、exit code には効かせない](../adr/gap-reach-ratios-defined-by-chain-follows-and-satisfies.md)
- [有効な risk を持たない品質特性は、モデルの enum の順に並べる](../adr/quality-characteristics-without-risk-in-enum-order.md)
- [sara の検証の種類ごとに契約名を割り当て、kind とコードを契約名から導く](../adr/contract-name-per-sara-validation-kind.md)
- [つながりの欠けの契約名には、欠けを調べる型か品質特性の名前を入れる](../adr/connection-contracts-named-with-type-names.md)
- [契約の関数は強さを持たない指摘の列を返し、強さは呼ぶ側が付ける](../adr/contract-functions-return-findings-without-strength.md)
- [gap は上流と下流のどちらの item に書いた辺も同じに数える](../adr/gap-counts-edges-written-from-either-side.md)
- [gap は item が 0 件のグラフでも、対象外に宣言していない品質特性を報告する](../adr/gap-reports-characteristics-on-graph-without-items.md)
