---
id: "ADR-8d622d33-d655-4ed1-83df-f6b60b3874ef"
type: adr
name: "ADR は単独で覆せる決定ごとに 1 本にする"
description: "ADR には単独で覆せる 1 つの決定だけを書き、決定を変えるときは ADR を丸ごと置き換えられるようにする。"
section: authoring
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。ADR は単独で覆せる 1 つの決定だけを書く ADR を書き直した"
justifies:
  - "QA-6de13779-f0bc-4e47-8ffd-3d58de265762"
supersedes:
  - "ADR-1afa3a31-224d-492d-96d9-d3f6c9cb20cd"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T23:57:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:08:18+09:00"
---
# ADR は単独で覆せる決定ごとに 1 本にする

- ステータス: stable
- 日付: 2026-11-29
- 関連: [ADR は単独で覆せる 1 つの決定だけを書く](adr-one-decision-granularity.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。ADR は単独で覆せる 1 つの決定だけを書く ADR を書き直した

## 背景

1 本の ADR に複数の決定を束ねて書くと、後から 1 つの決定だけを変えるときに、元の ADR に改訂注記を
足して「この節だけが変わった」と示すしかない。注記が重なると、どの決定がいまも有効かは注記を順に
読んで組み立て直さないと分からなくなる。

## 決定

ADR には、単独で覆せる 1 つの決定だけを書く。決定を変えるときは、その ADR を丸ごと置き換えられる
ようにする。

判定の問いと分割の兆候の目安は、[ADR は 1 本に 1 つの決定を 4 節で書き、justifies は規範の形成に寄与した item へ張る](../quality/adr-one-decision-four-sections-justifies-by-contribution.md) が持つ。

## 根拠

1 本に 1 決定なら、決定を変えるときに ADR を丸ごと置き換えられる。部分改訂の注記が要らなくなり、
有効な ADR の本文がそのまま現時点の決定になる。

「単独で覆せるか」を基準にするのは、片方を覆すともう片方が意味を失う決定どうしまで分けると、
置き換えのたびに複数の ADR を同時に直す必要が出るため。

## 棄却した代替案

### テーマ単位で 1 本にまとめる

テーマ内の 1 決定を変えるたびに部分改訂が要り、注記を組み立て直す問題がそのまま残る。

### `justifies` の本数で機械的に分割する

本数は決定の数を表さない。1 つの決定が多くの item を決めることもあるので、目安にとどめる。
