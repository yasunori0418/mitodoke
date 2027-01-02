---
id: "ADR-beafccbb-31fc-40a4-9c4e-ff65ccb80bf9"
type: adr
name: "基準時刻は、generated.at と、それ以降の verified の at のうち最も新しい時刻にする"
description: "item の基準時刻を、generated.at と generated.at 以降の verified の at のうち最も新しい時刻とし、actor を問わず、再確認待ちと見直しの候補の両方の判定に使う。"
section: verification
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "QA-611977bd-3d11-4695-9fb2-a9f7211fcfbd"
  - "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
  - "REQ-80056465-11e5-4d3c-8b1c-03c6a45d24dd"
supersedes:
  - "ADR-dfff5637-f0a4-4e5d-a57e-f4dd1e7dbb42"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T21:48:30+09:00"
---
# 基準時刻は、generated.at と、それ以降の verified の at のうち最も新しい時刻にする

- ステータス: stable
- 日付: 2027-01-02
- 関連: GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定。鮮度は上流の relation を辿って下流へ伝播させる ADR を書き直した

## 背景

上流の変更に下流が追いついているかは、上流の item の `generated.at` を、下流の item の側の時刻と比べて判定する。
`generated.at` は本文を最後に意味のある形で変えた時刻を表し、`verified` は内容を確かめた記録を並べる。下流の側のどの
時刻を比べるかを決める必要がある。

判定の結果は、再確認待ちと見直しの候補の 2 つに分かれる。

## 決定

- item の基準時刻は、その item の `generated.at` と、`generated.at` 以降の `verified[].at` のうち最も新しい時刻とする
- `verified` の actor は問わない
- `verified` が無い item では、`generated.at` を基準時刻とする
- 再確認待ちと見直しの候補は、同じ基準時刻で判定する

## 根拠

基準時刻に `verified` を含めるのは、上流が変わったあとで下流を読み直し、本文を変える必要が無かった場合に、その確認を
記録する手段を残すためである。`generated.at` より前の `verified` は、その後に本文が変わっているので、いまの本文を
確かめた記録にならない。

## 棄却した代替案

### `verified` が無い下流を常に挙げる

`verified` を持たない item が多いうちは、上流との新旧に関わらずその全てが挙がり、上流が変わったために読み直すべき
item が埋もれる。人の確認の有無は、level が high の risk と、有効な solution と use_case について
[level が high の risk と、有効な solution と use_case に人の verified を求める](human-verified-required-for-high-risk-and-upper-layers.md) で扱う。

### `verified` が無い下流を対象から外す

`verified` を持つ item だけを比べると、`verified` を持たない item が多いうちはほとんど何も挙がらない。上流が変わった
あとに下流を読み直していないという状態は、`verified` が無くても `generated.at` で判定できる。
