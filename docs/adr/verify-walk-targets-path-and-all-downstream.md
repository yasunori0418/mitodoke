---
id: "ADR-6c9fbfe1-67d5-4c69-8423-a96d912878e5"
type: adr
name: "verify の確認の対象は、根から選んだ item までの経路と、選んだ item の下流のすべてにする"
description: "item を指定しない verify は、根の solution から子の item を 1 段ずつ人に選ばせ、根から選んだ item までの経路と、選んだ item の下流のすべてを確認の対象にする。子の item は、再確認待ちの判定と同じ relation でたどる。"
section: verification
status: deprecated
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
references:
  - "ADR-319f319a-e826-4709-a779-55155e332340"
  - "ADR-c715e4e8-b7d5-4729-aa09-ad44bb7214fa"
  - "ADR-b043c22d-601a-468f-baed-8dc9d06f3f06"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T02:50:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:45+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:27:22+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:38+09:00"
---
# verify の確認の対象は、根から選んだ item までの経路と、選んだ item の下流のすべてにする

> **廃止（2027-01-02）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 根の `solution` から子の item を 1 段ずつ選ばせ、どの段でも枝を決められる → [verify の対話は、再確認待ちの判定とは別に、伝播する relation のすべてをたどって経路と下流を確認の対象にする](verify-walk-follows-propagating-relations-apart-from-stale-judgement.md)
> - 子の item を、再確認待ちの判定でたどる relation で決める → 再確認待ちの判定とは別に、伝播する relation のすべてで決める決定に変えて [verify の対話は、再確認待ちの判定とは別に、伝播する relation のすべてをたどって経路と下流を確認の対象にする](verify-walk-follows-propagating-relations-apart-from-stale-judgement.md)
> - 確認の対象を、経路の item と下流のすべての item とする → [verify の対話は、再確認待ちの判定とは別に、伝播する relation のすべてをたどって経路と下流を確認の対象にする](verify-walk-follows-propagating-relations-apart-from-stale-judgement.md)

- ステータス: deprecated
- 日付: 2026-12-09
- 関連: [item を指定しない verify は、枝の根からの最も長い経路で層を決め、どの item もその上流より先に示さない](verify-walk-layers-by-longest-path.md), [再確認待ちは、設定で宣言した独自の relation も辿る](custom-relations-declare-staleness-propagation.md), [verify の対話は、再確認待ちの item を確認済みとせずに確認の対象にする](interactive-verify-offers-items-awaiting-reconfirmation-as-unconfirmed.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。写した契約テストの期待にだけある verify の挙動を、要件に起こすと決めた

## 背景

要件
[verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md)
は、選んだ枝の item を上流から順に表示するとだけ書き、枝の中身と選び方を定めていない。写した契約テストは、
根の `solution` から子の item を 1 段ずつ選び、どの段でも枝を決められ、確認の対象が根から選んだ item までの経路と、
選んだ item の下流のすべてであることを期待する。契約テストがたどる relation は組み込みの 7 つで、フィクスチャに
独自の relation は無い。

同じ要件は、item が再確認待ちかを `fresh` と同じ条件で判定すると定める。その判定は、設定で伝播を宣言した独自の
relation もたどる（[再確認待ちは、設定で宣言した独自の relation も辿る](custom-relations-declare-staleness-propagation.md)）。

## 決定

- `solution` を起点に選んだときは、根の `solution` から、子の item を 1 段ずつ人に選ばせる。どの段でも、いま選んでいる item で枝を決められる。子の item が無い item まで降りたときは、その item で枝が決まる
- 子の item は、いま選んでいる item を、再確認待ちの判定でたどる relation で指している item とする。組み込みの `refines`・`derives_from`・`satisfies`・`threatens`・`mitigates`・`covers`・`follows` と、設定で伝播を宣言した独自の relation である
- 選んだ枝の確認の対象は、根から選んだ item までの経路の item と、選んだ item の下流のすべての item とする

独自の relation をたどる点は写した契約テストに無く、要件の再確認待ちの判定から導いた。

## 根拠

[verify の対話は、再確認待ちの item を確認済みとせずに確認の対象にする](interactive-verify-offers-items-awaiting-reconfirmation-as-unconfirmed.md)
の根拠は、挙げるコマンドが挙げた item のすべてを、対話でたどって確かめられることである。独自の relation で
再確認待ちになった item に枝が届かなければ、この根拠が崩れる。

経路の item を対象に含めるのは、上流から順に読めば前提を確かめてから下流を読める、という
[item を指定しない verify は、枝の根からの最も長い経路で層を決め、どの item もその上流より先に示さない](verify-walk-layers-by-longest-path.md)
の根拠を保つためである。

## 棄却した代替案

### 組み込みの 7 つの relation だけをたどる

独自の relation だけで上流につながる item が、再確認待ちとして挙がるのに対話から選べなくなる。

### 確認の対象を、選んだ item の下流だけにする

経路の item を飛ばすと、上流から順に読めば前提を確かめてから下流を読める、という根拠が成り立たない。
