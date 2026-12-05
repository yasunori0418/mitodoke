---
id: "TC-8a8fd437-f113-447e-838f-f94309b86e1c"
type: test_condition
name: "export は文書 1 件を item 1 つで表し、item にしない文書を残さない"
description: "export は文書 1 件を item 1 つで表し、item にしない文書を残さない"
status: stable
mitigates:
  - "RISK-f1bfeaad-f950-4d64-a4b3-945c7f1ec4c1"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:22:16+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:45:04+09:00"
---

# export は文書 1 件を item 1 つで表し、item にしない文書を残さない

## 検証のテーマ

`export` の出力で、文書と結果エンベロープの item が 1 対 1 に対応することを確かめる。
[export は文書 1 件を item とし、sara 0.12 の items[] の形に OKF のキーを加えて出す](../../requirements/export-shape.md)
の「文書 1 件を item 1 つで表す」に当たる。読み込んだ文書の集合と、出力の item が表す文書の集合を比べる。

[export の item の形が、sara 0.12 の items[] に OKF のキーを加えた形から外れる](../../risks/export-shape-drifts.md)
のうち、文書 1 件を item 1 つで表さない向きを拾う。この向きには、1 件を複数の item に分ける形と、item にしない
文書がある形の 2 つがあり、どちらも 1 対 1 の比較で表に出る。
