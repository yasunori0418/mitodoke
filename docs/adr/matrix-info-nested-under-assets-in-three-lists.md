---
id: "ADR-5c810420-0a9c-41a8-a7a2-704571566ba2"
type: adr
name: "matrix の result.info は、3 つの一覧に test_case から risk までを入れ子で持つ"
description: "matrix の result.info は assets・excluded_assets・test_cases_without_asset の 3 つの一覧を持ち、test_case・test_condition・risk を入れ子にし、有効な test_case をどれか 1 つの一覧に 1 回だけ載せる。"
section: json-output
status: stable
sources:
  - id: "issue-392"
    resource: "https://github.com/yasunori0418/mitodoke/issues/392"
    title: "epic: matrix を実装する（#356 から分離した epic）"
justifies:
  - "REQ-815ed66d-90b4-46ea-8c8c-d381052d9a03"
references:
  - "ADR-7c1cfd7b-415d-4462-82b2-7ef2bcade5a9"
  - "ADR-d109187f-d4dc-4191-a2ca-7dcf785d26fc"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:25:38+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:35:56+09:00"
---
# matrix の result.info は、3 つの一覧に test_case から risk までを入れ子で持つ

- ステータス: stable
- 日付: 2026-12-29
- 関連: [matrix の対応表は item にせず result.info に置く](matrix-table-in-result-info-with-empty-items.md), [matrix は、対応の付かない資産と test_case も出し、exit code を変えない](matrix-shows-unmatched-assets-and-test-cases.md), GitHub Issue #392
- 起点: issue #392 の計画の grilling（2026-12-29）で確定

## 背景

`matrix` は、対応の付かない test_case と設定で外した資産も含めて、対応表を `result.info` に出す。1 つの資産に test_case が、1 つの test_case に
test_condition が、1 つの test_condition に risk が、それぞれいくつも対応しうる。この対応をどの形で表すかは決まっていなかった。

## 決定

- `result.info` に、`assets`（設定で外していない資産）・`excluded_assets`（設定の除外）・`test_cases_without_asset`（一覧に無い資産を指す
  test_case）の 3 つの一覧を置く
- 資産の下に test_case、その下に test_condition、その下に risk を入れ子で持つ
- 有効な test_case は、どれか 1 つの一覧にちょうど 1 回載る

要素のキーと並びは [matrix は、テスト資産ごとに test_case・test_condition・risk を並べ、対応の付かない資産と test_case も出す](../requirements/matrix-lists-test-cases-conditions-and-risks-per-asset.md) が持つ。

## 根拠

入れ子にすれば、どの test_condition がどの risk に対応するかが、組み立て直さずに読める。test_case の無い資産は、空の配列で表せる。

除外の一覧にも test_case を持たせれば、外した資産を指す test_case が、どの一覧にも載らずに消えることが無い。

## 棄却した代替案

### 資産・test_case・test_condition・risk の 4 つ組の平らな配列にする

test_case の無い資産や risk の無い test_condition を、空の欄の行で表すことになる。同じ資産と test_case が行ごとに繰り返され、読む側が
対応を組み立て直すことになる。

### test_case の置き場所の区分ごとの表にする

test_case の無い資産には区分が無く、置き場所が決まらない。区分で分ける処理は、`--json` を読む側でできる。
