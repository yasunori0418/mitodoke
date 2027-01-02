---
id: "ADR-5c1ed073-4278-42e8-b419-dd8858807010"
type: adr
name: "据え置きの記録は、理由の文を必須で持つ"
description: "据え置きの記録は理由の文を必須で持ち、keep は理由を --reason で受け取り、無いか受け付けない文なら引数の誤りとして何も書かずに終える。"
section: commands
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
  - "REQ-923588d9-7f6a-499f-9afd-1fed7e7420db"
references:
  - "ADR-26447f75-8fbe-4d26-b1fc-7a64b15feb57"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:37:14+09:00"
---
# 据え置きの記録は、理由の文を必須で持つ

- ステータス: stable
- 日付: 2027-01-02
- 関連: [据え置きの記録は、下流の item を 1 つ取る keep で、当たる記録の無い見直しの候補のすべてに 1 度に書く](keep-records-unrecorded-candidates-of-one-item-at-once.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定

## 背景

据え置きの記録は、見直しの候補になった下流を更新せずそのままにする判断を残す
（[据え置きの記録は、下流の item を 1 つ取る keep で、当たる記録の無い見直しの候補のすべてに 1 度に書く](keep-records-unrecorded-candidates-of-one-item-at-once.md)）。
記録した者と時刻だけでは、なぜ直さなくてよいと判断したのかが分からない。理由を記録に持たせるか、持たせるなら必須にするかを
決める必要がある。

## 決定

- 据え置きの記録は、理由の文を必ず持つ
- `keep` は、理由の文をオプション `--reason` で受け取る。無いとき、空白だけのとき、改行とタブのほかの制御文字を含むときは、引数の誤りとして何も書かずに終わる

## 根拠

据え置きの判断は、人以外に任せてよい。任せた判断に理由が添えてあれば、人があとから、その判断でよかったかを確かめられる。

## 棄却した代替案

### 理由を持たせない

直さなかった判断を、あとから確かめる材料が残らない。

### 理由を任意にする

エージェントが省いたときに、理由の無い記録だけが積もる。
