---
id: "TC-bcefa567-8a6b-4f8c-98c6-444093978abc"
type: test_condition
name: "model が生成する model.yaml は、組み込みの 12 型と 11 の relation を要件の表のとおりの張り元と張り先で持ち、design を連鎖の必須の中継点にせず、設定で選んだ言語ごとの用語の名前のフィールドを持つ"
description: "model が生成する model.yaml は、組み込みの 12 型と 11 の relation を要件の表のとおりの張り元と張り先で持ち、design を連鎖の必須の中継点にせず、設定で選んだ言語ごとの用語の名前のフィールドを持つ"
status: stable
mitigates:
  - "RISK-689ed16a-0747-45cd-b949-0410efcc0a83"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T18:51:47+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:41:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:21:53+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:32+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:56:46+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:37:01+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:24:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:21+09:00"
---

# model が生成する model.yaml は、組み込みの 12 型と 11 の relation を要件の表のとおりの張り元と張り先で持ち、design を連鎖の必須の中継点にせず、設定で選んだ言語ごとの用語の名前のフィールドを持つ

## 検証のテーマ

`model` が設定から生成した model.yaml を、組み込みの定義を決める要件と設定に照らし、次のすべてが成り立つことを
確かめる。

- [組み込みの型は 12 型で、すべて必須とする](../../requirements/twelve-builtin-types.md) の 12 型をすべて持つ
- [組み込みの relation は上流の 8 つと peer の 3 つとし、保証する連鎖は requirement → risk → test_condition → test_case とする](../../requirements/builtin-relations-and-guaranteed-chain.md)
  の表のとおりの張り元と張り先で 11 の relation を持ち、`design` を連鎖の必須の中継点にしない
- [用語の別言語の名前のフィールドは設定で選んだ言語から生成する](../../requirements/term-name-languages.md)
  のとおり、設定で選んだ言語ごとに、ubiquitous_term に `name_<言語>` のフィールドを持つ

拾う失敗の向きは
[設定から生成した model.yaml と sara.toml が設定や組み込みの定義と食い違うか、--check が差分を見逃す](../../risks/generated-model-diverges-from-config.md)
の、組み込みの型が欠ける向き、relation の張り元と張り先を誤るか `design` を必須の中継点にする向き、選んだ言語の
フィールドを生成しない向きである。どれも生成物を要件の表と設定に照らす同じ確かめ方になる。言語を選ばない
設定、1 つ選ぶ設定、複数選ぶ設定は、test_case を起こすときの入力の違いとして扱う。

[model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる](../../requirements/model-and-sara-toml-generated-from-config.md)
は sara.toml も生成すると定める。sara.toml の中身は
[生成した sara.toml は model.yaml の場所・走査の範囲・検証の設定を持つ](generated-sara-toml-holds-model-scan-scope-and-validation.md)
が確かめ、この test_condition は model.yaml の中身だけを確かめる。
