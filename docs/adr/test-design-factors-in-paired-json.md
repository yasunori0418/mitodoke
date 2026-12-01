---
id: "ADR-a32f9609-41df-4091-8cfd-c2481795179a"
type: adr
name: "テスト設計の因子を、test_condition と同じ slug の対の JSON に置く"
description: "technique を持つ test_condition の因子を、同じディレクトリの同じ slug の <slug>.test-design.json に、技法ごとに決めたキーで書き、形を 1 つの JSON Schema で定める。"
section: risk-test-defect
status: stable
sources:
  - id: "issue-113"
    resource: "https://github.com/yasunori0418/mitodoke/issues/113"
    title: "epic: test_condition にテスト設計の技法を表すフィールドを加える — technique と対の JSON、その検査"
origin: "issue #113 の grilling（2026-11-29）で確定"
justifies:
  - "QA-d40ee9e1-0c84-415c-bd3b-ea3c590d4f97"
  - "REQ-98f5e2b0-42ca-42b6-a52c-d29c60d0a436"
references:
  - "ADR-270b0b46-232c-41a9-a3cf-549880554af3"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T13:05:05+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:15:00+09:00"
---
# テスト設計の因子を、test_condition と同じ slug の対の JSON に置く

- ステータス: stable
- 日付: 2026-11-29
- 関連: [test_condition に、テストケースへ展開するテスト設計の技法を technique で持たせる](test-condition-technique.md), GitHub Issue #113, `dev/schemas/test-design.schema.json`
- 起点: issue #113 の grilling（2026-11-29）で確定

## 背景

[test_condition に、テストケースへ展開するテスト設計の技法を technique で持たせる](test-condition-technique.md)
で、`technique` の値を因子の表を持つ技法に限った。値の集合はこの限定に依るので、因子をどこにどの形で書くかも
同じ issue で決める必要がある。sara の型には入れ子のマップが無く、frontmatter では因子や遷移を表せない。

## 決定

- 因子は対の JSON に置く。`technique` を持つ `test_condition` の隣に、同じ slug の
  `docs/test/<区分>/<slug>.test-design.json` を置く。frontmatter には `technique` だけを残す
- JSON は `test_condition` の ID を持たない。対は同じディレクトリの同じ slug だけで決める
- JSON は `technique` の値で中身を見分け、共通のキーと技法ごとのキーを同じ階層に並べる。「?」を付けたもの
  以外は必須で、宣言していないキーは誤りにする

  共通のキーは次のとおり。

  | キー | 型 | 中身 |
  |---|---|---|
  | `technique` | 文字列 | 対の `test_condition` の `technique` と同じ値 |

  技法ごとのキーは次のとおり。

  | technique | キー | 型と中身 |
  |---|---|---|
  | `equivalence_partitioning` | `factors` | `{name, classes}` の配列。`classes` は `{name, valid}` の配列で、`valid` は真偽値 |
  | `boundary_value_analysis` | `factors` | `{name, min, max}` の配列。`min` と `max` は数値 |
  | `decision_table` | `conditions` | 条件の名前の配列 |
  | | `actions` | 動作の名前の配列 |
  | | `rules` | `{when, then}` の配列。`when` は条件の名前から `"Y"`・`"N"`・`"-"` への対応で、`"-"` は問わない。`then` は動作の名前の配列 |
  | `state_transition` | `states` | 状態の名前の配列 |
  | | `initial` | 初期状態の名前 |
  | | `events` | イベントの名前の配列 |
  | | `transitions` | `{from, event, to, guard?}` の配列。`guard` は文字列 |
  | `combinatorial` | `factors` | `{name, levels}` の配列。`levels` は水準の名前の配列 |
  | | `constraints` | 制約を書いた文字列の配列。空でもよい |
  | | `strength` | 2 以上の整数。2 ならペアワイズ |
  | `cfd` | `causes` | `{name, classes}` の配列。`classes` は `{name, kind}` の配列で、`kind` は `valid`・`invalid`・`other` |
  | | `effects` | `{name, valid}` の配列。`valid` は真偽値 |
  | | `flows` | `{path, effect}` の配列。`path` は評価の順に並べた `{cause, class}` の配列で、`effect` は結果の名前 |
  | | `coverage` | 規則を選ぶ基準を書いた文字列 |

- 配列は `combinatorial` の `constraints` を除いて空を誤りにする。名前の文字列も空を誤りにする。名前の文字列は、各要素の
  `name`、`initial`、`transitions` の `from`・`event`・`to`、`path` の `cause`・`class`、`flows` の `effect`、名前の配列の
  要素とする。`rules` の `when` のキー、`guard`、`coverage`、`constraints` の要素は含めない
- 形は JSON Schema の `dev/schemas/test-design.schema.json` の 1 ファイルで定める

## 根拠

sara は拡張子が `md` と `markdown` のファイルだけを item として読むので、隣に JSON があっても `sara check` は
成功する。JSON の名前に `.test-design` を挟むと、同じ slug の隣に別の用途の JSON を置く余地が残る。

`technique` で中身を見分けて同じ階層に並べる形は、Rust の enum を serde の内部タグで読む形に合う。宣言して
いないキーを誤りにするのは、frontmatter の宣言の無いキーを誤りにする決定と揃えるためである。

空の表と空の名前を誤りにするのは、JSON の欠けを失敗にする決定を、表が空の JSON で迂回させないためである。JSON の
欠けを失敗にするのは、因子の表を伴わない `technique` の宣言を残さないためで、空の表を通すとこの理由が成り立たない。

JSON が ID を持たなくても、Markdown とのずれは孤立した JSON と JSON の欠けの検査で検出できる。別の条件の
JSON を写して中身を直し忘れた場合も、技法が違えば `technique` の不一致で失敗する。

Schema を 1 ファイルにすると、共通のキーの定義が 1 か所で済む。置き場所を `docs/` でなく `dev/` にするのは、
Rust の型に置き換わる開発用の資産であるためである。

## 棄却した代替案

### `technique` のフィールドだけを決め、JSON は別の issue に分ける

`technique` の値の集合が「因子の表を持つ技法だけ」という JSON 側の決定に依っていて、フィールドだけでは値の
根拠を ADR に書けない。

### JSON の名前を `<slug>.json` にする

同じ slug の隣に別の用途の JSON を置く余地が無くなる。

### 共通のキーだけを決め、技法ごとのキーは Rust の型を決めるときに決める

それまでに書いた JSON の形がばらつき、Rust の型を決めたときに書き直しになる。

### 名前同士の照合（`transitions` の `from` が `states` にあるか、など）も bash で確かめる

照合は技法ごとに別のロジックになり、Rust に置き換わる bash の量が最も大きくなる。

### JSON にフル ID を持たせる

フル ID は frontmatter だけに書くという既存の決定と、`dev/tests/link-text.sh` の検査に衝突する。同じ技法の
JSON を直し忘れた場合だけのために、ID の置き場所の決定を変えることになる。

### Schema を技法ごとの 6 ファイルに分ける

共通のキーの定義が 6 か所に重なる。

### 因子の表と名前を空でも許す

表が空の JSON を置けば JSON の欠けの検査を通り、因子の表を伴わない `technique` の宣言が残る。
