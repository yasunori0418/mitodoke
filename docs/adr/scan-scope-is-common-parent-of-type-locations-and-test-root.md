---
id: "ADR-0b3052b6-15c4-4225-89a1-2d8b14f81cb8"
type: adr
name: "走査の範囲は、型ごとの置き場所とテストの置き場所のすべてを含む最も深いディレクトリ 1 つにする"
description: "mitodoke が読むディレクトリは、設定が持つ型ごとの置き場所とテストの置き場所 docs/test のすべてを含む最も深いディレクトリ 1 つにし、設定に別の項目を設けない。"
section: model-config
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "REQ-5c52b41a-9015-4c68-8143-b813f13064fa"
  - "REQ-76368939-a62b-47cb-b334-8bd7d7ee8389"
supersedes:
  - "ADR-15d8ca44-09be-48e0-8e3f-6cebe4837843"
references:
  - "ADR-f900c722-23d9-4dcb-8407-97b4eb98b92a"
  - "ADR-8ccd8cb0-a889-4e9a-8d98-983ce02c0e65"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:27:09+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:00+09:00"
---
# 走査の範囲は、型ごとの置き場所とテストの置き場所のすべてを含む最も深いディレクトリ 1 つにする

- ステータス: stable
- 日付: 2026-12-20
- 関連: [型と置き場所の一致を構造の契約にし、型ごとの置き場所を設定に持つ](type-location-match-is-structural-contract.md), [型ごとの置き場所は組み込みの 10 型に必須にして既定を持たず、テスト系の型の置き場所と規則に反するパスと入れ子を拒む](type-locations-required-without-defaults-and-not-nested.md), [生成する sara.toml は、model.yaml の場所・走査の範囲・既定の強さの check と合否が揃う検証の設定の 3 つだけを持つ](sara-toml-holds-scan-scope-and-validation-matching-default-strengths.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。走査の範囲は、型ごとの置き場所のすべてを含む最も深いディレクトリ 1 つにする ADR を書き直した

## 背景

mitodoke は sara-core にディレクトリを読ませて item のグラフを作る。設定ファイルは型ごとの置き場所を持ち、
mitodoke は item の置き場所がその型の置き場所と一致することを構造の契約として確かめる。test_condition と
test_case の置き場所は設定に書かず、`docs/test` の下に固定している。

読むディレクトリ（走査の範囲）をこれらの置き場所から導くとしても、導き方は 2 通りある。それぞれの置き場所の
ディレクトリだけを読む（置き場所の和）か、すべての置き場所を含むディレクトリを 1 つ読む（置き場所の共通の親）
かである。どちらにするかで、どの型の置き場所でもないディレクトリに置いた item を読むかが変わる。

## 決定

走査の範囲は、設定が持つ型ごとの置き場所と、テストの置き場所 `docs/test` のすべてを含む、最も深い
ディレクトリ（共通の親）の 1 つにする。設定に、走査の範囲のための別の項目は設けない。

生成する sara.toml の `repositories.paths` をこの範囲に揃えることは、
[生成する sara.toml は、model.yaml の場所・走査の範囲・既定の強さの check と合否が揃う検証の設定の 3 つだけを持つ](sara-toml-holds-scan-scope-and-validation-matching-default-strengths.md) が決める。

## 根拠

共通の親を読めば、その下にある、どの型の置き場所でもないディレクトリに置いた item も読まれ、型と置き場所の
不一致として報告される。frontmatter の無いファイルは item として読まれないので、範囲を広げても item でない文書が item に
数えられることはない。範囲を置き場所から導けば、置き場所と食い違う範囲を書くことができない。

`docs/test` を含めないと、型ごとの置き場所がすべて `docs` の外にある設定で、test_condition と test_case が
読まれない。

## 棄却した代替案

### 置き場所の和にする

それぞれの置き場所のディレクトリだけを読む案。どの型の置き場所でもないディレクトリに置いた item が、誰にも
知らされずに検査の対象から外れるので採らない。

### 走査の範囲を設定の独立した項目にする

走査の範囲を、型ごとの置き場所とは別の設定の項目に書く案。置き場所と食い違う値を書けるようになり、置き場所の
外の item を読むか読まないかという、新しい未定の点が生まれるので採らない。

### 設定に文書の根を 1 つ持たせる

設定に、文書を置くディレクトリの根を 1 つ書かせる案。型ごとの置き場所と根の 2 か所に同じ情報を書くことに
なり、食い違ったときの規則が要るので採らない。
