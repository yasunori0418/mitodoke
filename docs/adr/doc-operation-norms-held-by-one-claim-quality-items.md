---
id: "ADR-fc80ab70-5606-4d57-ba7d-ce96dc15346c"
type: adr
name: "文書運用の規範を 1 主張 1 本の quality の item の本文に持たせる"
description: "文書運用の規範は 1 主張 1 本の quality の item が持ち、置き場所は規範を本文の仕様節に置く決定に従う。規約文書とスキルは規範を書き写さずリンクし、規範を決めた ADR は justifies をその item へ張る。"
section: doc-layout
status: stable
sources:
  - id: "issue-181"
    resource: "https://github.com/yasunori0418/mitodoke/issues/181"
    title: "epic: frontmatter から specification・specification_ja・origin を外し、規範を本文の「仕様」節に置く"
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
justifies:
  - "QA-83707ee2-5937-405d-ba7c-2d19109155d0"
  - "QA-d9cf5fcb-6363-49eb-9511-48b233c0c978"
  - "QA-b14e0a14-b9c9-4cc6-9b7a-0ce95d30d289"
  - "QA-bf975ac7-1e84-4f75-9fe7-8d6154d69ba1"
  - "QA-1dd63789-24ed-4a86-bf12-b62d8c526ba5"
  - "QA-6de13779-f0bc-4e47-8ffd-3d58de265762"
  - "QA-030f926b-5ae7-4543-b8cb-e66aae5e2b5e"
supersedes:
  - "ADR-016ab157-f36d-4c8c-a76d-4f48aabc4e0e"
references:
  - "ADR-9088da62-8b1f-4cc2-9b41-dab4b91f4383"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T19:28:30+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-06T22:25:59+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:22+09:00"
---
# 文書運用の規範を 1 主張 1 本の quality の item の本文に持たせる

- ステータス: stable
- 日付: 2026-12-06
- 関連: [文書運用の規範を 1 主張 1 本の quality の item に持たせる](norms-held-by-one-claim-quality-items.md), [規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md), [適用先の製品は mitodoke の規範を写さず、mitodoke の文書として参照する](norms-referenced-not-copied-by-adopting-products.md), GitHub Issue #181, GitHub Issue #27
- 起点: issue #181 の grilling（2026-12-06）で確定。文書運用の規範を 1 主張 1 本の quality の item に持たせる ADR を書き直した

## 背景

規範の型の判別、risk の張り先と採点、テスト系 item の粒度、ID の書き場所、
ADR の書き方といった文書運用の規範は、規約文書やエージェントのスキルの散文にも書ける。散文に書くと、
同じ規範が複数の文書に重なり、食い違う記述も生じる。規範を持つ item が無ければ、決定を記録した ADR は
規範へ `justifies` を張れない。

前の ADR は、quality の item の規範文を `specification` に置くことも決めていた。規範の置き場所は
[規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md)
が決めるので、この ADR は前の ADR の決定のうち置き場所のほかをすべて写す。

## 決定

文書運用の規範は quality の item が持つ。

- 規範は 1 主張 1 本の quality の item として起こす。規範の置き場所は
  [規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md) に従う
- ADR の汎用の規則も quality の item が持つ。[ADR は 1 本に 1 つの決定を 4 節で書き、justifies は規範の形成に寄与した item へ張る](../quality/adr-one-decision-four-sections-justifies-by-contribution.md) と
  [設計判断は ADR に記録し、改訂の書き戻しと item への接続を同じ変更の中で完了させる](../quality/adr-decisions-recorded-and-connected.md) がこれに当たる
- 規約文書とスキルは、規範を書き写さず、規範を持つ item へリンクする
- 規範を決めた ADR の `justifies` は、その規範を持つ quality の item へ張る

## 根拠

規範が item にあれば、決定と規範を `justifies` でつなぎ、グラフで辿れる。規約文書が規範を持つと、
規範を変えるたびに重複した箇所を残らず直す必要があり、食い違いを見つける仕組みも無い。

規範を製品に依らない 1 本ずつの item にすれば、適用先の製品は規範を写さずに参照できる
（[適用先の製品は mitodoke の規範を写さず、mitodoke の文書として参照する](norms-referenced-not-copied-by-adopting-products.md) と同じ向き）。

## 棄却した代替案

### 既存の quality の item を改訂して規範を取り込む

規範の置き場所を定める既存の quality の item の本文に、各規範を書き足す案。1 本が多くの主張を抱え、
決定を主張ごとに張れない。

### 規約文書に規範を残す

規範が item の外に残り、決定を張る先が無いままになる。重複と食い違いも解けない。
