---
id: "ADR-750612c5-7c1e-4a92-8cd9-395d6cc4fcb8"
type: adr
name: "契約の関数は強さを持たない指摘の列を返し、強さは呼ぶ側が付ける"
description: "契約の関数は設定と読み込んだ item を受けて契約名・対象・指摘の文の列を返し、強さは持たず、gap は一律に失敗を、check は設定の強さを呼ぶ側で付ける。"
section: product-scope
status: stable
sources:
  - id: "issue-217"
    resource: "https://github.com/yasunori0418/mitodoke/issues/217"
    title: "epic: 検査を実装する — check・gap・matrix、テスト資産の一覧、検査の強さ"
justifies:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-9a4e8702-51dc-4336-8444-772f9c3c0d54"
references:
  - "ADR-ecb1a16e-20d9-4842-a56b-f7b6a86d8b82"
  - "ADR-ac18e753-abae-4da3-aa12-1d57c5bb8f4f"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-23T23:39:47+09:00"
---
# 契約の関数は強さを持たない指摘の列を返し、強さは呼ぶ側が付ける

- ステータス: stable
- 日付: 2026-12-23
- 関連: [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md), [指摘に働く強さを、その実行の exit code を 0 でなくするかで決める](finding-strength-decided-by-nonzero-exit-code.md), GitHub Issue #217
- 起点: issue #217 の計画の grilling（2026-12-23）で確定

## 背景

`check` と、単体の `gap` や `fresh` は、契約のモジュールの同じ実装を呼ぶと決めている。同じ契約の該当でも、単体の `gap` では
すべて失敗になり、`check` では強さの設定に従う。契約の関数が何を返し、強さを誰が決めるかを決める必要がある。

## 決定

契約の関数は、設定と読み込んだ item を受けて、契約名・対象・指摘の文の列を返す。関数の入力にも戻り値にも強さを入れない。

強さは呼ぶ側が付ける。`gap` は一律に失敗を付け、`check` は設定の強さを付ける。

## 根拠

契約の判定は、`check` と `gap` で変わらない。変わる強さだけを呼ぶ側に置けば、同じ判定を 2 つのサブコマンドがそのまま使える。

## 棄却した代替案

### 契約を `gap` のモジュールに直接書く

`check` と単体の `gap` が同じ実装を呼ぶ設計に反し、`check` を実装するときに契約を切り出す作業が出る。
