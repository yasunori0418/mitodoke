---
id: "ADR-a0a36ae1-d881-4e5d-b568-d33ec9c20ae7"
type: adr
name: "見直しの候補の判定は、設定で宣言した独自の relation も辿る"
description: "見直しの候補の判定は、組み込みの 6 つの relation に加えて、設定で伝播させると宣言した独自の relation も辿り、宣言の無い独自の relation は辿らない。"
section: model-config
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-73e736ca-7c31-4c0a-9448-80fb29347f1d"
  - "REQ-80056465-11e5-4d3c-8b1c-03c6a45d24dd"
supersedes:
  - "ADR-c715e4e8-b7d5-4729-aa09-ad44bb7214fa"
references:
  - "ADR-74162ab6-e6be-46ae-be88-b7ad55d629c5"
  - "ADR-63b0da0e-80be-43dc-8be3-67dc91836910"
  - "ADR-5fe4eb91-5de6-45ef-a7bb-ff64d0bfe408"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T21:49:40+09:00"
---
# 見直しの候補の判定は、設定で宣言した独自の relation も辿る

- ステータス: stable
- 日付: 2027-01-02
- 関連: [refines のほかの伝播する relation で上流が新しくなった item は、見直しの候補として挙げるだけにする](review-candidates-only-listed-for-other-propagating-relations.md), [再確認待ちは、refines の辺だけで判定する](stale-judged-only-on-refines-edges.md), [独自の型・relation・フィールドは、組み込みの型へのフィールドの追加を含めて追加だけを許し、組み込みの定義は変えさせない](custom-definitions-additive-only-including-fields-on-builtin-types.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定。再確認待ちは、設定で宣言した独自の relation も辿る ADR を書き直した

## 背景

見直しの候補の判定は、上流の relation のうち `refines` と `justifies` を除く組み込みの 6 つの relation（`derives_from`・
`satisfies`・`threatens`・`mitigates`・`covers`・`follows`）を辿る。

設定で独自の relation を加えられると、その relation を判定で辿るかを決めなければならない。sara の model.yaml では relation の
逆向きの名前や向きを定義できるが、判定に使う relation を指定する口は無い。判定に使う relation は mitodoke が決める。

## 決定

見直しの候補の判定では、組み込みの 6 つの relation に加えて、設定で「伝播させる」と宣言した独自の relation も辿る。宣言の
無い独自の relation は辿らない。

## 根拠

独自の relation でも、宣言すれば見直しの候補を伝播させられる。独自の relation でつないだ下流も、上流が変わったときに
列挙できる。

独自の relation を判定に自動では加えず、宣言を求めるのは、上流を向く relation でも、伝播させたくないものがあるからである。
組み込みの relation でも、`justifies` は上流を向くが、判定では辿らない。

## 棄却した代替案

### 宣言した独自の relation を、再確認待ちの判定で辿る

組み込みの relation の大半が列挙だけになるのに、独自の relation だけが必須の確認になり、扱いが揃わない。
