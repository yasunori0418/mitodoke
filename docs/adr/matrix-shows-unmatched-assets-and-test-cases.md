---
id: "ADR-d109187f-d4dc-4191-a2ca-7dcf785d26fc"
type: adr
name: "matrix は、対応の付かない資産と test_case も出し、exit code を変えない"
description: "matrix の対応表は、設定で外していない資産をすべて出し、設定で外した資産と、一覧に無い資産を指す test_case も、それぞれの一覧に出す。対応の付かないものがあっても exit code は 0 のままにする。"
section: inspection
status: stable
sources:
  - id: "issue-392"
    resource: "https://github.com/yasunori0418/mitodoke/issues/392"
    title: "epic: matrix を実装する（#356 から分離した epic）"
justifies:
  - "REQ-815ed66d-90b4-46ea-8c8c-d381052d9a03"
references:
  - "ADR-3ec80a6d-cc67-41da-91b9-07a4125816fc"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:25:38+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:04+09:00"
---
# matrix は、対応の付かない資産と test_case も出し、exit code を変えない

- ステータス: stable
- 日付: 2026-12-29
- 関連: [一覧に無い資産の除外と、test_case を持つ資産の除外は、構造の契約の 1:1 の項目の違反として数える](exclusion-mismatches-counted-under-one-to-one.md), GitHub Issue #392
- 起点: issue #392 の計画の grilling（2026-12-29）で確定

## 背景

test_case とテスト資産の 1:1 が崩れると、test_case の無い資産、一覧に無い資産を指す test_case、同じ資産を指す 2 本以上の test_case が
できる。`matrix` は exit code 1 を返さないので、これらを失敗にはできない。対応表に出すかは決まっていなかった。

## 決定

- 設定で外していない資産は、test_case が無くても、すべて対応表に出す。同じ資産を指す test_case が 2 本以上あれば、すべて並べる
- 一覧に無い資産を指す test_case と、設定で外した資産（理由つき）は、対応表の中の別の一覧に出す
- 対応の付かないものがあっても、exit code は 0 のままにする

## 根拠

対応の付かないものも出せば、対応表だけを見た人が欠けに気づける。違反として失敗にする役目は、`check` の 1:1 の契約が持つ。

## 棄却した代替案

### 対応の付いた組だけを出す

対応の付かない資産が表から消え、表だけを見た人が欠けに気づけない。
