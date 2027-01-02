---
id: "ADR-b043c22d-601a-468f-baed-8dc9d06f3f06"
type: adr
name: "verify の対話は、再確認待ちの item を確認済みとせずに確認の対象にする"
description: "verify の対話は、人の確認が無い item に加えて、fresh と同じ条件で再確認待ちの item も、確認済みとせずに候補と対象に出す。"
section: verification
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
  - "INF-dee49f6e-3499-4d26-9a97-2cd6e03a5d0f"
supersedes:
  - "ADR-a2bcce79-68d7-4286-a9b8-d8a0f4072acc"
references:
  - "ADR-c715e4e8-b7d5-4729-aa09-ad44bb7214fa"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T01:36:31+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:10+09:00"
---
# verify の対話は、再確認待ちの item を確認済みとせずに確認の対象にする

- ステータス: stable
- 日付: 2026-12-31
- 関連: [再確認待ちは、設定で宣言した独自の relation も辿る](custom-relations-declare-staleness-propagation.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定。人の確認を記録する対話が再確認待ちの item を確認の対象にする ADR の、all のオプションのほかの決定を書き直した

## 背景

人の確認の記録には、確かめ直しが要る item を挙げるコマンド（`fresh`）と、人の確認を記録する対話（`verify -i`）の
2 つが関わる。

自身は変わらず、上流だけが変わった item は、過去の `verified` が自身の `generated.at` より新しい。`generated.at` 以降の
人の確認があることだけで確認済みと決めると、この item は、`fresh` が再確認待ちとして挙げるのに、対話では
確認済みになって選べない。

## 決定

`verify` の対話は、再確認待ちの item も確認の対象にする。

- 確認済みの item は、`generated.at` 以降の `human:` の `verified` を持ち、再確認待ちでない item とする
- 再確認待ちの判定は、`fresh` が再確認待ちとして報告するのと同じ条件にする。条件は要件
  [下流の item の基準時刻より上流の generated.at が新しければ、下流を再確認待ちとして報告する](../requirements/staleness-judgement.md) と
  [再確認待ちは、設定で宣言した独自の relation も辿る](custom-relations-declare-staleness-propagation.md) が持つ
- 再確認待ちの item は、候補に「確認済み」の印を付けずに出し、確認の対象に入れる

確認済みの item の扱いは
[verify は all のオプションを持たず、対話は確認済みの item を確認の対象にしない](verify-has-no-all-option-and-never-targets-confirmed-items.md)
が決める。

## 根拠

再確認待ちは、人の確認を記録すると解消する。記録した時刻が基準時刻になり、上流の `generated.at` より新しく
なるからである。解消の手段である対話が、解消すべき item を選べなければ、挙げた結果を使えない。

2 つのコマンドの条件を揃えると、挙げるコマンドが挙げた item のすべてを、対話でたどって確かめられる。

確認済みの印を、人の確認があることではなく、いま確かめ直しが要らないことの印にすると、候補の一覧から
残りの作業が読み取れる。

## 棄却した代替案

### 記録する対話から、挙げるコマンドを呼んで再確認待ちの一覧を受け取る

判定を 1 か所に置けるが、対話のたびにグラフの検証を 2 回実行する。判定は基準時刻の比較だけで、契約テストで
両方の結果が揃うことを確かめられる。

### 挙げるコマンドの条件を、記録する対話に合わせる

自身の `generated.at` 以降に人の確認があれば再確認待ちにしない、という条件にすると、上流が変わっても
下流が挙がらなくなる。上流の変更で確かめ直しが要る下流を挙げるという、再確認待ちの目的が失われる。
