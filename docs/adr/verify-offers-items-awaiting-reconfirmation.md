---
id: "ADR-86f40696-4413-4ab9-b8ff-f053d1eb1c63"
type: adr
name: "人の確認を記録する対話は、再確認待ちの item も確認の対象にする"
description: "人の確認を記録する対話は、人の確認が無い item に加えて、上流の generated.at が自身の基準時刻より新しい再確認待ちの item も、確認済みとせずに候補と対象に出す。"
section: verification
status: deprecated
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
  - id: "pull-182"
    resource: "https://github.com/yasunori0418/mitodoke/pull/182"
    title: "fix(sara-verify): 再確認待ちの item を確認の対象にする"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
  - "INF-dee49f6e-3499-4d26-9a97-2cd6e03a5d0f"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T18:35:44+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T22:53:41+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:27:01+09:00"
---
# 人の確認を記録する対話は、再確認待ちの item も確認の対象にする

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 再確認待ちの item も確認の対象にする → [人の確認を記録する対話は、再確認待ちの item を確認済みとせずに確認の対象にする](verify-targets-items-awaiting-reconfirmation-as-unconfirmed.md)
> - 確認済みの item は、`generated.at` 以降の `human:` の `verified` を持ち、再確認待ちでない item とする → [人の確認を記録する対話は、再確認待ちの item を確認済みとせずに確認の対象にする](verify-targets-items-awaiting-reconfirmation-as-unconfirmed.md)
> - 再確認待ちの判定は、挙げるコマンドと同じ条件にする → 条件の中身（たどる relation）を書かずに要件と別の ADR に任せる決定に変えて [人の確認を記録する対話は、再確認待ちの item を確認済みとせずに確認の対象にする](verify-targets-items-awaiting-reconfirmation-as-unconfirmed.md)
> - 再確認待ちの item は、「確認済み」の印を付けずに候補に出し、確認の対象に入れる → [人の確認を記録する対話は、再確認待ちの item を確認済みとせずに確認の対象にする](verify-targets-items-awaiting-reconfirmation-as-unconfirmed.md)
> - 確認済みの item も対象にする `--all` の動作は変えない → [人の確認を記録する対話は、再確認待ちの item を確認済みとせずに確認の対象にする](verify-targets-items-awaiting-reconfirmation-as-unconfirmed.md)
> - 要件 `interactive-verification-walk` に確認済みの扱いと表示しない item を書く → 後継なし（完了した一回限りの作業）

- ステータス: deprecated
- 日付: 2026-12-05
- 関連: [上流より古い item と generated の更新漏れは機械的に列挙する](../quality/stale-items-enumerated-mechanically.md), GitHub Issue #160, `dev/scripts/sara-verify.sh`, `dev/scripts/sara-fresh.sh`
- 起点: issue #160 の PR をマージしたあとの再確認（2026-12-05）で、再確認待ちの item を人の確認の記録の対話から選べないことが分かり、確定

## 背景

確かめ直しが要る item を挙げるコマンドと、人の確認を記録する対話のコマンドが、別の条件で item を選んでいた。

- 挙げるコマンド（`sara-fresh`）は、上流の `generated.at` が自身の基準時刻より新しい item を、再確認待ちとして
  挙げる。基準時刻は、`generated.at` と、`generated.at` 以降の `verified[].at` のうち最も新しい時刻である
- 記録する対話（`sara-verify`）は、自身の `generated.at` 以降に `human:` の `verified` を持つ item を確認済みとし、
  候補と対象から外していた

自身は変わらず、上流だけが変わった item は、過去の `verified` が自身の `generated.at` より新しい。この item は、
再確認待ちとして挙がるのに、記録する対話では確認済みになって選べない。上流の文書をまとめて直したあとの
再確認で、再確認待ちが 49 件残り、記録する対話はそのどれも候補に出さなかった。

## 決定

人の確認を記録する対話は、再確認待ちの item も確認の対象にする。

- 確認済みの item は、`generated.at` 以降の `human:` の `verified` を持ち、再確認待ちでない item とする
- 再確認待ちの判定は、挙げるコマンドと同じ条件にする。`refines`・`derives_from`・`satisfies`・`threatens`・
  `mitigates`・`covers`・`follows` で指している、`deprecated` でない上流の `generated.at` が、自身の基準時刻より
  新しいことである
- 再確認待ちの item は、候補に「確認済み」の印を付けずに出し、確認の対象に入れる
- 確認済みの item も対象にする `--all` の動作は変えない

要件 [item を指定しない verify は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md)
には、確認済みの扱いと、確認済みの item と `deprecated` の item を表示しないことを書く。

## 根拠

再確認待ちは、人の確認を記録すると解消する。記録した時刻が基準時刻になり、上流の `generated.at` より新しく
なるからである。解消の手段である対話が、解消すべき item を選べなければ、挙げた結果を使えない。

2 つのコマンドの条件を揃えると、挙げるコマンドが挙げた item のすべてを、対話でたどって確かめられる。実物の
文書で、対話の対象と再確認待ちの一覧が同じ 49 件になることを確かめた。

確認済みの印を、人の確認があることではなく、いま確かめ直しが要らないことの印にすると、候補の一覧から
残りの作業が読み取れる。

## 棄却した代替案

### 再確認待ちの item は `--all` を付けて確かめる

`--all` は確認済みの item をすべて対象にする。再確認待ちの item と、確かめ直しが要らない item を区別できず、
人が一覧と突き合わせながら、関係の無い item を 1 件ずつ飛ばすことになる。

### 記録する対話から、挙げるコマンドを呼んで再確認待ちの一覧を受け取る

判定を 1 か所に置けるが、対話のたびにグラフの検証を 2 回実行する。2 つのコマンドは別々のファイルとして
配るので、片方からもう片方を呼ぶには、呼び出しの経路を別に決める必要がある。判定は基準時刻の比較だけで、
契約テストで両方の結果が揃うことを確かめられる。

### 挙げるコマンドの条件を、記録する対話に合わせる

自身の `generated.at` 以降に人の確認があれば再確認待ちにしない、という条件にすると、上流が変わっても
下流が挙がらなくなる。上流の変更で確かめ直しが要る下流を挙げるという、再確認待ちの目的が失われる。
