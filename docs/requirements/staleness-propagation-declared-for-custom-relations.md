---
id: "REQ-73e736ca-7c31-4c0a-9448-80fb29347f1d"
type: requirement
name: "独自の relation は、再確認待ちを伝播させるかを設定で宣言する"
description: "再確認待ちの判定は、組み込みの 7 relation に加えて、設定で伝播させると宣言した独自の relation も辿る。"
specification: |
  When mitodoke determines which items are stale, it SHALL follow the seven built-in
  relations that propagate staleness (`refines`, `derives_from`, `satisfies`, `threatens`,
  `mitigates`, `covers` and `follows`) and, in addition, every custom relation that the
  configuration file declares as propagating staleness. It SHALL NOT follow a custom relation
  that the configuration file does not declare as propagating. The configuration file SHALL
  allow each custom relation to declare whether it propagates staleness. For a custom
  relation, as for the built-in relations, the item that declares the relation SHALL be
  downstream and the item that the relation points to SHALL be upstream. The configuration
  file SHALL be able to declare propagation only for a custom relation whose `direction` is
  `upstream`. mitodoke SHALL reject a configuration that declares propagation for a relation
  whose `direction` is `downstream` or `peer` as an invalid configuration with exit code 2.
specification_ja: |
  mitodoke は、再確認待ちの item を判定するとき、再確認待ちを伝播させる組み込みの 7 relation
  （`refines`・`derives_from`・`satisfies`・`threatens`・`mitigates`・`covers`・`follows`）に
  加えて、設定ファイルで伝播させると宣言した独自の relation も辿らなければならない。設定ファイルで
  伝播させると宣言していない独自の relation は辿ってはならない。設定ファイルは、独自の relation
  ごとに、再確認待ちを伝播させるかを宣言できなければならない。独自の relation でも、組み込みの
  relation と同じく、relation を宣言している item を下流、指されている item を上流としなければ
  ならない。設定ファイルは、`direction` が `upstream` の独自の relation にだけ伝播を宣言できなければ
  ならない。mitodoke は、`direction` が `downstream` か `peer` の relation に伝播を宣言した設定を、
  不正な設定として exit code 2 で拒まなければならない。
section: model-config
status: stable
derives_from:
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:58:13+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:00:08+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:42:14+09:00"
---
# 独自の relation は、再確認待ちを伝播させるかを設定で宣言する

## 仕様

mitodoke は、再確認待ちの item を判定するとき、組み込みの 7 relation（`refines`・`derives_from`・
`satisfies`・`threatens`・`mitigates`・`covers`・`follows`）に加えて、設定ファイルで伝播させると
宣言した独自の relation も辿る。

- 設定ファイルは、独自の relation ごとに、再確認待ちを伝播させるかを書ける
- 独自の relation でも、組み込みの relation と同じく、relation を宣言している item を下流、指されている
  item を上流とする
- 伝播の宣言は、`direction` が `upstream` の relation にだけ書ける。`downstream` と `peer` の relation に
  伝播を宣言した設定は、不正な設定として exit code 2 で拒む
- 宣言していない独自の relation は、上流を向いていても再確認待ちを伝播させない

## 出典

根拠の決定は次の ADR が持つ。

- [再確認待ちは、設定で宣言した独自の relation も辿る](../adr/custom-relations-declare-staleness-propagation.md)
- [伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする](../adr/propagation-declared-only-on-upstream-custom-relations.md)
