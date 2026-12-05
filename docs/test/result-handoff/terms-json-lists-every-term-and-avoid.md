---
id: "TC-46187e42-bc87-4c09-b554-366a66ed7ea6"
type: test_condition
name: "用語の一覧の JSON は、すべての用語 item と、各用語の avoid の綴りをすべて載せる"
description: "用語の一覧の JSON は、すべての用語 item と、各用語の avoid の綴りをすべて載せる"
status: stable
mitigates:
  - "RISK-c62b884b-ddbe-45f3-98c8-e1c622a17bb5"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T07:08:55+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:44:56+09:00"
---

# 用語の一覧の JSON は、すべての用語 item と、各用語の avoid の綴りをすべて載せる

## 検証のテーマ

[用語の一覧と avoid を JSON で出力する](../../requirements/terms-and-avoid-exported-as-json.md)
の出力が、すべての用語 item と、各用語の `avoid` の綴りをすべて載せることを確かめる。出力は `export` の
出力で、用語の item の `info` の下の、宣言したフィールドの `avoid` が綴りを持つ。deprecated の用語も載る。
期待する一覧は、fixture の用語の item から作った一覧として fixture の側に固定して持ち、出力と集合として
突き合わせる。fixture には deprecated の用語も置く。

[用語の一覧の JSON から用語か avoid の綴りが欠ける](../../risks/terms-json-incomplete.md)
の 2 つの失敗の向きを、この 1 つの突き合わせで拾う。

- 用語 item（deprecated の用語を含む）の一部が一覧に載らない
- 載った用語の `avoid` の綴りの一部が欠ける

用語が載らない向きも、適用先の検査への影響はその用語の `avoid` の綴りが欠けることに帰着するので、
同じ突き合わせで表に出る。
