---
id: "TC-242354a0-54fb-4454-8185-2939e16caa6f"
type: test_condition
name: "check は sara-core が item として返したファイルだけを item として数え、frontmatter の無い文書を item にしない"
description: "check は sara-core が item として返したファイルだけを item として数え、frontmatter の無い文書を item にしない"
status: stable
mitigates:
  - "RISK-ee97fa9f-4bf7-453f-8167-a97062282a62"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:54:19+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:23+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:38+09:00"
---
# check は sara-core が item として返したファイルだけを item として数え、frontmatter の無い文書を item にしない

## 検証のテーマ

`check` が、sara-core の読み込みが item として返したファイルだけを item として数えることを確かめる。
[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md) の「item」の節は、item を読み込みが返したファイルとし、自分でディレクトリを走査しないことを
定める。frontmatter の無い文書と、本文にだけ `type:` を書いた文書を置いた fixture で、どちらも item に数え
られないことを見る。同じ fixture に、`.gitignore` に一致する追跡済みの item を置き、読み込みが返すその
ファイルを item に数えることも見る。

拾う失敗の向きは、[読み込みの前提が成り立たない欠けたグラフや、読み込みが返したのと違う item の集合のまま、検査や書き込みを続ける](../../risks/partial-graph-treated-as-complete.md) のうち、読み込みが返したファイルと違う集合を item にする向きである。

1 つの fixture で合否が決まり、因子の表に起こすほどの条件が無いので、テスト設計を持たない。
