---
id: "RISK-5114590f-1567-4729-a5e4-dd8bd44bb07f"
type: risk
name: "keep が、候補でない上流や誤った actor や理由の無い記録を書くか、当たる記録を失わせる"
description: "keep が、候補でない上流や誤った actor や理由の無い記録を書くか、当たる記録を失わせる"
likelihood: medium
impact: medium
level: medium
quality_characteristic: functional_suitability
section: freshness
status: stable
threatens:
  - "REQ-923588d9-7f6a-499f-9afd-1fed7e7420db"
  - "REQ-21b7d950-c68d-452e-9c3e-bc23b2498886"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:45:44+09:00"
---
# keep が、候補でない上流や誤った actor や理由の無い記録を書くか、当たる記録を失わせる

## リスク

[keep は、見直しの候補を更新せずそのままにする判断を、理由を添えて記録する](../requirements/keep-records-review-candidates-with-reason.md)
が破れ、`keep` が、だれの、どの候補への、どんな理由の判断かを誤った記録を残すか、いまある記録を失わせる懸念である。失敗の向きは
次の 5 つある。

- 記録した者を誤る。渡された `human:` で始まる値を受け付けるか、端末からでない実行で `human:` の識別子を作るか、選んだ出どころの
  空の値を拒まずに次の出どころへ移り、人以外の判断を人の判断として残す
- 候補でない上流か `refines` の上流に書くか、当たる記録の無い候補の上流の一部に書かない
- 理由の無い記録を書くか、書く候補の無い item で誤りにせずに終わるか、時刻を読めない有効な item があるのに止まらず、誤って決めた候補に
  書く
- まだ当たっている記録を上書きするか落とすか、ほかの item の記録を変えるか落とすか、渡された item の当たらなくなった記録を残す
- 記録のファイルの形を誤る。下流と上流の組を重ねるか、決まった順に並べないか、上流の `generated.at` を書かれたままの値で残さない

[据え置きの記録は、1 つの TOML のファイルに、下流と上流の組ごとに 1 つずつ持つ](../requirements/keep-record-file-format.md)
への辺は、5 つめの向きを指す。読み飛ばしたファイルか `sara check` の項目の違反がある、欠けたグラフのまま `keep` が書き込む懸念は
[読み込みの前提が成り立たない欠けたグラフや、読み込みが返したのと違う item の集合のまま、検査や書き込みを続ける](partial-graph-treated-as-complete.md)
が持ち、`verify` と `new` が端末からでない実行で人の識別子を書く懸念は
[端末からの実行でないのに、人の確認や human: の generated.by を書く](human-record-written-without-terminal.md)
が持つ。

最も重い向きは、人以外の判断を人の判断として残す向きで、この risk はこの向きで採点する。書かれた `human:` の記録は、人が
書いた記録と見分けが付かないので、誤りは表に出ない。

## 実現性

likelihood は medium とした。変わりやすさは低い。記録した者を取る順と端末の判定は `new` と、候補の判定は `fresh` と同じ規則で、
`keep` だけが持つ規則は、渡された値の `human:` を拒むことと、いまある記録の残し方に限られる。見逃しやすさは高い。`keep` を
確かめる CLI のテストは、まだ無い。

impact は medium とした。誤った記録は出荷物の誤動作だが、据え置きの記録は `verified` でなく、基準時刻を動かさないので、必須の
人の確認は失われない。記録のファイルは git で管理するので、失った記録は履歴から戻せる。誤った記録は、その表を消して `keep` を
実行し直せば書き直せる。

この採点は、`keep` のコードが無い時点のもので、実装が進んだら採点し直す。
