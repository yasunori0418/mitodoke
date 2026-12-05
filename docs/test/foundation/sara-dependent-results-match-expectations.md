---
id: "TC-852964a2-e380-4711-a59b-243efb27b14f"
type: test_condition
name: "sara の挙動に依る入力の fixture に対して、mitodoke の結果と exit code は固定した期待と一致する"
description: "sara の挙動に依る入力の fixture に対して、mitodoke の結果と exit code は固定した期待と一致する"
status: stable
mitigates:
  - "RISK-afb7a2bc-0438-478a-b957-e1adda830c90"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:24:24+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:32+09:00"
---

# sara の挙動に依る入力の fixture に対して、mitodoke の結果と exit code は固定した期待と一致する

## 検証のテーマ

sara の挙動に依る入力の fixture に対して、mitodoke のサブコマンドの結果と exit code が、固定した期待と一致する
ことを確かめる。
[sara の挙動に依る検査は、mitodoke の結果を期待にして受け入れテストで確かめる](../../test-plan/sara-dependent-inspections-checked-by-mitodoke-results.md)
は、次の入力を受け入れテストの fixture にし、sara-core 自体が何を返すかは確かめないことを定める。

- `covers` の無い `test_case`
- 宣言の無いキー
- 形の合わない OKF の値
- 逆向きの relation だけを持つ item
- 相互の `references`

[sara-core の破壊的変更で、読み込みと検査の結果が気づかないうちに変わる](../../risks/sara-core-breaking-change-alters-results.md)
の向きのうち、サブコマンドの出力と exit code が sara-core の振る舞いの変化で黙って変わる向きを拾う。型の
変わらない意味の変化はコンパイルを素通りするので、固定した入力に対する mitodoke の結果で捕まえる。

`technique` は付けない。期待は固定した入力に対する mitodoke の結果そのもので、因子の表から展開する形ではない。
