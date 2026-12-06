---
id: "ADR-016ab157-f36d-4c8c-a76d-4f48aabc4e0e"
type: adr
name: "文書運用の規範を 1 主張 1 本の quality の item に持たせる"
description: "文書運用の規範は 1 主張 1 本の quality の item が持ち、規範文は specification に、判定の手引きは本文に置く。規約文書とスキルは規範を書き写さずリンクし、規範を決めた ADR は justifies をその item へ張る。"
section: doc-layout
status: deprecated
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。sara の運用規範は quality の item が持ち、規約文書は図と索引に縮退させる ADR を書き直した"
justifies:
  - "QA-83707ee2-5937-405d-ba7c-2d19109155d0"
  - "QA-d9cf5fcb-6363-49eb-9511-48b233c0c978"
  - "QA-b14e0a14-b9c9-4cc6-9b7a-0ce95d30d289"
  - "QA-1f2fac5e-cfc3-46d7-89eb-34a9be7a07bf"
  - "QA-bf975ac7-1e84-4f75-9fe7-8d6154d69ba1"
  - "QA-1dd63789-24ed-4a86-bf12-b62d8c526ba5"
  - "QA-6de13779-f0bc-4e47-8ffd-3d58de265762"
  - "QA-030f926b-5ae7-4543-b8cb-e66aae5e2b5e"
supersedes:
  - "ADR-8777581f-a6d8-4564-8d01-48b4c4c47170"
references:
  - "ADR-d252b2c6-d54a-40a7-9d0b-3658b333d1dc"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T18:34:18+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:11:52+09:00"
---
# 文書運用の規範を 1 主張 1 本の quality の item に持たせる

> **廃止（2026-12-06）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 文書運用の規範は、1 主張 1 本の quality の item が持つ → [文書運用の規範を 1 主張 1 本の quality の item の本文に持たせる](doc-operation-norms-held-by-one-claim-quality-items.md)
> - 規範文は `specification` に置き、判定の手引きは本文に置く → 規範を本文の「## 仕様」節に置き、節の全体を規範とする決定に変えて [規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md)
> - ADR の汎用の規則も quality の item が持つ → [文書運用の規範を 1 主張 1 本の quality の item の本文に持たせる](doc-operation-norms-held-by-one-claim-quality-items.md)
> - 規約文書とスキルは規範を書き写さず、規範を持つ item へリンクする → [文書運用の規範を 1 主張 1 本の quality の item の本文に持たせる](doc-operation-norms-held-by-one-claim-quality-items.md)
> - 規範を決めた ADR の `justifies` は、その規範を持つ quality の item へ張る → [文書運用の規範を 1 主張 1 本の quality の item の本文に持たせる](doc-operation-norms-held-by-one-claim-quality-items.md)

- ステータス: deprecated
- 日付: 2026-11-30
- 関連: [sara の運用規範は quality の item が持ち、規約文書は図と索引に縮退させる](operational-norms-held-by-quality-items.md), [規範は mitodoke のリポジトリ自身で管理し、適用先は写さず参照する](norms-kept-in-own-repository.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。sara の運用規範は quality の item が持ち、規約文書は図と索引に縮退させる ADR を書き直した

## 背景

規範の型の判別、risk の張り先と採点、`specification` の様式、テスト系 item の粒度、ID の書き場所、
ADR の書き方といった文書運用の規範は、規約文書やエージェントのスキルの散文にも書ける。散文に書くと、
同じ規範が複数の文書に重なり、食い違う記述も生じる。規範を持つ item が無ければ、決定を記録した ADR は
規範へ `justifies` を張れない。

## 決定

文書運用の規範は quality の item が持つ。

- 規範は 1 主張 1 本の quality の item として起こす。規範文は `specification` に置き、判定の手引き
  （灰色領域・例の表・採点の読み方）は本文に置く
- ADR の汎用の規則も quality の item が持つ。[ADR は 1 本に 1 つの決定を 4 節で書き、justifies は規範の形成に寄与した item へ張る](../quality/adr-one-decision-four-sections-justifies-by-contribution.md) と
  [設計判断は ADR に記録し、改訂の書き戻しと item への接続を同じ変更の中で完了させる](../quality/adr-decisions-recorded-and-connected.md) がこれに当たる
- 規約文書とスキルは、規範を書き写さず、規範を持つ item へリンクする
- 規範を決めた ADR の `justifies` は、その規範を持つ quality の item へ張る

## 根拠

規範が item にあれば、決定と規範を `justifies` でつなぎ、グラフで辿れる。規約文書が規範を持つと、
規範を変えるたびに重複した箇所を残らず直す必要があり、食い違いを見つける仕組みも無い。

規範を製品に依らない 1 本ずつの item にすれば、適用先の製品は規範を写さずに参照できる
（[規範は mitodoke のリポジトリ自身で管理し、適用先は写さず参照する](norms-kept-in-own-repository.md) と同じ向き）。

## 棄却した代替案

### 既存の quality の item を改訂して規範を取り込む

規範の置き場所を定める既存の quality の item の本文に、各規範を書き足す案。1 本が多くの主張を抱え、
決定を主張ごとに張れない。

### 規約文書に規範を残す

規範が item の外に残り、決定を張る先が無いままになる。重複と食い違いも解けない。
