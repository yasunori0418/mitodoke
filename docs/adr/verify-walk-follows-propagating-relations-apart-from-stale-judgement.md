---
id: "ADR-bf8f1365-3494-4853-8d70-fa938bb0c5f1"
type: adr
name: "verify の対話は、再確認待ちの判定とは別に、伝播する relation のすべてをたどって経路と下流を確認の対象にする"
description: "verify の対話は、根の solution から子の item を 1 段ずつ人に選ばせ、根から選んだ item までの経路と、選んだ item の下流のすべてを確認の対象にする。子の item は、再確認待ちの判定に使う refines に限らず、組み込みの 7 つの relation と、設定で伝播を宣言した独自の relation でたどる。"
section: verification
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
supersedes:
  - "ADR-6c9fbfe1-67d5-4c69-8423-a96d912878e5"
references:
  - "ADR-63b0da0e-80be-43dc-8be3-67dc91836910"
  - "ADR-a0a36ae1-d881-4e5d-b568-d33ec9c20ae7"
  - "ADR-319f319a-e826-4709-a779-55155e332340"
  - "ADR-b043c22d-601a-468f-baed-8dc9d06f3f06"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T21:49:44+09:00"
---
# verify の対話は、再確認待ちの判定とは別に、伝播する relation のすべてをたどって経路と下流を確認の対象にする

- ステータス: stable
- 日付: 2027-01-02
- 関連: [再確認待ちは、refines の辺だけで判定する](stale-judged-only-on-refines-edges.md), [見直しの候補の判定は、設定で宣言した独自の relation も辿る](declared-custom-relations-propagate-review-candidates.md), [item を指定しない verify は、枝の根からの最も長い経路で層を決め、どの item もその上流より先に示さない](verify-walk-layers-by-longest-path.md), [verify の対話は、再確認待ちの item を確認済みとせずに確認の対象にする](interactive-verify-offers-items-awaiting-reconfirmation-as-unconfirmed.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定。verify の確認の対象は、根から選んだ item までの経路と、選んだ item の下流のすべてにする ADR を書き直した

## 背景

要件
[verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md)
は、対話が枝を選び、枝の item を上流から順に示すと定める。枝の中身と選び方、枝をたどる relation を決める必要がある。

再確認待ちは `refines` の辺だけで判定し（[再確認待ちは、refines の辺だけで判定する](stale-judged-only-on-refines-edges.md)）、
ほかの伝播する relation は見直しの候補の判定に使う。対話が人の確認を記録する item には、再確認待ちの item のほかに、
人の確認がまだ無い item もある。

## 決定

- `solution` を起点に選んだときは、根の `solution` から、子の item を 1 段ずつ人に選ばせる。どの段でも、いま選んでいる item で枝を決められる。子の item が無い item まで降りたときは、その item で枝が決まる
- 子の item は、いま選んでいる item を、伝播する relation で指している item とする。組み込みの `refines`・`derives_from`・`satisfies`・`threatens`・`mitigates`・`covers`・`follows` と、設定で伝播を宣言した独自の relation である。再確認待ちの判定に使う relation とは別に決める
- 選んだ枝の確認の対象は、根から選んだ item までの経路の item と、選んだ item の下流のすべての item とする

## 根拠

伝播する relation のすべてをたどれば、人の確認がまだ無い下流の item にも、枝を降りて届く。
[verify の対話は、再確認待ちの item を確認済みとせずに確認の対象にする](interactive-verify-offers-items-awaiting-reconfirmation-as-unconfirmed.md)
の根拠は、挙げるコマンドが挙げた再確認待ちの item のすべてを、対話でたどって確かめられることである。たどる relation は
`refines` を含むので、この根拠も保たれる。

経路の item を対象に含めるのは、上流から順に読めば前提を確かめてから下流を読める、という
[item を指定しない verify は、枝の根からの最も長い経路で層を決め、どの item もその上流より先に示さない](verify-walk-layers-by-longest-path.md)
の根拠を保つためである。

## 棄却した代替案

### 再確認待ちの判定と同じく、`refines` だけをたどる

対話が `solution` から `use_case` までしか降りられず、人の確認の無い下流の item を枝から選べなくなる。

### 組み込みの 7 つの relation だけをたどる

独自の relation だけで上流につながる item を、対話から選べなくなる。

### 確認の対象を、選んだ item の下流だけにする

経路の item を飛ばすと、上流から順に読めば前提を確かめてから下流を読める、という根拠が成り立たない。
