---
id: "ADR-5a78f64f-d3ef-4c63-bb8e-7909a21c70c6"
type: adr
name: "new が書く frontmatter は、frontmatter の形、OKF のキーの形と値、OKF に重ねる制約の検査に違反しない"
description: "new が書く item の frontmatter は、check の構造の契約のうち relation の有無に依らない 3 つ（frontmatter の形、OKF のキーの形と値、OKF に重ねる制約）に違反しない。"
section: commands
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-9e6d6c12-4c70-42fe-a843-98f47bdb2b61"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:47:59+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:57+09:00"
---
# new が書く frontmatter は、frontmatter の形、OKF のキーの形と値、OKF に重ねる制約の検査に違反しない

- ステータス: stable
- 日付: 2026-12-09
- 関連: [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md), GitHub Issue #183
- 起点: issue #183 の仕分けの第 4 ラウンド（2026-12-09）で、写した契約テストの期待にだけある new の挙動を要件に起こすと決め、確定

## 背景

写した契約テストは、起票した 1 件だけのリポジトリで、グラフの検査が通ることを期待する。製品では、この検査は
`check` の構造の契約の 1 つの項目で、strict にするので接続漏れも違反になる。relation を持たない起票（たとえば
`covers` と `follows` の無い test_case）は、構造の契約のすべてを通るとは限らない。要件には、`new` が書いた
item が検査を通るという文が無かった。

## 決定

`new` が書く item の frontmatter は、`check` の構造の契約のうち、frontmatter の形、OKF のキーの形と値、
OKF に重ねる制約の 3 つに違反しない。受け入れテストは、`check` のこの 3 つの契約の結果で確かめる。

要件 [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md) に書く。構造の契約の項目は
[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../requirements/default-inspection-strength.md) が定める。

## 根拠

`new` が書いた frontmatter を `check` が失敗にする食い違いを、relation の有無に依らない 3 つの契約に絞って
防げる。

## 棄却した代替案

### 引き継がない

`generated` の形は別の要件で足りるとする案である。`generated` 以外の、オプションで渡した値の書き方が検査と
食い違っても、確かめる期待が無くなる。

### 「`new` が書いた item は `check` を通る」と書く

relation を持たない起票は、strict の検査の接続漏れや test_case の `covers`・`follows` の契約で失敗しうるので、
成り立たない文になる。
