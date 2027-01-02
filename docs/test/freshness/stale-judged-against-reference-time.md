---
id: "TC-7267e6ae-2bf7-4e1c-9770-22ba23badff9"
type: test_condition
name: "再確認待ちの判定は、下流の generated.at と generated.at 以降の verified の時刻のうち最も新しいものを基準時刻にして、上流の generated.at と比べる"
description: "再確認待ちの判定は、下流の generated.at と generated.at 以降の verified の時刻のうち最も新しいものを基準時刻にして、上流の generated.at と比べる"
technique: decision_table
status: stable
mitigates:
  - "RISK-7c88c702-81f4-4424-b82a-ff9f3e978a7a"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:48:43+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:43:04+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:54+09:00"
---
# 再確認待ちの判定は、下流の generated.at と generated.at 以降の verified の時刻のうち最も新しいものを基準時刻にして、上流の generated.at と比べる

## 検証のテーマ

[refines で指す上流の generated.at が下流の基準時刻より新しければ、下流を再確認待ちとして報告する](../../requirements/staleness-judgement.md)
の基準時刻の規則で、再確認待ちの判定が、下流の `generated.at` と、`generated.at` 以降の `verified[].at`
（actor を問わない）のうち最も新しいものを基準時刻にして、上流の `generated.at` と比べることを確かめる。

拾う失敗の向きは、
[基準時刻、辿る relation、直接の辺、deprecated の扱いを誤り、再確認待ちを見逃すか余分に報告する](../../risks/stale-item-missed-or-overreported.md)
の 1 つめの、`generated.at` 以降の `verified[].at` か `human:` 以外の actor の `verified` を基準時刻に
数えず、余分に報告する向きである。

## テスト設計

技法はデシジョンテーブルにする。報告するかは、下流が `generated.at` 以降の `verified` を持つかと、
上流の `generated.at` が基準時刻より新しいかの組で決まる。

条件と規則は要件の仕様の 1 つめと 7 つめの項目から取った。actor の条件はどの規則でも「-」にし、
`human:` で始まる `verified` とそうでない `verified` の両方で同じ結果になることを、規則ごとに test_case を
分けて確かめる。`generated.at` より前の `verified` だけを持つ下流は、「`generated.at` 以降の `verified` が
ある」を N とする規則に入れる。上流の `generated.at` が基準時刻と同じ時刻のものは「新しい」を N とする。
規則 3・4 の test_case には `generated.at` 以降の `verified` を 3 つ以上持ち、最も新しい要素が先頭にも末尾にも
ない下流を含める。規則 3 では、条件のとおり上流の `generated.at` がすべての時刻より後に来る。規則 4 では、
上流の `generated.at` を先頭と末尾の要素の時刻より後で最も新しい時刻より前に置き、最も新しい時刻と比べる
ことを確かめる。
