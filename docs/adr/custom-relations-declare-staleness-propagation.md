---
id: "ADR-c715e4e8-b7d5-4729-aa09-ad44bb7214fa"
type: adr
name: "再確認待ちは、設定で宣言した独自の relation も辿る"
description: "再確認待ちの判定は、組み込みの 7 relation に加えて、設定で伝播させると宣言した独自の relation も辿る。"
section: model-config
status: deprecated
sources:
  - id: "issue-4"
    resource: "https://github.com/yasunori0418/mitodoke/issues/4"
    title: "#4"
justifies:
  - "REQ-73e736ca-7c31-4c0a-9448-80fb29347f1d"
references:
  - "ADR-dfff5637-f0a4-4e5d-a57e-f4dd1e7dbb42"
  - "ADR-c5dd9c1d-aaa0-44fd-b1d8-e0544f01b0dd"
generated:
  by: "claude-code/claude-fable-5-2"
  at: "2026-11-21T18:24:29+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:24:37+09:00"
---
# 再確認待ちは、設定で宣言した独自の relation も辿る

> **廃止（2027-01-02）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 全体 → 見直しの候補の判定で辿る決定に変えて [見直しの候補の判定は、設定で宣言した独自の relation も辿る](declared-custom-relations-propagate-review-candidates.md)

- ステータス: deprecated
- 日付: 2026-11-17
- 関連: [鮮度は上流の relation を辿って下流へ伝播させる](freshness-propagates-along-upstream-relations.md), [独自の型・relation・フィールドは追加だけを許す](custom-definitions-additive-only.md), GitHub Issue #4
- 起点: 2026-11-17 の grilling（Q18）で確定

## 背景

再確認待ちの判定は、上流の relation のうち `justifies` を除く組み込みの 7 relation（`refines`・
`derives_from`・`satisfies`・`threatens`・`mitigates`・`covers`・`follows`）を辿る。

設定で独自の relation を加えられると、その relation を再確認待ちの判定で辿るかを決めなければ
ならない。sara の model.yaml では relation の逆向きの名前や向きを定義できるが、再確認待ちの
判定に使う relation を指定する口は無い。判定に使う relation は mitodoke が決める。

## 決定

再確認待ちの判定では、組み込みの 7 relation に加えて、設定で「伝播させる」と宣言した独自の
relation も辿る。宣言の無い独自の relation は辿らない。

## 根拠

独自の relation でも、宣言すれば再確認待ちを伝播させられる。独自の relation でつないだ下流も、
上流が変わったときに報告の対象にできる。

独自の relation を判定に自動では加えず、宣言を求めるのは、上流を向く relation でも、再確認待ちを
伝播させたくないものがあるからである。組み込みの relation でも、`justifies` は上流を向くが、
再確認待ちの判定では辿らない。宣言を求めることは grilling で推奨した側の判断で、コンセプト文書に
根拠は無い。

## 棄却した代替案

### 独自の relation には sara の構造の検査だけを働かせる

mitodoke の検査は組み込みの型と relation だけを見て、独自の relation には参照先の有無・循環・
接続漏れなどの sara の構造の検査だけを働かせる案。再確認待ちの判定に独自の relation が入らない
ので、独自の relation でつないだ下流は、上流が変わっても再確認待ちとして挙がらない。
