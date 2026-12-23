---
id: "ADR-626becd1-fffd-40a8-ade3-815d919fc39a"
type: adr
name: "gap の text 出力は、item のあとに情報の一覧と到達率を result.info のキーと同じ見出しで出す"
description: "gap の既定の text 出力は、item の節の見出しを kind のままにし、そのあとに情報の一覧と到達率の節を result.info のキーと同じ見出しで置き、空の一覧の節は出さず、該当が無ければ先頭に No findings. を出す。"
section: json-output
status: stable
sources:
  - id: "issue-217"
    resource: "https://github.com/yasunori0418/mitodoke/issues/217"
    title: "epic: 検査を実装する — check・gap・matrix、テスト資産の一覧、検査の強さ"
justifies:
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
  - "DSG-cc9cd8c7-6f9a-4d6a-8f84-aa5331987f9c"
references:
  - "ADR-83727447-1044-4198-965f-8b1f42f31698"
  - "ADR-480f0022-6e15-47fe-a4a6-ecfbb264f488"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-23T23:40:03+09:00"
---
# gap の text 出力は、item のあとに情報の一覧と到達率を result.info のキーと同じ見出しで出す

- ステータス: stable
- 日付: 2026-12-23
- 関連: [text 出力の見出しと診断の文を英語に固定する](text-output-and-diagnostics-in-english.md), [gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](gap-info-sections-and-reach-in-result-info-not-items.md), GitHub Issue #217
- 起点: issue #217 の計画の grilling（2026-12-23）で確定

## 背景

`gap` の情報の一覧と到達率は item にせず `result.info` に置く。汎用の text 出力は `result.info` の中身を出さないので、そのままでは
`--json` を付けない実行で一覧と到達率が見えない。見出しは英語に固定すると決めているが、`gap` の節の見出しと順は決まって
いなかった。

## 決定

- item の節の見出しは `kind` のままにする
- item の節のあとに、情報の一覧の節 `exempt`・`exempt_quality`・`human_judgement` を置き、最後に到達率の節 `reach` を置く。
  見出しは `result.info` のキーと同じにする
- 空の一覧の節は出さない。`reach` の節は常に出す
- 該当する item が無いときは、先頭に `No findings.` の 1 行を出す

行の欄と並びは [gap は読み込みの前提を確かめてから契約を呼び、欠けを失敗の item に、一覧と到達率を result.info と text に出す](../design/gap-reports-connections-and-reach.md) が持つ。

## 根拠

見出しを `kind` と `result.info` のキーのままにすれば、text と `--json` で同じものが同じ名前になり、対応を引かずに読める。

## 棄却した代替案

### 見出しを英語の題にする

題と `kind` の対応表が要り、text と `--json` で名前が割れる。
