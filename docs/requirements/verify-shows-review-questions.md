---
id: "REQ-73949e27-20a9-4df4-9265-a7d7048d22fe"
type: requirement
name: "verify は、solution と use_case の確認を記録する前に確認の問いを表示する"
description: "mitodoke verify は solution と use_case に人の確認を記録する前に、その型に当てる確認の問いを表示し、答えは記録しない。"
section: commands
status: stable
derives_from:
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T02:50:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:00:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:23+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:54+09:00"
---
# verify は、solution と use_case の確認を記録する前に確認の問いを表示する

## 仕様

- `solution` か `use_case` の item に人の確認を記録するとき、記録する前に、その型に当てる[確認の問い](../ubiquitous-language/review-question.md)を表示する。問いは、`review_question_for` がその型を指す `quality` の item から読む。適用先の製品が足した問いも表示する
- 答えはグラフに置かず、記録するのは人の確認だけにする
- 確認の問いとして表示するのは、`quality` の item の本文の最初の「## 仕様」節の中身とする。節の見出しと、中身の前後の空行は表示せず、節の中の小節は含める。節は、次の `##` の見出しの前か、本文の末尾で終わる
- 「## 仕様」節を持たない `quality` の item は、H1 を含む本文の全体を問いとして表示する
- 同じ型を指す `quality` の item が複数あるときは、その問いを `quality` の ID の順に続けて表示する
- `status` が `deprecated` の `quality` の item は、確認の問いを持つ item に数えない。その型を指す有効な `quality` の item が無いときは、問いを表示せずに記録する
- 問いは、`mitodoke verify -i` では標準出力に、`mitodoke verify <item>` では標準エラーに出す
- コメントのエディタを開くときは、その初期の文面に、表示した確認の問いを `#` で始まる行として載せる

## 出典

根拠の決定は次の ADR が持つ。

- [solution と use_case は、確認の問いに人が答える妥当性確認でカバーする](../adr/upper-layers-validated-by-review-questions.md)
- [確認の問いは、quality の本文の最初の仕様の節の中身を出す](../adr/review-questions-shown-from-first-specification-section.md)
- [同じ型を指す確認の問いが複数あるときは、quality の ID の順につないで出す](../adr/review-questions-shown-in-id-order.md)
- [確認の問いを持つ quality が無い型では、問いを出さずに記録できる](../adr/recording-allowed-without-review-questions.md)
- [コメントのエディタの初期の文面に、確認の問いをコメントの行として載せる](../adr/review-questions-placed-in-comment-editor.md)
- [verify に item を渡した実行は、対話を持たずに 1 本の人の確認を記録する](../adr/verify-with-item-records-without-dialogue.md)
- [verify は、status が deprecated の quality が持つ確認の問いを表示しない](../adr/deprecated-review-questions-not-shown.md)
- [verify の対話は stdout に表示し、候補は番号の入力で選ばせる](../adr/verify-dialogue-shown-on-stdout-with-choices-entered-as-numbers.md)
