---
id: "TC-bbf10254-e1e6-4d64-b825-455f4a0a9d3b"
type: test_condition
name: "再確認待ちの item は、基準時刻より新しい上流を、上流と relation の組ごとに上流の ID・relation の名前・generated.at の値で持ち、上流の ID の順に並べる"
description: "再確認待ちの item は、基準時刻より新しい上流を、上流と relation の組ごとに上流の ID・relation の名前・generated.at の値で持ち、上流の ID の順に並べる"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-7c88c702-81f4-4424-b82a-ff9f3e978a7a"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:45:44+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:29+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:14+09:00"
---

# 再確認待ちの item は、基準時刻より新しい上流を、上流と relation の組ごとに上流の ID・relation の名前・generated.at の値で持ち、上流の ID の順に並べる

## 検証のテーマ

再確認待ちの item が、基準時刻より新しい上流を、上流と relation の組ごとに、上流の ID・たどった relation の
名前・上流の `generated.at` の書かれたままの値で持ち、上流の ID の順、同じ上流の中は relation の名前の順に並べることを
確かめる。上流は、`--json` の結果で、item の `info.upstreams` の要素の `id`・`relation`・`at` に出る。
[refines で指す上流の generated.at が下流の基準時刻より新しければ、下流を再確認待ちとして報告する](../../requirements/staleness-judgement.md)
は、再確認待ちの item に添える上流をこのとおりに定める。

[基準時刻、辿る relation、直接の辺、deprecated の扱いを誤り、再確認待ちを見逃すか余分に報告する](../../risks/stale-item-missed-or-overreported.md)
の向きのうち、6 つめの、再確認待ちの item に添える上流を誤る向きを拾う。

## テスト設計

技法は `equivalence_partitioning` にした。添える上流は、上流の数と、基準時刻より
新しくない上流の有無で変わり、どの水準も入力として有効である。

- 上流が 2 つ以上の水準で、上流の ID の順を確かめる
- 基準時刻より新しくない上流を持つ水準で、その上流を添えないことを確かめる。基準時刻と同じ `generated.at` を
  持つ上流も、新しくない上流として添えない

再確認待ちの判定が辿る relation は `refines` だけなので、同じ上流を指す relation の数は因子にしない。どの test_case でも、
`refines` のほかの伝播する relation で指す新しい上流を一緒に持たせ、その上流を添えないことを確かめる。

`info.upstreams` は、単体の `fresh` の `failed` の item と、`check` の報告の `success` の item の両方で見る。

上流の `generated.at` は、実行する環境のローカルのオフセットと違う UTC オフセットで書いた fixture で確かめる。
添える値が書かれたままの文字列で、ローカルのオフセットで書き直した値でないことを見る。
