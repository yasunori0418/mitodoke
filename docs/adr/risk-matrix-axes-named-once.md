---
id: "ADR-40669e7d-8b05-461b-9653-23e6e6b0eafc"
type: adr
name: "導出表が名指す採点の軸は互いに異なるものに限り、重複する導出表を拒む"
description: "level の導出表が名指す採点の軸は互いに異なるものに限り、同じ軸を 2 回以上名指す導出表は不正な設定として拒む。"
section: model-config
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
origin: "issue #160 の grilling（2026-12-04）で確定"
justifies:
  - "REQ-cfa09935-9066-433a-a3ef-05ca83ad9a22"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:55:15+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:57:27+09:00"
---
# 導出表が名指す採点の軸は互いに異なるものに限り、重複する導出表を拒む

- ステータス: stable
- 日付: 2026-12-04
- 関連: [level をすべての採点の軸の値の組を並べた 1 つの表で導く](risk-level-from-all-axis-combinations.md), [不正な設定と組み込みの定義を変える設定は、設定を読むサブコマンドが処理を始める前に exit 2 で拒む](invalid-config-rejected-before-processing.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

risk の `level` を導く表は、どの列をどの採点の軸として読むかを軸の名前で持ち、すべての軸の値の組のそれぞれを
ちょうど 1 回ずつ `level` に対応させる。しかし、導出表が同じ軸を 2 回名指すときの扱いを書いた文書が無かった。

## 決定

導出表が名指す採点の軸は、互いに異なるものに限る。同じ軸を 2 回以上名指す導出表は、不正な設定として拒む。

## 根拠

同じ軸を 2 回名指すと、その 2 つの列の値が食い違う行を表に書けてしまい、どの値でその軸を読むかが決まらない。
すべての軸の値の組をちょうど 1 回ずつ対応させるという数え方も、列の数と軸の数が合わなくなるので成り立たない。

## 棄却した代替案

### 導出表の軸の重複を許し、列の値が一致する行だけを使う

表に意味の無い行が混ざり、すべての組をちょうど 1 回ずつ対応させるという数え方が成り立たない。
