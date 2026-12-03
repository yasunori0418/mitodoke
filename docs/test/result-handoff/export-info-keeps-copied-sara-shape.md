---
id: "TC-1bc7e218-205a-4c95-a6f0-d27018ed34d5"
type: test_condition
name: "export の item の info は、sara 0.12 の items[] から写した形に generated・verified・sources・stale_after を加えた形を持ち、組み込む sara-core の版に依らず変わらない"
description: "export の item の info は、sara 0.12 の items[] から写した形に generated・verified・sources・stale_after を加えた形を持ち、組み込む sara-core の版に依らず変わらない"
status: stable
mitigates:
  - "RISK-f1bfeaad-f950-4d64-a4b3-945c7f1ec4c1"
  - "RISK-afb7a2bc-0438-478a-b957-e1adda830c90"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:22:16+09:00"
---

# export の item の info は、sara 0.12 の items[] から写した形に generated・verified・sources・stale_after を加えた形を持ち、組み込む sara-core の版に依らず変わらない

## 検証のテーマ

`export` の item の `info` の下の形が、sara 0.12 の `sara check --format json` の `items[]` から写した形に
OKF のキー `generated`・`verified`・`sources`・`stale_after` を加えた形であり、組み込む sara-core の版を上げても
変わらないことを確かめる。期待は写した形に固定した fixture に置き、出力と比べる。
[export は文書 1 件を item とし、sara 0.12 の items[] の形に OKF のキーを加えて出す](../../requirements/export-shape.md)
の「この形は mitodoke の形として固定する」に当たる。

次の 2 つの risk の失敗の向きを拾う。

- [export の item の形が、sara 0.12 の items[] に OKF のキーを加えた形から外れる](../../risks/export-shape-drifts.md):
  `info` の下の形が写した形と食い違う向きと、OKF のキーのどれかが欠ける向き
- [sara-core の破壊的変更で、読み込みと検査の結果が気づかないうちに変わる](../../risks/sara-core-breaking-change-alters-results.md):
  sara-core の型の変化を通じて、sara の新しい形が `export` にそのまま出る向き

期待を sara-core から作らず写した形に固定するので、sara-core を上げて形が変わったときにも比較が落ちる。
