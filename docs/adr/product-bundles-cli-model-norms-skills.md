---
id: "ADR-9527f89c-f246-4b89-a23d-b9010bdae203"
type: adr
name: "製品に CLI・モデル・文書管理の規範・スキル・欠陥運用の規範を含める"
description: "製品の範囲を CLI とモデルに加えて文書管理の規範・スキル・欠陥運用の規範までとし、開発の進め方の規範と DoD は含めない"
section: product-scope
status: deprecated
sources:
  - id: "issue-4"
    resource: "https://github.com/yasunori0418/mitodoke/issues/4"
    title: "#4"
justifies:
  - "REQ-008c2404-ff49-4d36-a72b-df7e193cee2e"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-21T16:33:52+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:36:33+09:00"
---
# 製品に CLI・モデル・文書管理の規範・スキル・欠陥運用の規範を含める

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 製品は、CLI とモデルに加え、文書管理の規範（quality 14 本）、スキル、欠陥運用の規範を含める → 文書管理の規範を、本数ではなく性質で定める決定に変えて [製品は CLI とモデルに、文書管理の規範・スキル・欠陥運用の規範を加えたものにする](product-contents-limited-to-doc-management-mechanism.md)
> - 開発の進め方の規範、特定の製品に結びついた規範、DoD は含めない → [製品は CLI とモデルに、文書管理の規範・スキル・欠陥運用の規範を加えたものにする](product-contents-limited-to-doc-management-mechanism.md)
> - スキルの本数と名前は決めず、GitHub Issue #46 で決める → [製品は CLI とモデルに、文書管理の規範・スキル・欠陥運用の規範を加えたものにする](product-contents-limited-to-doc-management-mechanism.md)

- ステータス: deprecated
- 日付: 2026-11-17
- 関連: GitHub Issue #4
- 起点: 2026-11-17 の grilling（Q4）で確定

## 背景

文書管理の仕組みを製品として切り出すにあたり、CLI とモデルのほかに、規範・スキル・欠陥運用・
DoD が候補に挙がっていた。規範は quality item として書かれ、ID・ADR・risk の採点・テスト系
item の粒度・鮮度など文書管理の決まりを述べるものと、開発の進め方（コメント規約や整形など）を
述べるもの、特定の製品に結びついたものが混ざっていた。DoD の様式は、別のスキル（def-done）が
持っている。製品に何を含めるかを決める必要があった。

## 決定

製品は、CLI とモデルに加え、文書管理の規範（quality 14 本）、スキル、欠陥運用の規範を含める。
開発の進め方の規範、特定の製品に結びついた規範、DoD は含めない。

スキルの本数と名前はこの ADR では決めない。スキルの範囲は GitHub Issue #46 で決める。

## 根拠

規範は CLI の検査の根拠である。切り離すと、検査が何を守るのかを説明できない。

スキルは CLI の出力の形を前提にしている。CLI と同じバージョンで配るほうが、スキルと CLI が
食い違わない。

欠陥運用は「起票の時点で既存の risk か test_condition に辿れたか」を数えるもので、risk を
中心に置く concept に沿う。

開発の進め方の規範と特定の製品に結びついた規範は、文書管理の機構ではない。DoD は def-done
スキルの持ち物で、文書管理の機構とは別である。

## 棄却した代替案

### 規範だけを含め、スキルと欠陥運用は後に回す

スキルを CLI と別に配ることになり、スキルが前提にする CLI の出力の形と食い違いうる。
欠陥運用も、risk を中心に置く concept に沿う仕組みでありながら製品から外れる。

### CLI とモデルのほかは何も加えない

規範を切り離すことになり、CLI の検査が何を守るのかを説明できない。

### DoD も含めて全部を含める

DoD は def-done スキルの持ち物で、文書管理の機構とは別である。開発の進め方の規範と特定の
製品に結びついた規範も、文書管理の機構ではない。
