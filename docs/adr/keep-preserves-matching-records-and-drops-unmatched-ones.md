---
id: "ADR-5fd843bc-fb69-409e-93bf-140602210655"
type: adr
name: "keep は、渡された item の記録のうち、まだ当たっているものを残し、当たらないものを落として、上流ごとに 1 つだけにする"
description: "keep が記録のファイルを書くとき、渡された item の記録は、まだ当たっているものを変えずに残し、当たらないものを落とすか新しい記録で置き換え、ほかの item の記録は変えない。"
section: verification
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
  - "REQ-21b7d950-c68d-452e-9c3e-bc23b2498886"
  - "REQ-923588d9-7f6a-499f-9afd-1fed7e7420db"
references:
  - "ADR-26447f75-8fbe-4d26-b1fc-7a64b15feb57"
  - "ADR-37ca0d47-53ed-4b0f-b8c5-c4d73d0e0113"
  - "ADR-827080c3-4f78-46c9-83e2-b56a8589e9e7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:47:33+09:00"
---
# keep は、渡された item の記録のうち、まだ当たっているものを残し、当たらないものを落として、上流ごとに 1 つだけにする

- ステータス: stable
- 日付: 2027-01-02
- 関連: [据え置きの記録は、下流の item を 1 つ取る keep で、当たる記録の無い見直しの候補のすべてに 1 度に書く](keep-records-unrecorded-candidates-of-one-item-at-once.md), [据え置きの記録は、上流の generated.at が記録と同じ時刻のあいだだけ候補に当てる](keep-record-matches-while-upstream-generated-at-is-same-instant.md), [据え置きの記録は、設定ファイルのあるディレクトリの .mitodoke/keep.toml 1 つに、下流と上流の ID の順で並べて置く](keep-records-in-one-toml-file-sorted-by-item-and-upstream.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定

## 背景

`keep` は、当たる記録の無い見直しの候補にだけ記録を書く
（[据え置きの記録は、下流の item を 1 つ取る keep で、当たる記録の無い見直しの候補のすべてに 1 度に書く](keep-records-unrecorded-candidates-of-one-item-at-once.md)）。
渡された item には、前に書いた記録が残っていることがある。その中には、まだ候補に当たるものと、上流が変わったり辺が外れたりして
当たらなくなったものがある（[据え置きの記録は、上流の generated.at が記録と同じ時刻のあいだだけ候補に当てる](keep-record-matches-while-upstream-generated-at-is-same-instant.md)）。
記録はすべての item で 1 つのファイルに置くので
（[据え置きの記録は、設定ファイルのあるディレクトリの .mitodoke/keep.toml 1 つに、下流と上流の ID の順で並べて置く](keep-records-in-one-toml-file-sorted-by-item-and-upstream.md)）、
ほかの item の記録も同じファイルにある。書くときに、いまある記録をどう扱うかを決める必要がある。

## 決定

`keep` が記録のファイルを書くとき、いまある記録を次のように扱う。

- 渡された item の記録のうち、まだ当たっているものは、変えずに残す
- 渡された item の記録のうち、当たらなくなったものは、同じ上流に新しい記録を書くなら置き換え、書かないなら落とす。上流 1 つに、記録は 1 つだけになる
- ほかの item の記録は、当たらないものも変えずに残す
- まだ当たっている記録の理由を直したいときは、その記録の表だけを記録のファイルから消してから、`keep` を実行する
- 一時ファイルに書いてから、記録のファイルを置き換える。ファイルにあったコメントは残さない

## 根拠

まだ当たっている記録は、いまの上流の本文を読んで下した判断である。別の者が別の理由で残したものでも、有効な判断として残す。

当たらなくなった記録は、どの候補にも使われない。その item の記録を書き直すときに落とせば、使わない記録が積もらない。

一時ファイルに書いてから置き換えれば、書き込みが途中で失敗しても、元の記録のファイルが残る。

## 棄却した代替案

### 候補のすべてに書き、まだ当たっている記録も上書きする

別の者が別の理由で残した、まだ当たっている判断が消える。

### 当たらない記録を、ファイルに履歴として残す

履歴は git に残る。ファイルにも残すと、読むたびに飛ばす記録が増える。

### ほかの item の当たらない記録も落とす

1 回の実行の差分が関係の無い item に広がり、ブランチどうしの衝突が増える。
