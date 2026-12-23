---
id: "TC-8c6d710f-f1a5-4dd6-a862-754ec6a6fefd"
type: test_condition
name: "gap の到達率は、有効で免除されていない item を分母にして test_case まで届く連鎖を数え、分母が 0 なら 1 になり、exit code を変えない"
description: "gap の到達率は、有効で免除されていない item を分母にして test_case まで届く連鎖を数え、分母が 0 なら 1 になり、exit code を変えない"
technique: decision_table
status: stable
mitigates:
  - "RISK-279f53b7-3dc8-457b-9286-c161df1f3bc3"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:18:42+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:08+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:46:43+09:00"
---
# gap の到達率は、有効で免除されていない item を分母にして test_case まで届く連鎖を数え、分母が 0 なら 1 になり、exit code を変えない

## 検証のテーマ

`gap` が `requirement`・`test_plan`・`quality` の 3 つの到達率を、[gap は、要件の無い要求、廃止した要求の下の要件、リスクを持たない品質特性を報告し、人が判断するテスト条件を一覧にする](../../requirements/gap-reports-upstream-and-quality-characteristic-gaps.md) の定義のとおりに数えることを確かめる。
分母は免除の欄を持たない有効な item、分子はそのうち連鎖の末端の有効な item まで届くものである。比は丸めず、分母が
0 なら 1 になる。到達率が 1 未満でも exit code は変わらない。

拾う失敗の向きは、[gap が到達率の分子か分母を誤るか、result.info のキーを取り違える](../../risks/gap-reach-ratio-miscounted.md) のうち、分母に入れる item を誤る向き、末端まで届かない item を分子に数える向き、分母が
0 の比か比の丸めを誤る向き、到達率で exit code を変える向きである。この risk は、末端まで届かない item を分子に
数える向きで採点されている。`result.info` のキーを取り違える向きは、到達率のキーをここで、一覧のキーを
[gap は risk_exempt と infrastructure_exempt を持つ item を欠けから外して一覧に出し、空の値の欄は持たないものとして扱う](gap-leaves-out-exempt-items-and-ignores-empty-values.md)
で確かめる。

## テスト設計

技法は `decision_table` にした。item を分母と分子のどちらに数えるかは、item が有効か、免除の欄を持つか、連鎖が
末端まで届くかの組で決まる。分母が 0 のときの比は、どの item の条件にも依らない規則にした。条件と動作は前記の
要件の到達率の定義から取った。

展開では、規則を 3 つの到達率のそれぞれに当てる。`test_plan` は免除の欄を持たないので、免除の条件は N だけを
選ぶ。「連鎖が末端まで届く」の N には、途中の `risk`・`test_condition`・`test_case` が `deprecated` の連鎖、
`design` を経由してだけ届く `requirement`、`deprecated` の `infrastructure` にだけ `satisfies` される `quality` を
選ぶ。比を丸めないことは、分母が 3 で分子が 1 の fixture で、比が 1/3 と一致することで確かめる。分母が 0 の規則は、
item が 0 件のグラフ、すべての item が免除のグラフ、すべての item が `deprecated` のグラフで選ぶ。値は
`result.info` の `reach` の下の `total`・`reached`・`ratio` のキーで確かめる。

exit code を変えないことは、つながりの欠けがほかに無く、どの `test_case` にも `follows` されない `test_plan` だけで
到達率が 1 未満になるグラフで、exit code 0 で終わることで確かめる。ほかの N の例は、つながりの欠けも同時に生むので
exit code 1 になり、到達率で exit code を変える誤りと区別できない。
