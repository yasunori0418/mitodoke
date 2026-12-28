---
id: "ADR-60ca5c47-9768-4b12-815f-0f28fd891fda"
type: adr
name: "generated・verified・sources の中の、OKF の定義に無いキーを違反にしない"
description: "check は、generated と、verified と sources の要素の中にある、OKF の定義に無いキーを違反にしない。"
section: inspection
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-3fbd69bb-e638-40c2-b586-521e702b31d3"
references:
  - "ADR-19c08c83-6f43-476e-a051-b551b05d727b"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:09+09:00"
---
# generated・verified・sources の中の、OKF の定義に無いキーを違反にしない

- ステータス: stable
- 日付: 2026-12-25
- 関連: [宣言の無い frontmatter のキーを違反にし、その型を張り先に宣言した relation の逆向きの名前は受け付ける](undeclared-frontmatter-keys-per-type-allowing-inverse-relations.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

宣言の無い frontmatter のキーは構造の契約の違反になる。この契約が見るのは frontmatter の最も外側のキーで、`generated`・
`verified`・`sources` の値の中のキーをどう扱うかは決まっていなかった。

## 決定

`check` は、`generated` と、`verified` と `sources` の要素の中の、OKF の定義に無いキーを違反にしない。

## 根拠

OKF は、定義に無いキーを足すことを許している。

## 棄却した代替案

### 違反にする

要件に無い制約で、OKF より狭い。
