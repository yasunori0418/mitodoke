---
id: "ADR-e8966647-2263-46a0-9054-f40e1a4de469"
type: adr
name: "matrix の text 出力は、result.info のキーを見出しにし、つながる item をタブの字下げで並べる"
description: "matrix の既定の text 出力は、result.info の 3 つのキーを見出しにした節に、資産からつながる test_case・test_condition・risk をタブの字下げで並べ、No findings. を出さない。"
section: json-output
status: stable
sources:
  - id: "issue-392"
    resource: "https://github.com/yasunori0418/mitodoke/issues/392"
    title: "epic: matrix を実装する（#356 から分離した epic）"
justifies:
  - "REQ-815ed66d-90b4-46ea-8c8c-d381052d9a03"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
references:
  - "ADR-626becd1-fffd-40a8-ade3-815d919fc39a"
  - "ADR-5c810420-0a9c-41a8-a7a2-704571566ba2"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:16:37+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:10+09:00"
---
# matrix の text 出力は、result.info のキーを見出しにし、つながる item をタブの字下げで並べる

- ステータス: stable
- 日付: 2026-12-29
- 関連: [gap の text 出力は、item のあとに情報の一覧と到達率を result.info のキーと同じ見出しで出す](gap-text-shows-info-sections-after-items.md), [matrix の result.info は、3 つの一覧に test_case から risk までを入れ子で持つ](matrix-info-nested-under-assets-in-three-lists.md), GitHub Issue #392
- 起点: issue #392 の計画の grilling（2026-12-29）で確定

## 背景

汎用の text 出力は item を出し、item が無ければ `No findings.` を出す。`result.info` の中身は出さない。`matrix` は対応表を `result.info` に
置いて `items` を空にするので、そのままでは `--json` を付けない実行で対応表が見えない。

## 決定

- `result.info` の 3 つのキーを見出しにした節を出し、つながる test_case・test_condition・risk を、タブの字下げで親子を表す行に並べる。
  3 つの節のどれでも、つながる文書の行を出す
- `assets` の節は常に出し、ほかの 2 つの節は空なら見出しも出さない
- `No findings.` の行は出さない

行の欄は [matrix は、テスト資産ごとに test_case・test_condition・risk を並べ、対応の付かない資産と test_case も出す](../requirements/matrix-lists-test-cases-conditions-and-risks-per-asset.md) が持つ。

## 根拠

見出しを `result.info` のキーと同じにすれば、text と `--json` で同じものが同じ名前になる。字下げにすれば、ID だけでなく `name` も載せて、
行を短く保てる。

後ろの 2 つの節にもつながる文書を出すのは、外した資産を指す test_case が text からだけ消えるのを防ぐためである。

`matrix` は指摘を出すサブコマンドではないので、指摘が無いことを述べる行は要らない。

## 棄却した代替案

### 字下げを使わず、1 行に並べる

`name` を載せると行が長くなり、載せないと UUID の ID だけが並んで人が読めない。

### Markdown の表にする

ほかのサブコマンドの text は、タブ区切りの行で揃っている。`name` の中の `|` の扱いと、1 つの欄に複数の値を入れる書き方を、別に決める
ことになる。Markdown の文書が要る製品は、`--json` から作れる。

### 後ろの 2 つの節は 1 行ずつにする

外した資産を指す test_case が、text からだけ消える。
