---
id: "ADR-747db141-97b8-493a-b4db-52ce99aab64c"
type: adr
name: "省けるキーの空の値は省いたときと同じに扱い、言語の値と間隔の日数の規則に反する設定を拒む"
description: "省けるキーの空の値は省いたときと同じに扱い、中身が空の設定ファイルを拒み、言語の値を英小文字・数字・アンダースコアの重ならない空でない文字列に、間隔を既知の型の 1 以上の整数に限り、用語の別言語の名前は任意の text のフィールドにする。"
section: model-config
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-26df91d3-8166-4192-9b78-7b4b82c306c8"
  - "REQ-ade865fa-90ea-43c3-b504-4566bb9582ae"
  - "REQ-f27d4510-f215-403e-beda-b39fa824e368"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
references:
  - "ADR-3d1a66d2-7abd-4afb-a2d6-25510b52fd2d"
  - "ADR-d452ba06-b99d-4ac8-8b8f-cd20a2a51baf"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:13+09:00"
---
# 省けるキーの空の値は省いたときと同じに扱い、言語の値と間隔の日数の規則に反する設定を拒む

- ステータス: stable
- 日付: 2026-12-15
- 関連: [用語の別言語の名前は、設定で選んだ言語ごとのフィールドに持つ](term-name-fields-generated-per-configured-language.md), [区分の一覧は空でなく重複せず、どの値もディレクトリの名前 1 つとして使えるものに限る](test-category-list-shape-validated.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

設定のキーには、省けるもの（`sections`・`term_languages`・`risk_matrix`・`stale_after_days`・`custom`・`propagating_relations`）がある。省いたときと空の値のときの扱い、言語の値に使える文字、間隔の日数の値の範囲は決まっていなかった。対象外の品質特性の宣言の要件は、宣言が無いときと空のときを同じに扱う。

## 決定

省けるキーは、空の値を省いたときと同じに扱う。

- `sections` の中で値の列が空の型も、書いていない型と同じに扱う
- 中身が空の設定ファイルは、必須のキーが無い設定として拒む
- 言語の値は、英小文字・数字・アンダースコアだけの空でない文字列にし、重なる値を拒む。言語ごとに生成する `name_<言語>` は任意の text のフィールドにする
- `stale_after` の間隔は型の名前から 1 以上の整数への対応にし、モデルに無い型の名前、0 以下の値、整数でない値を拒む

## 根拠

空の値を省いたときと同じにすれば、対象外の品質特性の宣言の要件と揃う。言語の値はフィールドの名前の一部になるので、空にせず、フィールドの名前に使える文字に限る。間隔は日数なので、0 以下の値と整数でない値は意味を持たない。

## 棄却した代替案

### 省けるキーの空の値を拒む

対象外の品質特性の宣言の要件（宣言が無いときと空のときは対象外にしない）と揃わない。
