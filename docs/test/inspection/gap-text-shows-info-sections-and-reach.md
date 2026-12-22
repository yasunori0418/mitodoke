---
id: "TC-0a1c64f3-d83e-411c-b818-3e1c87d6a94f"
type: test_condition
name: "gap の text 出力は、つながりの欠けのあとに空でない情報の一覧と到達率を、--json と同じ名前と値で出す"
description: "gap の text 出力は、つながりの欠けのあとに空でない情報の一覧と到達率を、--json と同じ名前と値で出す"
status: stable
mitigates:
  - "RISK-279f53b7-3dc8-457b-9286-c161df1f3bc3"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:23:51+09:00"
---
# gap の text 出力は、つながりの欠けのあとに空でない情報の一覧と到達率を、--json と同じ名前と値で出す

## 検証のテーマ

`--json` の無い `gap` の実行が、つながりの欠けだけでなく、情報の一覧と到達率も標準出力に出すことを確かめる。
[gap は、要件の無い要求、廃止した要求の下の要件、リスクを持たない品質特性を報告し、人が判断するテスト条件を一覧にする](../../requirements/gap-reports-upstream-and-quality-characteristic-gaps.md)
は text 出力にも一覧と到達率を出すことを、
[gap は読み込みの前提を確かめてから契約を呼び、欠けを失敗の item に、一覧と到達率を result.info と text に出す](../../design/gap-reports-connections-and-reach.md)
は節の順と行の形を定める。確かめる範囲は次のとおりである。

- item の節の見出しは `kind` と、情報の一覧と到達率の節の見出しは `result.info` のキーと同じである
- 節は、item の節、`exempt`、`exempt_quality`、`human_judgement`、`reach` の順に並ぶ
- 一覧の行は `id`・`name`・`file` を、`reach` の行は型・`reached`・`total`・`ratio` をタブで区切って出す
- 空の一覧の節は見出しも出さず、`reach` の節は常に `requirement`・`test_plan`・`quality` の 3 行を出す
- 該当する item が無いときは、先頭に `No findings.` を出し、そのあとに一覧と到達率の節を続ける
- 一覧の要素と到達率の値は、同じグラフの `--json` の `result.info` と一致する。`ratio` は丸めず、1 は `1.0` と出す

拾う失敗の向きは、[gap が到達率の分子か分母を誤るか、result.info のキーを取り違える](../../risks/gap-reach-ratio-miscounted.md)
のうち、text 出力に情報の一覧か到達率を出さないか、`--json` と違う値を出す向きである。到達率の数え方は
[gap の到達率は、有効で免除されていない item を分母にして test_case まで届く連鎖を数え、分母が 0 なら 1 になり、exit code を変えない](gap-reach-ratios-count-reached-chains.md)
が確かめる。

一部の一覧だけが空で、到達率に 1 と 1 でない比の両方があるグラフを、該当がある場合と無い場合の 2 つ置き、標準出力の全文を
比べれば合否が決まるので、テスト設計を持たない。
