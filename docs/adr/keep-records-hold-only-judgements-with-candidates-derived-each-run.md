---
id: "ADR-fc12224d-5990-4cac-bf2a-97b7d80f422b"
type: adr
name: "据え置きの記録だけを残し、見直しの候補は実行のたびに frontmatter の時刻から導く"
description: "残すのは、下流を更新せずそのままにするという判断の記録だけにし、見直しの候補の一覧はファイルに書き出さず、実行のたびに frontmatter の時刻から導く。"
section: verification
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
  - "REQ-80056465-11e5-4d3c-8b1c-03c6a45d24dd"
references:
  - "ADR-74162ab6-e6be-46ae-be88-b7ad55d629c5"
  - "ADR-beafccbb-31fc-40a4-9c4e-ff65ccb80bf9"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:22:02+09:00"
---
# 据え置きの記録だけを残し、見直しの候補は実行のたびに frontmatter の時刻から導く

- ステータス: stable
- 日付: 2027-01-02
- 関連: [refines のほかの伝播する relation で上流が新しくなった item は、見直しの候補として挙げるだけにする](review-candidates-only-listed-for-other-propagating-relations.md), [基準時刻は、generated.at と、それ以降の verified の at のうち最も新しい時刻にする](reference-time-from-generated-at-and-later-verified.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定

## 背景

見直しの候補は挙げるだけで、人の確認を必須にしない（[refines のほかの伝播する relation で上流が新しくなった item は、見直しの候補として挙げるだけにする](review-candidates-only-listed-for-other-propagating-relations.md)）。
候補になった下流を読み、直さなくてよいと判断しても、その判断はどこにも残らない。次に候補を見た者は、まだ読んでいない候補と、
読んだうえでそのままにした候補を見分けられない。判断を残すために、何をファイルに持つかを決める必要がある。

## 決定

- ファイルに残すのは、見直しの候補を更新せずそのままにするという判断の記録だけにする。この記録を「据え置きの記録」と呼ぶ
- 記録 1 件は、下流の item、上流の item、判断したときの上流の `generated.at`、記録した者、記録した時刻、理由の文を持つ
- 見直しの候補の一覧はファイルに書き出さない。実行のたびに、上流の `generated.at` と下流の基準時刻から導く
- 据え置きの記録は `verified` ではなく、基準時刻を動かさない

基準時刻は [基準時刻は、generated.at と、それ以降の verified の at のうち最も新しい時刻にする](reference-time-from-generated-at-and-later-verified.md) が決める。

## 根拠

候補かどうかは、frontmatter の時刻だけで決まる。時刻から導けるものをファイルにも持つと、同じ事実が 2 か所に分かれる。
時刻から導けないのは、読んだうえでそのままにしたという判断だけなので、それだけを残せば足りる。

## 棄却した代替案

### 候補の一覧そのものをファイルに書き出し、1 件ごとに状態を持たせる

書き出しを忘れると、一覧が frontmatter の時刻と食い違う。ブランチごとに一覧が変わるので、マージで衝突する。
