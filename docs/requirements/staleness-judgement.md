---
id: "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
type: requirement
name: "refines で指す上流の generated.at が下流の基準時刻より新しければ、下流を再確認待ちとして報告する"
description: "refines の直接の辺で、上流の item の generated.at が下流の item の基準時刻より新しければ、その下流の item を再確認待ちとして報告し、verified は自動で加えない。"
section: inspection
status: stable
derives_from:
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:21:18+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:59:41+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:00+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:14+09:00"
---
# refines で指す上流の generated.at が下流の基準時刻より新しければ、下流を再確認待ちとして報告する

## 仕様

`refines` で指す上流の item の `generated.at` が、下流の item の基準時刻より新しければ、その下流の item を再確認待ちとして
報告する。再確認待ちは、人の確認が必ず要る状態である。

- 基準時刻は、その item の `generated.at` と、`generated.at` 以降の `verified[].at`（actor を問わない）のうち最も新しい時刻とする。`verified` が無ければ `generated.at` とする
- 辿る relation は `refines` だけとする。relation を宣言している item が下流で、指されている item が上流である。組み込みのモデルでは、`solution` が変わったときの `use_case` だけが当たる
- 独自の型の item が `refines` を張る辺も、判定に含める
- `refines` のほかの relation は、組み込みでも独自でも辿らない。独自の relation をこの判定に加える設定のキーは持たない
- `status` が `deprecated` の item は、上流としても下流としても対象から外す
- 比べるのは直接の辺だけとする
- `generated.at` と `verified[].at` は、文字列ではなく時刻として読んで比べる。UTC オフセットの違う時刻を並べても、順序を誤らない
- `human:` 以外の actor の `verified` は、基準時刻には数えるが、人の確認には数えない
- 再確認待ちの item には、`refines` の上流のうち、基準時刻より新しい `generated.at` を持つものを、上流と relation の組ごとに添える。
  それぞれ、上流の ID、たどった relation の名前、上流の `generated.at` の書かれたままの値を持ち、上流の ID の
  順に、同じ上流の中は relation の名前の順に並べる。結果の JSON では、item の `info` のキー `upstreams` の配列に、
  `id`・`relation`・`at` のキーで置く
- 結果は報告に留め、`verified` を自動で加えない

`refines` のほかの伝播する relation で上流が新しくなった下流は、再確認待ちにしない。その扱いは
[fresh は、refines のほかの伝播する relation で上流が新しくなった下流を、見直しの候補として列挙する](review-candidates-listed-by-fresh.md)
が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [再確認待ちは、refines の辺だけで判定する](../adr/stale-judged-only-on-refines-edges.md)
- [refines のほかの伝播する relation で上流が新しくなった item は、見直しの候補として挙げるだけにする](../adr/review-candidates-only-listed-for-other-propagating-relations.md)
- [基準時刻は、generated.at と、それ以降の verified の at のうち最も新しい時刻にする](../adr/reference-time-from-generated-at-and-later-verified.md)
- [上流の新旧は、有効な item どうしの直接の辺だけで比べる](../adr/upstream-compared-only-on-direct-edges-between-active-items.md)
- [human: 以外の verified も受け付け、基準時刻には数えるが人の確認には数えない](../adr/non-human-verified-accepted-not-counted-as-human.md)
- [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](../adr/timestamps-accepted-written-and-compared-as-instants.md)
- [再確認待ちの item には、基準時刻より新しい上流を、上流と relation の組ごとに添える](../adr/stale-items-list-newer-upstreams.md)
- [gap と fresh の結果の item と、fresh が添える上流は、ID の順に並べる](../adr/gap-and-fresh-items-ordered-by-id.md)
- [再確認待ちの item に添える上流は、item の info の upstreams に id・relation・at で並べる](../adr/newer-upstreams-listed-in-item-info.md)
