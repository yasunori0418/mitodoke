---
id: "TC-d6c541e3-cdb3-407b-8010-0f2e25a5a963"
type: test_condition
name: "指摘のコードの接頭辞、item の status、指摘の置き場所は、その指摘が exit code を 0 でなくするかで揃って決まり、契約名は強さに依らず同じになる"
description: "指摘のコードの接頭辞、item の status、指摘の置き場所は、その指摘が exit code を 0 でなくするかで揃って決まり、契約名は強さに依らず同じになる"
technique: decision_table
status: stable
mitigates:
  - "RISK-c4427537-6f65-48c9-bc61-89f5b88a16a6"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:24:24+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:45:19+09:00"
---

# 指摘のコードの接頭辞、item の status、指摘の置き場所は、その指摘が exit code を 0 でなくするかで揃って決まり、契約名は強さに依らず同じになる

## 検証のテーマ

指摘のコードの接頭辞、item の `status`、指摘の置き場所が、その実行で指摘に働く強さという 1 つの入力から揃って
決まり、契約名は強さに依らず同じになることを確かめる。
[契約の違反と報告は E_MITODOKE_ と W_MITODOKE_ のコードで表す](../../requirements/error-and-warning-codes.md)
と [check・gap・fresh の item は契約と文書の組を単位とする](../../requirements/result-item-unit.md) は、指摘が exit code
を 0 でなくするなら失敗、しないなら報告とし、失敗は `status` が failed の item の `error` に `E_MITODOKE_` で、報告は
`status` が success の item の `warnings` に `W_MITODOKE_` で置くこと、成り立った組を item にしないことを定める。
置き方は [結果エンベロープを outturn のモジュールで組み立てる](../../design/result-envelope-assembly.md) が持つ。

[指摘のコードの接頭辞、item の status、置き場所が、その実行で働く強さと食い違う](../../risks/finding-code-and-status-mismatch-strength.md)
の 4 つの向きを拾う。接頭辞と `status` が食い違う向き、強さの切り替えで契約名まで変わる向き、報告だけの組を item に
しない向き、`check` の違反に `E_PRECONDITION` を使う向きである。

どの指摘を失敗にするかという強さの決め方は
[強さの設定が働かず、失敗にする指摘を報告として扱うか、読み込みの前提まで設定で緩む](../../risks/strength-setting-misapplied.md)
の側で確かめる。この test_condition は、強さを入力として受け取る。

## テスト設計

技法は `decision_table` にした。3 つの値は「組が失敗の指摘を持つ」と「組が報告の指摘を持つ」の 2 つの条件の組で
決まるからである。条件と動作は前記の 2 つの要件の文面から取った。

同じ fixture を強さの設定だけ変えて 2 回流し、`kind` と契約名が同じで接頭辞だけが変わることを比べる。どの規則でも、
`check` の違反のコードに `E_PRECONDITION` が出ないことを合わせて確かめる。
