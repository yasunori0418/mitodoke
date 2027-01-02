---
id: "ADR-f704f3c0-eabc-4a54-995f-6e2a04a21244"
type: adr
name: "keep は、fresh と同じ読み込みの前提が成り立たないとき、何も書かずに終える"
description: "読み飛ばし、構造の契約の sara check の項目の違反、判定に使う時刻を読めない item のどれかがあるとき、keep は fresh と同じく exit code 2 で終わり、何も書かない。"
section: inspection
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-923588d9-7f6a-499f-9afd-1fed7e7420db"
references:
  - "ADR-26447f75-8fbe-4d26-b1fc-7a64b15feb57"
  - "ADR-8d944bb2-632e-471c-9cf0-f1b7e8e1f679"
  - "ADR-8d1fd57d-979d-44ed-8a95-d0203dee0359"
  - "ADR-20c65e6c-1cd5-47d5-a955-2a977d9b95ee"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:37:14+09:00"
---
# keep は、fresh と同じ読み込みの前提が成り立たないとき、何も書かずに終える

- ステータス: stable
- 日付: 2027-01-02
- 関連: [据え置きの記録は、下流の item を 1 つ取る keep で、当たる記録の無い見直しの候補のすべてに 1 度に書く](keep-records-unrecorded-candidates-of-one-item-at-once.md), [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](scan-skips-fail-check-and-block-graph-commands.md), [構造の契約の sara check の項目に違反するグラフでは、gap・fresh・verify が処理を始めずに終える](sara-check-violations-stop-gap-fresh-and-verify.md), [fresh は、有効な item の判定に使う時刻を読めないとき、処理を始めずに終える](fresh-stops-when-judgement-timestamps-unreadable.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定

## 背景

`keep` は、渡された item の見直しの候補に記録を書く
（[据え置きの記録は、下流の item を 1 つ取る keep で、当たる記録の無い見直しの候補のすべてに 1 度に書く](keep-records-unrecorded-candidates-of-one-item-at-once.md)）。
候補は、`fresh` と同じく、ドキュメントグラフの辺と frontmatter の時刻から導く。`fresh` は、次の 3 つのどれかがあるとき、
処理を始めずに exit code 2 で終わる。

- 読み飛ばしたファイル（[読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](scan-skips-fail-check-and-block-graph-commands.md)）
- 構造の契約の「`sara check`」の項目の違反（[構造の契約の sara check の項目に違反するグラフでは、gap・fresh・verify が処理を始めずに終える](sara-check-violations-stop-gap-fresh-and-verify.md)）
- 有効な item の判定に使う時刻を読めないこと（[fresh は、有効な item の判定に使う時刻を読めないとき、処理を始めずに終える](fresh-stops-when-judgement-timestamps-unreadable.md)）

この 3 つがあるときに、`keep` が記録を書いてよいかを決める必要がある。

## 決定

読み飛ばしたファイル、構造の契約の「`sara check`」の項目の違反、有効な item の判定に使う時刻を読めないことのどれかがあるとき、
`keep` は `fresh` と同じく、入力の誤りとして exit code 2 で終わり、何も書かない。渡された item と関わりの無い item にあるときも
同じにする。

## 根拠

記録を書く相手は、`fresh` が挙げる候補である。`fresh` が候補を挙げられないグラフでは、何に対する記録かを `fresh` の結果で
確かめられない。

## 棄却した代替案

### 渡された item と、その上流だけを見る

候補の判定が、`fresh` と食い違いうる。
