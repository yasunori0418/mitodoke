---
id: "ADR-270b0b46-232c-41a9-a3cf-549880554af3"
type: adr
name: "test_condition に、テストケースへ展開するテスト設計の技法を technique で持たせる"
description: "test_condition に、因子の表を持つ 6 つの技法から 1 つを選ぶ任意の enum の technique を足し、technique を持たない test_condition は報告しない。"
section: risk-test-defect
status: stable
sources:
  - id: "issue-113"
    resource: "https://github.com/yasunori0418/mitodoke/issues/113"
    title: "epic: test_condition にテスト設計の技法を表すフィールドを加える — technique と対の JSON、その検査"
origin: "issue #113 の grilling（2026-11-29）で確定"
justifies:
  - "QA-d40ee9e1-0c84-415c-bd3b-ea3c590d4f97"
references:
  - "ADR-ca30f8a4-06a3-437f-8d72-8d13a007c580"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T12:24:08+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:14:46+09:00"
---
# test_condition に、テストケースへ展開するテスト設計の技法を technique で持たせる

- ステータス: stable
- 日付: 2026-11-29
- 関連: [test_condition に、人が最終的に判断する理由の human_judgement を持たせる](test-condition-human-judgement.md), [テスト設計の因子を、test_condition と同じ slug の対の JSON に置く](test-design-factors-in-paired-json.md), GitHub Issue #113, `docs/model.yaml`
- 起点: issue #113 の grilling（2026-11-29）で確定

## 背景

`test_condition` を起こす前に、その条件をどのテスト設計の技法でテストケースへ展開するかを、モデルで
表せるようにする必要がある。`test_condition` を起こしたあとでフィールドを加えると、起こした item をすべて
書き直すことになる。型は 12 のまま増やさない。

## 決定

- `test_condition` に任意の enum の `technique` を加える。「この条件をこの技法で展開する」という予定の
  宣言として読む
- 値は次の 6 つとする。名前は ISTQB の技法名に合わせ、ISTQB の外からは CFD 法だけを採る

  | 値 | 技法名（出典） |
  |---|---|
  | `equivalence_partitioning` | 同値分割法（ISTQB CTFL 4.2.1） |
  | `boundary_value_analysis` | 境界値分析（ISTQB CTFL 4.2.2） |
  | `decision_table` | デシジョンテーブルテスト（ISTQB CTFL 4.2.3、CTAL-TA 3.3） |
  | `state_transition` | 状態遷移テスト（ISTQB CTFL 4.2.4、CTAL-TA 3.2） |
  | `combinatorial` | 組み合わせテスト（ISTQB CTAL-TA 3.1） |
  | `cfd` | CFD 法（ISTQB の外。松尾谷徹） |

- `technique` は 1 つの値だけを持ち、`human_judgement` の有無に関わらず書ける。2 つの技法で展開したい
  条件は `test_condition` を分ける。`risk` の `quality_characteristic` と同じ扱いにする
- `technique` を持たない `test_condition` は `sara-gap` で報告しない

## 根拠

`test_case` より先に起こす `test_condition` に置けば、テストコードができる前に展開の予定を書ける。1 つの
条件から展開した複数の `test_case` に、同じ値を重ねて書かずに済む。

値を因子の表を持つ技法に限るのは、因子を対の JSON に書くためである。値を 1 つに限ると、sara の enum で
綴りの誤りを `sara check` が検出でき、1 つの `test_condition` に対の JSON が 1 つで済む。人が合否を判断する
条件でも、因子の表から手順書のケースを展開することがあるので、`human_judgement` を持つ `test_condition` にも
書けるようにする。

## 棄却した代替案

### `test_case` に置く

`test_case` は `resource` が必須で、テストコードができるまで起こせない。先に起こす `test_condition` に技法が
載らない。また、1 つの条件から展開した複数の `test_case` に、同じ値を重ねて書くことになる。

### ホワイトボックスの技法と経験ベースの技法も値にする

因子の表を持たず、対の JSON に書くものが無い。

### ドメインテスト、CRUD テスト、シナリオベースドテスト、メタモルフィックテスト、ランダムテストも今入れる

使う `test_condition` がまだ無い。値は後から加えても、今ある item と JSON を書き直さずに済む。

### 必須にして none のような値を加える

6 つのどれにも当たらない条件が書けなくなる。none を加えると、値が技法を表さなくなる。

### 任意で複数の値を持たせる（text のリスト）

sara ではリストの値を enum に限れず、綴りの誤りを `sara check` で検出できない。また、1 つの
`test_condition` に対の JSON が複数要り、slug と JSON の 1 対 1 が崩れる。

### `human_judgement` を持つ `test_condition` には書かせない

人が合否を判断する条件でも、因子の表から手順書のケースを展開することがある。

### `technique` を持たない `test_condition` を情報の節として一覧にする

`technique` は任意で、欠けではないものが一覧に並ぶ。件数を減らすために、合わない `technique` を書く動機が
生まれる。
