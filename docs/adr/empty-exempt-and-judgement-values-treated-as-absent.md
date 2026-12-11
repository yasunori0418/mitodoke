---
id: "ADR-75d8929a-aaa8-4e90-a4c3-cd83b59dfb39"
type: adr
name: "risk_exempt・infrastructure_exempt・human_judgement の空の値は、欄を持たないものとして扱う"
description: "risk_exempt・infrastructure_exempt・human_judgement の値が長さ 0 の文字列か null のときは欄を持たないものとして扱い、空白だけの値は値として扱い、check はこれらの空の値を違反にしない。"
section: frontmatter-fields
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
references:
  - "ADR-bb13e2a5-b2ce-4af9-9148-37f4e92ef050"
  - "ADR-89e932f4-e4fe-4387-b9e8-d697c4d1ec2f"
  - "ADR-ca30f8a4-06a3-437f-8d72-8d13a007c580"
  - "ADR-c4cf467c-a712-4fd4-95d8-d1ea2b405081"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:16:03+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:12:55+09:00"
---
# risk_exempt・infrastructure_exempt・human_judgement の空の値は、欄を持たないものとして扱う

- ステータス: stable
- 日付: 2026-12-09
- 関連: [requirement に risk_exempt を設け、理由を書いた requirement を未カバーから外す](requirement-risk-exempt.md), [quality に infrastructure_exempt を設け、理由を書いた quality を未カバーから外す](quality-infrastructure-exempt.md), [test_condition に、人が最終的に判断する理由の human_judgement を持たせる](test-condition-human-judgement.md), [generated.by の空の値は長さ 0 の文字列だけとし、空白だけの値は受け付ける](empty-generated-by-is-zero-length-only.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

`requirement` の `risk_exempt`、`quality` の `infrastructure_exempt`、`test_condition` の `human_judgement` は、
どれも理由の 1 文を書く欄である。要件と stable の ADR は「理由の 1 文を書く」とするだけで、値が空のときの
扱いは書いていなかった。

写した契約テストは、値が空の文字列の `risk_exempt` と `infrastructure_exempt` を免除にせず、未カバーと到達率の
分母に入れることを期待する。値が空の `human_judgement` を持つ `test_condition` も一覧に出さない。

近い先例として、[generated.by の空の値は長さ 0 の文字列だけとし、空白だけの値は受け付ける](empty-generated-by-is-zero-length-only.md) がある。ただしこれは `generated.by` の拒む値の決定で、3 つの欄には及ばない。

## 決定

- `risk_exempt`・`infrastructure_exempt`・`human_judgement` の値が長さ 0 の文字列か null のときは、その欄を
  持たないものとして扱う。`risk_exempt` と `infrastructure_exempt` は免除にせず、未カバーの報告と到達率の
  分母に入れる。`human_judgement` を持つ一覧には出さない
- 空白だけの値は、値として扱う
- `check` は、3 つの欄の空の値を構造の契約の違反にしない

## 根拠

3 つの欄のどれも理由を書くための欄なので、理由の無い値を印として働かせない。写した契約テストの期待のとおりで、
新しい構造の契約を足さずに済む。

空白だけの値を値として扱うのは、`generated.by` の空の値の先例に合わせるためである。null の値は、写した
スクリプトも空の文字列と同じに扱っている。

## 棄却した代替案

### 3 つの欄の空の値を check の構造の契約の違反にする

構造の契約の閉じた列挙を変えることになり、写した契約テストに無い挙動を足す。

### 空の値でも欄を持つものとして扱う

理由の無い免除が報告から消える。[requirement に risk_exempt を設け、理由を書いた requirement を未カバーから外す](requirement-risk-exempt.md) の根拠（免除の妥当性をレビューで確かめる）と合わない。

### 空白だけの値も空とみなす

`generated.by` の空の値の先例と食い違う。
