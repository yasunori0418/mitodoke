---
id: "ADR-a2bcce79-68d7-4286-a9b8-d8a0f4072acc"
type: adr
name: "人の確認を記録する対話は、再確認待ちの item を確認済みとせずに確認の対象にする"
description: "人の確認を記録する対話は、人の確認が無い item に加えて、fresh と同じ条件で再確認待ちの item も確認済みとせずに候補と対象に出し、--all では確認済みの item も対象にする。"
section: verification
status: deprecated
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
  - "INF-dee49f6e-3499-4d26-9a97-2cd6e03a5d0f"
supersedes:
  - "ADR-86f40696-4413-4ab9-b8ff-f053d1eb1c63"
references:
  - "ADR-c715e4e8-b7d5-4729-aa09-ad44bb7214fa"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:38:42+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:27:21+09:00"
---
# 人の確認を記録する対話は、再確認待ちの item を確認済みとせずに確認の対象にする

> **廃止（2027-01-01）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 再確認待ちの item も確認の対象にする → [verify の対話は、再確認待ちの item を確認済みとせずに確認の対象にする](interactive-verify-offers-items-awaiting-reconfirmation-as-unconfirmed.md)
> - 確認済みの item は、`generated.at` 以降の `human:` の `verified` を持ち、再確認待ちでない item とする → [verify の対話は、再確認待ちの item を確認済みとせずに確認の対象にする](interactive-verify-offers-items-awaiting-reconfirmation-as-unconfirmed.md)
> - 再確認待ちの判定は、`fresh` が再確認待ちとして報告するのと同じ条件にする → [verify の対話は、再確認待ちの item を確認済みとせずに確認の対象にする](interactive-verify-offers-items-awaiting-reconfirmation-as-unconfirmed.md)
> - 再確認待ちの item は、候補に「確認済み」の印を付けずに出し、確認の対象に入れる → [verify の対話は、再確認待ちの item を確認済みとせずに確認の対象にする](interactive-verify-offers-items-awaiting-reconfirmation-as-unconfirmed.md)
> - `--all` を付けた実行では、確認済みの item も確認の対象にする → `--all` を持たない決定に変えて [verify は all のオプションを持たず、対話は確認済みの item を確認の対象にしない](verify-has-no-all-option-and-never-targets-confirmed-items.md)

- ステータス: deprecated
- 日付: 2026-12-20
- 関連: [再確認待ちは、設定で宣言した独自の relation も辿る](custom-relations-declare-staleness-propagation.md), [verify の確認の対象は、根から選んだ item までの経路と、選んだ item の下流のすべてにする](verify-walk-targets-path-and-all-downstream.md), [verify の all のオプションは、確認済みの item を候補と一覧にも出し、deprecated の item は出さない](verify-all-option-offers-confirmed-items-in-candidates.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。人の確認を記録する対話は、再確認待ちの item も確認の対象にする ADR を書き直した

## 背景

人の確認の記録には、確かめ直しが要る item を挙げるコマンド（`fresh`）と、人の確認を記録する対話（`verify`）の
2 つが関わる。

自身は変わらず、上流だけが変わった item は、過去の `verified` が自身の `generated.at` より新しい。`generated.at` 以降の
人の確認があることだけで確認済みと決めると、この item は、`fresh` が再確認待ちとして挙げるのに、対話では
確認済みになって選べない。

## 決定

人の確認を記録する対話は、再確認待ちの item も確認の対象にする。

- 確認済みの item は、`generated.at` 以降の `human:` の `verified` を持ち、再確認待ちでない item とする
- 再確認待ちの判定は、`fresh` が再確認待ちとして報告するのと同じ条件にする。条件は要件
  [下流の item の基準時刻より上流の generated.at が新しければ、下流を再確認待ちとして報告する](../requirements/staleness-judgement.md) と
  [再確認待ちは、設定で宣言した独自の relation も辿る](custom-relations-declare-staleness-propagation.md) が持つ
- 再確認待ちの item は、候補に「確認済み」の印を付けずに出し、確認の対象に入れる
- `--all` を付けた実行では、確認済みの item も確認の対象にする

## 根拠

再確認待ちは、人の確認を記録すると解消する。記録した時刻が基準時刻になり、上流の `generated.at` より新しく
なるからである。解消の手段である対話が、解消すべき item を選べなければ、挙げた結果を使えない。

2 つのコマンドの条件を揃えると、挙げるコマンドが挙げた item のすべてを、対話でたどって確かめられる。

確認済みの印を、人の確認があることではなく、いま確かめ直しが要らないことの印にすると、候補の一覧から
残りの作業が読み取れる。

## 棄却した代替案

### 再確認待ちの item は `--all` を付けて確かめる

`--all` は確認済みの item をすべて対象にする。再確認待ちの item と、確かめ直しが要らない item を区別できず、
人が一覧と突き合わせながら、関係の無い item を 1 件ずつ飛ばすことになる。

### 記録する対話から、挙げるコマンドを呼んで再確認待ちの一覧を受け取る

判定を 1 か所に置けるが、対話のたびにグラフの検証を 2 回実行する。判定は基準時刻の比較だけで、契約テストで
両方の結果が揃うことを確かめられる。

### 挙げるコマンドの条件を、記録する対話に合わせる

自身の `generated.at` 以降に人の確認があれば再確認待ちにしない、という条件にすると、上流が変わっても
下流が挙がらなくなる。上流の変更で確かめ直しが要る下流を挙げるという、再確認待ちの目的が失われる。
