---
id: "REQ-ade865fa-90ea-43c3-b504-4566bb9582ae"
type: requirement
name: "用語の別言語の名前のフィールドは設定で選んだ言語から生成する"
description: "設定で選んだ言語ごとに、ubiquitous_term の name_<言語> のフィールドを生成する。"
section: model-config
status: stable
derives_from:
  - "UC-7575b60a-c45b-4d2c-9c88-3cf68a884a35"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:05:28+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:21:19+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:56:33+09:00"
---
# 用語の別言語の名前のフィールドは設定で選んだ言語から生成する

## 仕様

- 言語は設定ファイルで選ぶ。mitodoke は、選んだ言語ごとに、ubiquitous_term の `name_<言語>` のフィールドをモデルへ生成する
- 言語の値は、英小文字・数字・アンダースコアだけの空でない文字列にする。この規則に反する値か重なる値を持つ設定は、
  不正な設定として拒む
- 生成する `name_<言語>` は、任意の text のフィールドにする

## 出典

根拠の決定は次の ADR が持つ。

- [用語の別言語の名前は、設定で選んだ言語ごとのフィールドに持つ](../adr/term-name-fields-generated-per-configured-language.md)
- [省けるキーの空の値は省いたときと同じに扱い、言語の値と間隔の日数の規則に反する設定を拒む](../adr/empty-optional-keys-and-value-rules-for-languages-and-intervals.md)
