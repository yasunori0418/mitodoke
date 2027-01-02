---
id: "ADR-ce5070ca-7fdd-4d2e-9560-125645ec1a83"
type: adr
name: "fresh は、当たる据え置きの記録を見直しの候補の上流に添え、候補を一覧に残す"
description: "fresh は、見直しの候補の上流に当たる据え置きの記録があれば、その要素に kept として記録した者・時刻・理由を添え、記録があっても候補を一覧から外さない。"
section: json-output
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
  - "REQ-80056465-11e5-4d3c-8b1c-03c6a45d24dd"
references:
  - "ADR-37ca0d47-53ed-4b0f-b8c5-c4d73d0e0113"
  - "ADR-73cfd36a-6518-4354-90ab-81c75c78d6ef"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:22:03+09:00"
---
# fresh は、当たる据え置きの記録を見直しの候補の上流に添え、候補を一覧に残す

- ステータス: stable
- 日付: 2027-01-02
- 関連: [据え置きの記録は、上流の generated.at が記録と同じ時刻のあいだだけ候補に当てる](keep-record-matches-while-upstream-generated-at-is-same-instant.md), [見直しの候補は fresh の result.info に並べ、item にも契約にもしない](review-candidates-placed-in-fresh-result-info-not-as-items.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定

## 背景

`fresh` は、見直しの候補を `result.info` の `review_candidates` に並べ、候補ごとに新しい上流を `upstreams` に持たせる
（[見直しの候補は fresh の result.info に並べ、item にも契約にもしない](review-candidates-placed-in-fresh-result-info-not-as-items.md)）。上流に当たる据え置きの記録があるとき
（[据え置きの記録は、上流の generated.at が記録と同じ時刻のあいだだけ候補に当てる](keep-record-matches-while-upstream-generated-at-is-same-instant.md)）、それを結果のどこに
出し、候補をどう扱うかを決める必要がある。

## 決定

- `review_candidates` の `upstreams` の要素は、その上流に当たる据え置きの記録があれば、`id`・`relation`・`at` に加えてキー `kept` を持つ。`kept` は、記録した者の `by`、記録した時刻の `at`、理由の文の `reason` を持つ
- 同じ上流を 2 つの relation で指すときは、2 つの要素のどちらにも、同じ記録の `kept` を加える
- 当たる記録が無ければ、`kept` を置かない
- 記録があっても、候補は一覧に残す

## 根拠

据え置きの判断は、人以外に任せてよい。任せた判断が、誰が、いつ、どの理由で下したかと一緒に候補の一覧に出ていれば、人があとから
確かめられる。

上流の要素に添えるのは、記録が下流と上流の組ごとに残るためである。上流を 2 つ持つ候補で、片方だけに記録があることも読み取れる。
`upstreams` の要素の単位と並び順は、`kept` を加えても変わらない。

## 棄却した代替案

### 記録を書くサブコマンドを `dismiss` と名付ける

サブコマンドの名前は `keep` にする。`dismiss` は候補を消す動作に読めるが、記録があっても候補は一覧に残るので、名前が動きと
食い違う。
