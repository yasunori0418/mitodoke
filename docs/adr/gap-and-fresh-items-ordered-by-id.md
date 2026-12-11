---
id: "ADR-017d042e-623c-4dff-a19f-8a29707bf285"
type: adr
name: "gap と fresh の結果の item と、fresh が添える上流は、ID の順に並べる"
description: "gap と fresh の結果の文書を表す item は節ごとに文書の ID の順に並べ、fresh が再確認待ちの item に添える上流も上流の ID の順に並べる。"
section: json-output
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
  - "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:37:53+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:04+09:00"
---
# gap と fresh の結果の item と、fresh が添える上流は、ID の順に並べる

- ステータス: stable
- 日付: 2026-12-09
- 関連: [check・gap・fresh の item を契約 × 文書の単位にする](result-items-per-contract-and-document.md), [item を指定しない verify は、枝の根からの最も長い経路で層を決め、どの item もその上流より先に示さない](verify-walk-layers-by-longest-path.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

`gap` と `fresh` は、結果を節ごとの item で表す。item の `key` は文書の ID である。要件は item の単位と
`key`・`label` を定めていたが、item の並びを定めていなかった。`fresh` が再確認待ちの item に添える上流の並びも
定めていなかった。

写した契約テストは、各節の要素が ID の順に並ぶことと、再確認待ちの要素に添える上流が ID の順に並ぶことを
期待している。並びが定まらないと、同じグラフから実行ごとに違う並びの出力が出うる。

## 決定

`gap` と `fresh` の結果の文書を表す item は、節ごとに、文書の ID の順に並べる。文書を表さない、有効な risk を
持たない品質特性の item の並びは、この決定とは別に決める。

`fresh` が再確認待ちの item に添える上流も、上流の ID の順に並べる。

## 根拠

結果の item は機械が読むもので、`key` は文書の ID である。`key` の順に並べれば、同じグラフから同じ並びの
出力になり、2 つの実行の出力を比べるときに並びの違いが差分に混ざらない。

ID は UUID なので、ID の順は人には意味を持たない。人が読んで探す一覧はファイル名の順にし、この決定とは別に
決める。

## 棄却した代替案

### すべてをファイル名の順にそろえる

結果の item も、人が読む一覧と同じくファイル名の順にする案。結果の item の `key` は ID で、`verify` の層の中の
順も ID の順と決めている。その決定を変えることになる。

### 並び順を定めない

並び順を要件に書かず、写した契約テストの並びの期待も引き継がない案。同じグラフでも、出力が実行ごとに
変わりうる。
