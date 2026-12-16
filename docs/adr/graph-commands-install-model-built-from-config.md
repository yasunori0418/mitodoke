---
id: "ADR-d14193bc-76dc-4912-88fb-4617b8c0853a"
type: adr
name: "グラフを読むサブコマンドはコミットした model.yaml を読まず、設定から組み立てたモデルを install する"
description: "ドキュメントグラフを読むサブコマンドはコミットした model.yaml を読まず、組み込みの定義と設定から組み立てたモデルを install し、コミットした model.yaml と sara.toml は mitodoke の外のツールのためのものにする。"
section: model-config
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-76368939-a62b-47cb-b334-8bd7d7ee8389"
  - "DSG-ba614ade-8866-4b49-9568-02e476dd8c4b"
  - "DSG-4e5433cd-56bb-4008-a16b-f42f236f19c4"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
references:
  - "ADR-4fcaca23-95a6-483f-a62b-e59dca0857d0"
  - "ADR-a8ba58e1-b92b-481a-b566-49d9b303dcd9"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T14:25:04+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:18+09:00"
---
# グラフを読むサブコマンドはコミットした model.yaml を読まず、設定から組み立てたモデルを install する

- ステータス: stable
- 日付: 2026-12-15
- 関連: [モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](unreadable-model-exits-without-builtin-fallback.md), [model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](model-generated-from-config.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

model.yaml と sara.toml は設定ファイルから生成してコミットし、生成し直した結果と差分が無いことを確かめると決めている。ドキュメントグラフを読むサブコマンドが、モデルをどこから得るかは決まっていなかった。

## 決定

ドキュメントグラフを読むサブコマンドは、コミットした model.yaml を読まず、組み込みの定義と設定から組み立てたモデルを install する。

- コミットした model.yaml と sara.toml は、mitodoke の外のツール（sara の CLI など）のためのものにする
- コミットした生成物と設定のずれは、`model --check` が見つける

## 根拠

コミットした model.yaml を読むと、設定とずれた model.yaml があるときに、設定の検証は成功するのに古いモデルで検査することになる。設定から組み立てれば、検査のモデルは常に設定と一致する。

## 棄却した代替案

### コミットした model.yaml を読む

設定とずれた model.yaml があると、設定の検証は成功するのに古いモデルで検査することになる。
