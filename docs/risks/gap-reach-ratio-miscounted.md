---
id: "RISK-279f53b7-3dc8-457b-9286-c161df1f3bc3"
type: risk
name: "gap が到達率の分子か分母を誤るか、result.info のキーを取り違える"
description: "gap が到達率の分子か分母を誤るか、result.info のキーを取り違える"
likelihood: low
impact: medium
level: low
quality_characteristic: functional_suitability
section: inspection
status: stable
threatens:
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:38+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:02:23+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:51+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:45:54+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:59+09:00"
---
# gap が到達率の分子か分母を誤るか、result.info のキーを取り違える

## リスク

`gap` が到達率の分子か分母を誤るか、到達率と情報の一覧を置く `result.info` のキーを取り違える懸念である。
[gap は、要件の無い要求、廃止した要求の下の要件、リスクを持たない品質特性を報告し、人が判断するテスト条件を一覧にする](../requirements/gap-reports-upstream-and-quality-characteristic-gaps.md) は、`requirement`・`test_plan`・`quality` の 3 つの到達率の分母と分子、分母が 0 のときの比、到達率で
exit code を変えないこと、`result.info` のキーと一覧の要素のキー、text 出力にも一覧と
到達率を出すことを定める。失敗の向きは次の 6 つある。

- 分母に、`risk_exempt` か `infrastructure_exempt` を持つ item か、`deprecated` の item を入れる。または、
  免除されていない有効な item を分母から落とす
- 分子に、連鎖の末端まで届かない item を数える。連鎖の途中に `deprecated` の item があるもの、`design` を経由して
  届くものを数える向きを含む。または、上流の item に逆の relation で書いた辺を数えず、届いている item を分子から落とす
- 分母が 0 のときの比を 1 にしないか、比を丸める
- 到達率が 1 未満のときに exit code を変える
- `exempt`・`exempt_quality`・`human_judgement`・`reach` のキーか、`total`・`reached`・`ratio` のキーか、
  一覧の要素の `id`・`name`・`file` のキーを取り違える
- text 出力に情報の一覧か到達率を出さないか、`--json` と違う値を出す

最も重い向きは、分子に末端まで届かない item を数える向きで、この risk はこの向きで採点する。検証が届いていない
item があるのに、到達率が高く出る。到達率は情報で exit code を変えないので、誤りは表に出にくい。

## 実現性

likelihood は low とした。変わりやすさは低い。定義は 3 つで、有効な item の判定はつながりの欠けの節と共有する。
見逃しやすさも低い。写した契約テストは、3 つの到達率の値、免除と `deprecated` の item を外すこと、分母が 0 の
場合、`result.info` のキーを確かめている。

impact は medium とした。到達率を誤ると検証の届き方を読み誤るが、直した版で再実行すれば回復できる。

この採点は CLI のコードが無い時点での読み替えによるもので、実装が進んだら採点し直す。
