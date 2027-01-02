---
id: "ADR-73cfd36a-6518-4354-90ab-81c75c78d6ef"
type: adr
name: "見直しの候補は fresh の result.info に並べ、item にも契約にもしない"
description: "見直しの候補は fresh の result.info の review_candidates に下流の item ごとに並べ、item にも見直しの義務の契約にもせず、exit code に影響させず、check の結果に出さない。"
section: json-output
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
  - "REQ-80056465-11e5-4d3c-8b1c-03c6a45d24dd"
references:
  - "ADR-74162ab6-e6be-46ae-be88-b7ad55d629c5"
  - "ADR-480f0022-6e15-47fe-a4a6-ecfbb264f488"
  - "ADR-017d042e-623c-4dff-a19f-8a29707bf285"
  - "ADR-aeb5b433-c4c7-421e-8000-73e63fd4b758"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:06:28+09:00"
---
# 見直しの候補は fresh の result.info に並べ、item にも契約にもしない

- ステータス: stable
- 日付: 2027-01-02
- 関連: [refines のほかの伝播する relation で上流が新しくなった item は、見直しの候補として挙げるだけにする](review-candidates-only-listed-for-other-propagating-relations.md), [gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](gap-info-sections-and-reach-in-result-info-not-items.md), [gap と fresh の結果の item と、fresh が添える上流は、ID の順に並べる](gap-and-fresh-items-ordered-by-id.md), [再確認待ちの item に添える上流は、item の info の upstreams に id・relation・at で並べる](newer-upstreams-listed-in-item-info.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定

## 背景

見直しの候補は、挙げるだけで、人の確認を必須にしない状態である（[refines のほかの伝播する relation で上流が新しくなった item は、見直しの候補として挙げるだけにする](review-candidates-only-listed-for-other-propagating-relations.md)）。
`fresh` は、見直しの義務の 6 つの契約に反した文書を、`failed` の item で表し、1 件でもあれば exit code 1 で終わる。見直しの候補を、
結果のどこに、どの形で出すかを決める必要がある。

## 決定

- 見直しの候補は、`fresh` の `result.info` のキー `review_candidates` に出す。item にせず、見直しの義務の契約にも加えない
- `review_candidates` は、下流の item の ID の順の配列にする。要素は、下流の item の `id` と `file`、基準時刻より新しい上流の配列 `upstreams` を持つ。`upstreams` の要素は、上流の `id`、たどった `relation` の名前、上流の `generated.at` の `at` を持つ
- 見直しの候補の `upstreams` は、再確認待ちの item に添える `upstreams` と同じ形にする。上流と relation の組ごとに 1 要素を置き、上流の ID の順、同じ上流の中は relation の名前の順に並べる
- text 出力は、同じ内容を見出し `## review_candidates` の節に出す
- 候補が何件あっても、`fresh` の exit code は変えない
- `check` の結果には出さない

## 根拠

見直しの候補は、文書が契約に反したことを表す指摘ではない。`gap` の情報の節と同じく `result.info` に置けば
（[gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](gap-info-sections-and-reach-in-result-info-not-items.md)）、
必須の確認が残っているかを、これまでどおり item と exit code だけで見分けられる。

## 棄却した代替案

### 7 つ目の見直しの義務の契約にする

候補が 1 件あるだけで `fresh` が exit code 1 になり、必須の確認でないという位置づけと合わない。契約の列挙を決定に持つ ADR 3 本の
置き換えと、6 つの契約と書いた文書 10 本あまりの書き換えも要る。

### 上流ごとに 1 要素にまとめ、relation を配列で持つ

再確認待ちの item の `upstreams` と形が分かれ、読む側が 2 通りの形を扱うことになる。

### 同じ上流の中の順を決めない

出力が実行ごとに変わりうる。
