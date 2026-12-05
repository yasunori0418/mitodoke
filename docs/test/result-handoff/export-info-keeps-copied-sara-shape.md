---
id: "TC-1bc7e218-205a-4c95-a6f0-d27018ed34d5"
type: test_condition
name: "export の item の info は、sara 0.12 の items[] から写した形に generated・verified・sources・stale_after を加えた形を持ち、組み込む sara-core の版に依らず変わらない"
description: "export の item の info は、sara 0.12 の items[] から写した形に generated・verified・sources・stale_after を加えた形を持ち、組み込む sara-core の版に依らず変わらない"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-f1bfeaad-f950-4d64-a4b3-945c7f1ec4c1"
  - "RISK-afb7a2bc-0438-478a-b957-e1adda830c90"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T07:28:16+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:28:57+09:00"
---

# export の item の info は、sara 0.12 の items[] から写した形に generated・verified・sources・stale_after を加えた形を持ち、組み込む sara-core の版に依らず変わらない

## 検証のテーマ

`export` の item の `info` の下の形が、sara 0.12 の `sara check --format json` の `items[]` から写した形に
OKF のキー `generated`・`verified`・`sources`・`stale_after` を加えた形であり、組み込む sara-core の版を上げても
変わらないことを確かめる。文書が持たない任意の OKF のキー（`verified`・`sources`・`stale_after`）は、null や
空の値で出さずに省く。期待は写した形に固定した fixture に置き、出力と比べる。
[export は文書 1 件を item とし、sara 0.12 の items[] の形に OKF のキーを加えて出す](../../requirements/export-shape.md)
の「この形は mitodoke の形として固定する」に当たる。

次の 2 つの risk の失敗の向きを拾う。

- [export の item の形が、sara 0.12 の items[] に OKF のキーを加えた形から外れる](../../risks/export-shape-drifts.md):
  `info` の下の形が写した形と食い違う向き、文書が持つ OKF のキーが欠ける向き、文書が持たない任意の OKF の
  キーを省かずに出す向き
- [sara-core の破壊的変更で、読み込みと検査の結果が気づかないうちに変わる](../../risks/sara-core-breaking-change-alters-results.md):
  sara-core の型の変化を通じて、sara の新しい形が `export` にそのまま出る向き

期待を sara-core から作らず写した形に固定するので、sara-core を上げて形が変わったときにも比較が落ちる。

## テスト設計

技法は同値分割にした。確かめたいのは、文書がキーや部分を持つときは写した形のまま `info` の下に出て、持たない
ときは省かれることである。キーと部分ごとに「持つ」と「持たない」のクラスに分かれ、ほかのキーや部分の有無で
結果が変わらない。どのクラスも入力として有効である。

因子は次のところから取った。

- 任意の OKF のキー（`verified`・`sources`・`stale_after`）の有無:
  [export は文書 1 件を item とし、sara 0.12 の items[] の形に OKF のキーを加えて出す](../../requirements/export-shape.md)
  の、文書が持たない任意の OKF のキーを省く規則
- 写した形の任意の部分（`description`・`relations`・`fields`）の有無: 同じ要件が写すと定める sara 0.12 の
  `items[]` の形。写し元は値の無いこれらの部分を省く

`verified`・`sources` を空の値で明示して持つ文書（例: `sources: []`）は「持つ」のクラスに入れ、写した値（空の
リスト）のまま出ることを期待にする。このため、`verified`・`sources` の「持つ」のクラスの代表には、空でない値で
持つ文書と、空の値で明示して持つ文書の両方を使う。

`generated` は全 item で必須なので、因子に入れず、どのクラスでも出ることを期待にする。写した形を `info` の下に
置くときのキーの名前と relation の表し方は要件が定めていないので、因子に入れず、fixture に固定した期待の書き方に
留める。
