---
id: "ADR-e74b68aa-7ab8-40b7-a0ac-45250fcab889"
type: adr
name: "check は、判定に使う時刻を読めない有効な item を、見直しの義務の判定で数えない"
description: "check は、見直しの義務の判定に使う時刻を読めない有効な item を、見直しの義務の判定で数えず、その item を端に持つ辺も比べず、構造の契約の違反としてだけ報告する。"
section: inspection
status: stable
sources:
  - id: "issue-218"
    resource: "https://github.com/yasunori0418/mitodoke/issues/218"
    title: "epic: 再確認待ちと見直しの義務の報告を実装する — fresh"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
references:
  - "ADR-20c65e6c-1cd5-47d5-a955-2a977d9b95ee"
  - "ADR-ec85f440-0a5f-49fe-9230-7b012d67bd57"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:04+09:00"
---
# check は、判定に使う時刻を読めない有効な item を、見直しの義務の判定で数えない

- ステータス: stable
- 日付: 2026-12-30
- 関連: [fresh は、有効な item の判定に使う時刻を読めないとき、処理を始めずに終える](fresh-stops-when-judgement-timestamps-unreadable.md), [check は、読み飛ばしたファイルがあるとき、見直しの義務の 4 つを含む、item 1 つで判定できる契約だけを働かせる](check-runs-single-item-contracts-with-review-obligations-when-files-skipped.md), GitHub Issue #218
- 起点: issue #218 の計画の grilling（2026-12-30）で確定

## 背景

`fresh` は、有効な item が判定に使う時刻を読めないときに、処理を始めずに exit code 2 で終わる。`check` は同じ入力を構造の契約の
違反として報告し、止まらない。`check` が見直しの義務も検査するとき、時刻を読めない item をどう判定するかは決まっていなかった。

## 決定

有効な item の `generated.at`・`verified[].at`・`stale_after` のどれかを時刻として読めないとき、`generated` が無いとき、
`verified` がリストでないとき、`check` は、その item を見直しの義務の判定で数えない。その item を端に持つ辺も、再確認待ちの
判定で比べない。

## 根拠

読めない時刻からは、見直しが要るかを決められない。その item は構造の契約の違反として結果に出るので、数えなくても誤りは隠れない。
時刻を直した次の実行で、見直しの義務の判定に戻る。

単体の `fresh` は構造の契約の違反を報告しないので、数えずに続けると item が黙って消える。このため、止まる決定は変えない。

## 棄却した代替案

### `check` も exit code 2 で終える

`check` は時刻の誤りを構造の契約の違反として報告すると決めていて、ほかの item の指摘も同じ実行で出せる。止めると、時刻の誤り
1 つで、ほかの指摘がすべて出なくなる。

### 読めない時刻を、見直しが要るとみなす

1 つの誤りが、構造の契約の違反と、直せば消える見直しの義務の指摘の 2 件になる。
