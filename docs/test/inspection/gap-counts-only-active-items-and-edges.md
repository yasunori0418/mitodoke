---
id: "TC-c03bf7ec-0f83-444f-9181-5275fd8d99a7"
type: test_condition
name: "gap はすべての節で有効な item と、両端が有効な辺だけを数える"
description: "gap はすべての節で有効な item と、両端が有効な辺だけを数える"
technique: decision_table
status: stable
mitigates:
  - "RISK-915697df-42e9-4d4e-baa3-72153ff25268"
  - "RISK-279f53b7-3dc8-457b-9286-c161df1f3bc3"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:40+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:30:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:41+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:48:21+09:00"
---

# gap はすべての節で有効な item と、両端が有効な辺だけを数える

## 検証のテーマ

`gap` が、すべての節で有効な item と、両端が有効な辺だけを数えることを確かめる。有効な item は `status` が
`deprecated` でない item で、`draft` を含む。

拾う失敗の向きは、[gap が deprecated の item や片方の端が deprecated の辺を数え、欠けを見逃すか余分に報告する](../../risks/gap-miscounts-valid-items-and-edges.md) の 6 つである。`deprecated` の item を数えて欠けを見逃す向き、片方の端が
`deprecated` の辺を数えて欠けを見逃す向き（`follows` の先がすべて `deprecated` の test_plan である test_case
を含む）、`deprecated` の item 自体を欠けとして挙げる向き、[gap は、要件の無い要求、廃止した要求の下の要件、リスクを持たない品質特性を報告し、人が判断するテスト条件を一覧にする](../../requirements/gap-reports-upstream-and-quality-characteristic-gaps.md) の節で有効かの判定を当てない向き、
上流の item に書いた辺を数えずに余分に報告する向き、独自の型の item が張った辺を数えて欠けを見逃す向きである。前の 2 つでこの risk は採点されている。
辺の数え方は到達率にも及ぶので、[gap が到達率の分子か分母を誤るか、result.info のキーを取り違える](../../risks/gap-reach-ratio-miscounted.md)
の分子を誤る向きも、ここで拾う。独自の型の item が張った辺を数えると末端まで届かない item を分子に数え、上流の item に書いた
辺を数えないと届いている item を分子から落とす。

## テスト設計

判定する item と辺の相手の item が有効かの組み合わせで、挙げるか数えるかが決まるので、decision_table を
選んだ。条件と動作は、[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md) の有効な item の定めと、[ドキュメントグラフの読み込みを 1 つの結果にまとめる](../../design/unified-graph-loading.md) の有効な item の判定から取った。
展開では、mitigates されない risk、follows の先がすべて `deprecated` の test_case、有効な requirement を持たない use_case、親が
すべて `deprecated` の requirement、有効な risk を持たない品質特性などの各節に規則を当てる。`follows` を持たない test_case と、独自の relation で上流につながり親の use_case を持たない
requirement を選び、「すべて `deprecated`」の節に出ないことも確かめる。`draft` の
item を有効の側に置くケースも含める。

辺を書く側では、下流の item だけに書いた辺と、上流の item だけに逆の relation で書いた辺を選び、どちらも同じ辺として数える
ことを確かめる。上流の item に書く辺は、下流の item が別の上流への relation を自分で書いているものを選ぶ。1 つも書いていない
item は接続漏れの違反になり、`gap` が節を出す前に止まるからである。同じ辺を両側に書いたグラフも違反で止まるので、ここには
入れない。

対の JSON の「辺を数える」は、[つながりの欠けの契約と到達率を契約のモジュールに置き、強さを持たない指摘を check と gap に返す](../../design/connection-contracts-shared-by-check-and-gap.md) が数えると定めた、組み込みの型の item が張る辺についての動作である。
独自の型の item が組み込みの relation で張った辺は、item が有効でも数えず、欠けを埋めたことにならないことを確かめる。数えると
欠けを見逃す。use_case に独自の型だけが `derives_from` を張ったグラフと、test_condition に独自の型だけが `covers` を張ったグラフを含める。

辺を書く側と張る側の型の展開では、`result.info` の `reach` の分子にも同じ扱いが及ぶことを確かめる。
