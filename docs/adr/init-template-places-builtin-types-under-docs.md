---
id: "ADR-323d21b0-a305-408a-b019-d3775c59a3c0"
type: adr
name: "init の雛形は組み込みの 10 型を docs の下に置き、区分を general の 1 つにし、省けるキーを例のコメントで示す"
description: "init が書く mitodoke.yaml は組み込みの 10 型の置き場所を docs の下に英語の題で置き、テストの区分を general の 1 つ、solution の間隔を 90 日にし、省けるキーは英語のコメントの例で示し、書き換えずに model が読める。"
section: commands
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-ba6cb998-94a0-4806-bd9a-db9a83484991"
  - "DSG-ba614ade-8866-4b49-9568-02e476dd8c4b"
references:
  - "ADR-08714a6d-aa8c-40df-8d09-553879930a59"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T14:25:04+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:24+09:00"
---
# init の雛形は組み込みの 10 型を docs の下に置き、区分を general の 1 つにし、省けるキーを例のコメントで示す

- ステータス: stable
- 日付: 2026-12-15
- 関連: [init が作る設定ファイルは、solution の stale_after の間隔を 90 日にする](init-sets-solution-interval-to-90-days.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

`init` は初期の `mitodoke.yaml` だけを作り、そのファイルは `solution` の `stale_after` の間隔を 90 日にすると決めている。組み込みの 10 型の置き場所は必須で既定を持たず、区分の一覧は空にできない。雛形のほかの中身は決まっていなかった。

## 決定

`init` が書く `mitodoke.yaml` は、次の値を持つ。

- `locations`: 組み込みの 10 型を `docs/` の下に、英語の題で置く（`solution`: `docs/solution`・Solution、`use_case`: `docs/use-cases`・Use cases、`requirement`: `docs/requirements`・Requirements、`design`: `docs/design`・Design、`quality`: `docs/quality`・Quality、`test_plan`: `docs/test-plan`・Test plan、`infrastructure`: `docs/infrastructure`・Infrastructure、`risk`: `docs/risks`・Risks、`adr`: `docs/adr`・Architecture decision records、`ubiquitous_term`: `docs/ubiquitous-language`・Ubiquitous language）
- `test_categories`: `general` の 1 つ
- `stale_after_days`: `solution: 90`
- 省けるキーは値として書かず、書き方の例を英語のコメントで添える

雛形は、書き換えずに `mitodoke model` が読める設定にする。

## 根拠

作った直後の設定が不正な設定だと、最初の実行が誤りで終わる。省けるキーをコメントの例にすれば、書き方を示しつつ、値を決めていないキーを設定に残さない。

## 棄却した代替案

### 区分の一覧を空にする

作った直後の設定が不正な設定になり、最初の実行が誤りで終わる。
