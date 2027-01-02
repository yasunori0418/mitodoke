---
id: "RISK-7f29ecf3-8664-4cc1-98fc-2367d8aacd84"
type: risk
name: "据え置きの記録を、変わったあとの上流に当てるか、当たる候補に当てない"
description: "据え置きの記録を、変わったあとの上流に当てるか、当たる候補に当てない"
likelihood: medium
impact: medium
level: medium
quality_characteristic: functional_suitability
section: freshness
status: stable
threatens:
  - "REQ-21b7d950-c68d-452e-9c3e-bc23b2498886"
  - "REQ-80056465-11e5-4d3c-8b1c-03c6a45d24dd"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:42:20+09:00"
---
# 据え置きの記録を、変わったあとの上流に当てるか、当たる候補に当てない

## リスク

[据え置きの記録は、1 つの TOML のファイルに、下流と上流の組ごとに 1 つずつ持つ](../requirements/keep-record-file-format.md)
の、記録を候補に当てる規則と、決まった形でないファイルを拒む規則が破れる懸念である。失敗の向きは次の 5 つある。

- 上流がもう一度変わったのに、前の `generated.at` への記録を当て、読み直していない候補を判断済みに見せる
- 記録の `generated_at` を文字列として比べ、同じ時刻を別の表記で書いた上流に、記録を当てない
- 下流と上流の組を取り違え、別の item か別の上流への記録を当てる
- 決まった形でないファイルを、記録の無いものとして読み飛ばすか、受け付けると決めた形のファイルを拒む
- 当たる記録のある候補を一覧から落とすか、記録を基準時刻に数えるか、同じ上流を 2 つの relation で指す 2 つの要素の片方にだけ記録を添える

[fresh は、refines のほかの伝播する relation で上流が新しくなった下流を、見直しの候補として列挙する](../requirements/review-candidates-listed-by-fresh.md)
への辺は、5 つめの向きを指す。`generated.at` と `verified[].at` の比較と書式の懸念は
[時刻を文字列として比べるか、受け付ける書式を取りこぼし、検査と書き込みで時刻の扱いが食い違う](timestamp-misread-or-compared-as-string.md)
が持ち、この risk は、記録の `generated_at` といまの上流の `generated.at` を比べる向きだけを持つ。

最も重い向きは、変わったあとの上流に前の記録を当てる向きで、この risk はこの向きで採点する。当たった記録は正しい記録と
同じ形で出るので、誤りは表に出ない。

## 実現性

likelihood は medium とした。変わりやすさは低い。記録が当たる条件は、下流と上流の組と時刻の一致の 1 通りで、記録のファイルも
1 つの形に限る。見逃しやすさは高い。据え置きの記録の読み取りを確かめる CLI のテストは、まだ無い。

impact は medium とした。誤って当てた記録は出荷物の誤動作だが、直した版で再実行すれば、記録は当て直される。記録は基準時刻を
動かさないので、必須の確認には影響しない。

この採点は、`fresh` と `keep` が据え置きの記録を読むコードの無い時点のもので、実装が進んだら採点し直す。
