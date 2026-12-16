---
id: "ADR-46d075bd-93bd-4ed3-983c-60f130312a98"
type: adr
name: "組み込みの 12 型・relation・フィールドの定義をコードの 1 か所に持ち、名前をそこから公開する"
description: "組み込みの 12 型・11 の relation・フィールドの定義をコードの中の 1 か所に持ち、検査や生成が使う型・relation・フィールドの名前と既定の導出表をそこから公開する。"
section: product-scope
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "DSG-ba614ade-8866-4b49-9568-02e476dd8c4b"
references:
  - "ADR-a8ba58e1-b92b-481a-b566-49d9b303dcd9"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T14:25:04+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:04+09:00"
---
# 組み込みの 12 型・relation・フィールドの定義をコードの 1 か所に持ち、名前をそこから公開する

- ステータス: stable
- 日付: 2026-12-15
- 関連: [model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](model-generated-from-config.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

model.yaml は、組み込みの定義と設定から生成する。組み込みの型は 12 型で、relation は上流の 8 つと peer の 3 つである。検査の契約の多くは、型・relation・フィールドの名前を条件に持つ。組み込みの定義をどこに持つかは決まっていなかった。

## 決定

組み込みの 12 型・11 の relation・フィールドの定義を、コードの中の 1 か所に持つ。検査や生成が使う型・relation・フィールドの名前と、既定の導出表は、そこから公開したものを使う。

## 根拠

定義を 1 か所に持てば、生成と検査が同じ名前を使い、組み込みの定義を変えるときに直す場所が 1 つになる。

## 棄却した代替案

### 契約が組み込みの名前をどう参照するかまで、ここで決める

契約の一覧が無い時点で参照の仕方を決めると、契約を作るときに決め直すことになる。
