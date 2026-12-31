---
id: "ADR-aeb5b433-c4c7-421e-8000-73e63fd4b758"
type: adr
name: "再確認待ちの item に添える上流は、item の info の upstreams に id・relation・at で並べる"
description: "再確認待ちの item に添える上流は、その item の info のキー upstreams に、id・relation・at を持つ要素の配列で置き、上流の ID の順、同じ上流の中は relation の名前の順に並べる。"
section: json-output
status: stable
sources:
  - id: "issue-218"
    resource: "https://github.com/yasunori0418/mitodoke/issues/218"
    title: "epic: 再確認待ちと見直しの義務の報告を実装する — fresh"
justifies:
  - "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
references:
  - "ADR-9e62b8fc-f3e1-42ef-89dc-66096535abe0"
  - "ADR-017d042e-623c-4dff-a19f-8a29707bf285"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:58+09:00"
---
# 再確認待ちの item に添える上流は、item の info の upstreams に id・relation・at で並べる

- ステータス: stable
- 日付: 2026-12-30
- 関連: [再確認待ちの item には、基準時刻より新しい上流を、上流と relation の組ごとに添える](stale-items-list-newer-upstreams.md), [gap と fresh の結果の item と、fresh が添える上流は、ID の順に並べる](gap-and-fresh-items-ordered-by-id.md), GitHub Issue #218
- 起点: issue #218 の計画の grilling（2026-12-30）で確定

## 背景

再確認待ちの item には、基準時刻より新しい上流を、上流と relation の組ごとに添え、上流の ID の順に並べると決めている。結果
エンベロープのどこに、どのキーで置くかと、同じ上流を 2 つの relation で指すときの順は決まっていなかった。

## 決定

- 上流は、再確認待ちの item の `info` のキー `upstreams` に配列で置く
- 配列の要素は、上流の ID の `id`、たどった relation の名前の `relation`、上流の `generated.at` の書かれたままの値の `at` を持つ
- 同じ上流の中の要素は、`relation` の名前の順に並べる

## 根拠

`info` に置けば、機械で読む側が、文を解析せずに上流をたどれる。item が失敗か報告かに依らず、同じ場所で読める。同じ上流の中の
順まで決めれば、同じグラフから同じ出力になる。

## 棄却した代替案

### 上流ごとの指摘の文に書く

失敗の item は `error` を 1 つだけ持つので、2 つ以上の上流を 1 つの文に詰めることになる。機械で読む側は文を解析することになる。

### 同じ上流の中の順を決めない

出力が実行ごとに変わりうる。
