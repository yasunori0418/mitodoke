---
id: "ADR-7c1cfd7b-415d-4462-82b2-7ef2bcade5a9"
type: adr
name: "matrix の対応表は item にせず result.info に置く"
description: "matrix の対応表は、対応の付かないものの一覧も含めて item にせず result.info に置き、items は常に空、status は常に success にする。"
section: json-output
status: stable
sources:
  - id: "issue-392"
    resource: "https://github.com/yasunori0418/mitodoke/issues/392"
    title: "epic: matrix を実装する（#356 から分離した epic）"
justifies:
  - "REQ-815ed66d-90b4-46ea-8c8c-d381052d9a03"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
references:
  - "ADR-480f0022-6e15-47fe-a4a6-ecfbb264f488"
  - "ADR-6f2020c5-dc77-44c6-8471-1bd2f72f1f48"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:25:38+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:06+09:00"
---
# matrix の対応表は item にせず result.info に置く

- ステータス: stable
- 日付: 2026-12-29
- 関連: [gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](gap-info-sections-and-reach-in-result-info-not-items.md), [check・gap・fresh の item を契約 × 文書の単位にする](result-items-per-contract-and-document.md), GitHub Issue #392
- 起点: issue #392 の計画の grilling（2026-12-29）で確定

## 背景

outturn のエンベロープでは、主体ごとの結果に item の配列があり、ツール固有の値は `info` の下だけに置く。`check`・`gap`・`fresh` の item は、
契約に反した文書などの指摘を表す。`matrix` が出す対応表をどちらに置くかは決まっていなかった。

## 決定

対応表は、対応の付かないものの一覧も含めて、item にせず `result.info` に置く。`items` は常に空にし、`status` は常に `success` にする。

## 根拠

対応表の行は、文書が契約に反したことを表す指摘ではない。`gap` が、指摘でない情報の一覧と到達率を `result.info` に置くのと同じ扱いになる。

## 棄却した代替案

### 資産 1 つを item 1 つにする

item が指摘の有無に依らず資産の数だけ並び、「成り立った組は item にしない」という `check`・`gap`・`fresh` の規則と、item の意味が割れる。
item の `info` に入れ子の対応を持たせる形も新しく要る。

### 対応の付かないものだけを、報告の指摘の item にする

対応の付かないものを指摘にする役目は `check` の 1:1 の契約が持つ。`matrix` が同じ指摘を別のコードで出すと、強さの設定に従わない
2 つ目の検査になる。
