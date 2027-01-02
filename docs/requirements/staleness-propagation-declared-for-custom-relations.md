---
id: "REQ-73e736ca-7c31-4c0a-9448-80fb29347f1d"
type: requirement
name: "独自の relation は、見直しの候補を伝えるかを設定で宣言する"
description: "見直しの候補の判定は、組み込みの 6 つの relation に加えて、設定で伝播させると宣言した独自の relation も辿る。"
section: model-config
status: stable
derives_from:
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:03:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:00:08+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:42:14+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:04+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:20+09:00"
---
# 独自の relation は、見直しの候補を伝えるかを設定で宣言する

## 仕様

mitodoke は、見直しの候補の item を判定するとき、組み込みの 6 つの relation（`derives_from`・
`satisfies`・`threatens`・`mitigates`・`covers`・`follows`）に加えて、設定ファイルで伝播させると
宣言した独自の relation も辿る。

- 設定ファイルは、見直しの候補を伝える独自の relation を 1 つの一覧で宣言する
- 独自の relation でも、組み込みの relation と同じく、relation を宣言している item を下流、指されている
  item を上流とする
- 伝播の宣言は、`direction` が `upstream` の relation にだけ書ける。`downstream` と `peer` の relation に
  伝播を宣言した設定は、不正な設定として exit code 2 で拒む
- 組み込みの relation と、設定が定義していない relation に伝播を宣言した設定も、不正な設定として exit code 2 で拒む
- 宣言していない独自の relation は、上流を向いていても見直しの候補を伝えない
- 宣言した独自の relation も、再確認待ちは伝えない。再確認待ちの判定は
  [refines で指す上流の generated.at が下流の基準時刻より新しければ、下流を再確認待ちとして報告する](staleness-judgement.md) が定める

## 出典

根拠の決定は次の ADR が持つ。

- [見直しの候補の判定は、設定で宣言した独自の relation も辿る](../adr/declared-custom-relations-propagate-review-candidates.md)
- [見直しの候補の伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする](../adr/review-candidate-propagation-declared-only-on-upstream-custom-relations.md)
- [見直しの候補を伝える独自の relation は propagating_relations に並べ、組み込み・未定義・重複の名前を拒む](../adr/review-candidate-relations-listed-under-propagating-relations-key.md)
