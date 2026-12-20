---
id: "ADR-c737be5b-39b9-4cf8-86e6-0d6d8a2312a6"
type: adr
name: "型ごとの置き場所は組み込みの 10 型に必須にして既定を持たず、テスト系の型の置き場所と規則に反するパスと入れ子を拒む"
description: "型ごとの置き場所は test_condition と test_case を除く組み込みの 10 型に必須にして既定を持たず、テスト系の 2 型の置き場所、規則に反するパス、別の置き場所やテストの置き場所と入れ子になるパスを拒み、走査の範囲にテストの置き場所を含める。"
section: model-config
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-5c52b41a-9015-4c68-8143-b813f13064fa"
  - "REQ-76368939-a62b-47cb-b334-8bd7d7ee8389"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
references:
  - "ADR-f900c722-23d9-4dcb-8407-97b4eb98b92a"
  - "ADR-0b3052b6-15c4-4225-89a1-2d8b14f81cb8"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:13:49+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:55+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:27:18+09:00"
---
# 型ごとの置き場所は組み込みの 10 型に必須にして既定を持たず、テスト系の型の置き場所と規則に反するパスと入れ子を拒む

- ステータス: stable
- 日付: 2026-12-15
- 関連: [型と置き場所の一致を構造の契約にし、型ごとの置き場所を設定に持つ](type-location-match-is-structural-contract.md), [走査の範囲は、型ごとの置き場所とテストの置き場所のすべてを含む最も深いディレクトリ 1 つにする](scan-scope-is-common-parent-of-type-locations-and-test-root.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

型ごとの置き場所は設定に持ち、型と置き場所の一致を構造の契約にすると決めている。走査の範囲は、型ごとの置き場所のすべてを含む最も深いディレクトリ 1 つにする。test_condition と test_case の置き場所は `docs/test/<区分>/` に固定している。どの型が置き場所を必須にするか、既定の置き場所を持つか、どんなパスを拒むかは決まっていなかった。

## 決定

型ごとの置き場所は、型の名前から `path` と `title`（その型の index.md の題）への対応にする。

- test_condition と test_case を除く組み込みの 10 型は必須で、既定の置き場所は持たない。独自の型は任意
- test_condition と test_case の置き場所を書いた設定は拒む
- `path` は設定ファイルのあるディレクトリからの相対パスで書く。空のパス、絶対パス、`..` を含むパス、2 つの型で同じになるパス、`docs/test` かその下になるパス、空の `title` を拒む
- ある型の置き場所が、別の型の置き場所かテストの置き場所 `docs/test` の親になる設定を拒む
- 走査の範囲は、型ごとの置き場所と `docs/test` のすべてを含む最も深いディレクトリにする

## 根拠

既定の置き場所を持たなければ、置き場所の値の出どころは設定ファイルだけになる。`docs/test` を走査の範囲に含めないと、置き場所がすべて `docs` の外にある設定で test_condition と test_case が読まれない。入れ子を許すと、下の置き場所の item が上の型の置き場所にも入り、型と置き場所の一致を判定できなくなる。

## 棄却した代替案

### 省いた型はコードが持つ既定の置き場所を使う

既定の値の置き場所が、`init` の雛形とコードの 2 か所になる。

### 入れ子を拒まず、検査の契約に任せる

型と置き場所の一致を判定できない設定を受け付けることになる。
