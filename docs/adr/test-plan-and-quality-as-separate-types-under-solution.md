---
id: "ADR-108834af-8bf2-40f7-9ccd-2c46bf50c5b8"
type: adr
name: "テスト計画と品質方針を別々の型で受け、どちらも solution を親にする"
description: "テスト計画活動の成果物を test_plan で、品質方針・規約・ガバナンスを quality で受け、どちらも solution を親にする。"
section: graph-model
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
supersedes:
  - "ADR-96c9e105-7468-46f2-a786-99425fc510c1"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T18:35:31+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-06T22:26:54+09:00"
---
# テスト計画と品質方針を別々の型で受け、どちらも solution を親にする

- ステータス: stable
- 日付: 2026-12-06
- 関連: [テスト計画と品質方針を別々の型で受ける](test-plan-and-quality-as-separate-types.md), [規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md), GitHub Issue #181, GitHub Issue #27
- 起点: issue #181 の grilling（2026-12-06）で確定。テスト計画と品質方針を別々の型で受ける ADR を書き直した

## 背景

テスト計画や品質方針にあたる文書は、受け皿の型が無いと `requirement` として置かれる。`requirement` の
親は use_case だが、これらの文書は「ユーザーがどう使うか」から導かれないので親を持てず、接続漏れの
まま残る。

テスト系の型（risk / test_condition / test_case）は ISTQB のテスト分析以降に対応する。テスト計画に
対応する型が無ければ、その位置は空いたままになる。

前の ADR は、2 つの型が `requirement` と同じ `specification` / `specification_ja` を持つことも決めていた。
規範の置き場所は
[規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md)
が決めるので、この ADR は前の ADR の決定のうち規範文のフィールドのほかをすべて写す。

## 決定

テスト計画の型 test_plan（`docs/test-plan/`）と、品質方針の型 quality（`docs/quality/`）を別々に設ける。
test_plan はテスト計画活動の成果物（スコープ・テストレベル・アプローチ・テスト容易性の要求）を、quality は
品質方針・規約・プロセス横断のガバナンスを受ける。

どちらも solution を親に `derives_from` で張る。

## 根拠

受け皿の型が無いのは構造の欠落である。接続漏れを抑止で隠さず、型を足して実際の接続で消す。

分け方の切り口は ISTQB のテストプロセスに置いた。test_plan は工程上の位置で定義でき、テスト分析以降の
型と連続する。quality はその工程の外にある関心事で、工程上の位置を持たない。

## 棄却した代替案

### 1 つの型（例: `policy`）にまとめる

型は 1 つ少なくて済む。ただし、品質系と基盤系を 1 つの型に同居させたときと同じ混在を、新しい型の中で
最初から作ることになる。
