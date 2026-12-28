---
id: "ADR-6afdbfb8-3740-4f2d-86ff-15623e34d943"
type: adr
name: "model は model.yaml と sara.toml を設定ファイルのあるディレクトリの直下に書き、中のパスをそこからの相対パスにする"
description: "model は model.yaml と sara.toml を設定ファイルのあるディレクトリの直下にその名前で書き、置き場所を変えるキーは設けず、sara.toml の中のパスはそのディレクトリからの相対パスにする。"
section: model-config
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-76368939-a62b-47cb-b334-8bd7d7ee8389"
  - "DSG-ba614ade-8866-4b49-9568-02e476dd8c4b"
supersedes:
  - "ADR-389f3678-962c-4912-93a3-11f980c65a7f"
references:
  - "ADR-8ccd8cb0-a889-4e9a-8d98-983ce02c0e65"
  - "ADR-0b3052b6-15c4-4225-89a1-2d8b14f81cb8"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:17+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:42+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:22+09:00"
---
# model は model.yaml と sara.toml を設定ファイルのあるディレクトリの直下に書き、中のパスをそこからの相対パスにする

- ステータス: stable
- 日付: 2026-12-15
- 関連: [生成する sara.toml は、model.yaml の場所・走査の範囲・既定の強さの check と合否が揃う検証の設定の 3 つだけを持つ](sara-toml-holds-scan-scope-and-validation-matching-default-strengths.md), [走査の範囲は、型ごとの置き場所とテストの置き場所のすべてを含む最も深いディレクトリ 1 つにする](scan-scope-is-common-parent-of-type-locations-and-test-root.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

model.yaml と sara.toml は設定ファイルから生成してコミットすると決めている。sara の CLI は sara.toml を作業ディレクトリから探し、中のパスも作業ディレクトリから解決する。生成物の置き場所は決まっていなかった。

## 決定

`model` は、model.yaml と sara.toml を、設定ファイルのあるディレクトリの直下に `model.yaml`・`sara.toml` の名前で書く。

- 置き場所を変えるキーは設けない
- sara.toml の中のパスは、そのディレクトリからの相対パスで書く

## 根拠

生成物を設定ファイルと同じディレクトリに置けば、`mitodoke` と `sara` を同じディレクトリで実行でき、sara.toml の中の相対パスがそのまま解決される。

## 棄却した代替案

### 置き場所を設定のキーで決める

決める理由のある製品が見当たらず、キーが 1 つ増える。

### 走査の範囲（共通の親）の下に置く

置き場所の表を変えると生成物の場所が動き、古いファイルが残る。
