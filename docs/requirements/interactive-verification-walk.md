---
id: "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
type: requirement
name: "item を指定しない verify は、対話で選んだ枝を上流から順にたどって人の確認を記録する"
description: "item を指定しない mitodoke verify は、対話で枝を選ばせ、上流から順に item を表示して人の確認を記録し、表示のビューアとコメントのエディタを mitodoke.yaml で設定できるようにする。"
section: commands
status: stable
derives_from:
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
generated:
  by: "claude-code/claude-fable-5-2"
  at: "2026-12-05T22:32:24+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:59:46+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:42:10+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:51:50+09:00"
---
# item を指定しない verify は、対話で選んだ枝を上流から順にたどって人の確認を記録する

## 仕様

- item を指定しない `mitodoke verify` は、人に対話でグラフの枝を選ばせ、選んだ枝の item を上流から順に表示する。人が確認した item に、人の確認を記録する
- どの item も、その上流の item より先に表示しない
- item の層は、枝の根からたどる最も長い経路の長さで決める。複数の経路で届く item は 1 度だけ、最も深い層で表示する
- 同じ層の中は ID の順に表示する
- `generated.at` 以降に `by` が `human:` で始まる `verified` の要素を持ち、再確認待ちでない item を、確認済みとして扱う。人の確認を持っていても、再確認待ちの item は確認済みとしない
- item が再確認待ちかは、`fresh` が再確認待ちとして報告するのと同じ条件で判定する
- `status` が `deprecated` の item と、確認済みの item は表示しない。確認済みの item は、その下に確認の対象の item が残っているときに限って、選ぶ枝として示す
- 確認を記録するときに、人はコメントを入力できる
- item の表示に使うビューアと、コメントの入力に使うエディタは、`mitodoke.yaml` で設定できる

再確認待ちの条件は
[下流の item の基準時刻より上流の generated.at が新しければ、下流を再確認待ちとして報告する](staleness-judgement.md)、
人の確認を記録してよい実行の条件は
[verify は端末での人の入力があるときだけ人の確認を記録する](human-verification-recording.md)、
`solution` と `use_case` で記録の前に示す確認の問いは
[verify は、solution と use_case の確認を記録する前に確認の問いを表示する](verify-shows-review-questions.md)
が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [item を指定しない verify は、対話で選んだ枝を上流から順にたどり、ビューアとエディタを設定で選べる](../adr/verify-walks-branch-interactively.md)
- [item を指定しない verify は、枝の根からの最も長い経路で層を決め、どの item もその上流より先に示さない](../adr/verify-walk-layers-by-longest-path.md)
- [人の確認を記録する対話は、再確認待ちの item も確認の対象にする](../adr/verify-offers-items-awaiting-reconfirmation.md)
