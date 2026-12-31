---
id: "ADR-d74d0054-9367-415f-9fa2-8368318f16e5"
type: adr
name: "verify の all のオプションは、確認済みの item を候補と一覧にも出し、deprecated の item は出さない"
description: "verify の --all を付けた実行は、確認済みの item を、枝を選ぶ候補と adr・ubiquitous_term の一覧にも出す。status が deprecated の item は、--all を付けても出さない。"
section: verification
status: deprecated
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
references:
  - "ADR-a2bcce79-68d7-4286-a9b8-d8a0f4072acc"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:38:43+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:26+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:27:20+09:00"
---
# verify の all のオプションは、確認済みの item を候補と一覧にも出し、deprecated の item は出さない

> **廃止（2027-01-01）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 確認済みの item を表示しないのは、`--all` を付けない実行とする → `--all` を持たず、対話ではいつも表示しない決定に変えて [verify は all のオプションを持たず、対話は確認済みの item を確認の対象にしない](verify-has-no-all-option-and-never-targets-confirmed-items.md)
> - `--all` を付けた実行では、確認済みの item も確認の対象にして表示し、候補と一覧にも出す → `--all` を持たず、確認済みの item は下に確認の対象が残るときだけ枝の候補に出す決定に変えて [verify は all のオプションを持たず、対話は確認済みの item を確認の対象にしない](verify-has-no-all-option-and-never-targets-confirmed-items.md)
> - `status` が `deprecated` の item は表示せず、候補にも一覧にも出さない → [verify は all のオプションを持たず、対話は確認済みの item を確認の対象にしない](verify-has-no-all-option-and-never-targets-confirmed-items.md)

- ステータス: deprecated
- 日付: 2026-12-09
- 関連: [人の確認を記録する対話は、再確認待ちの item を確認済みとせずに確認の対象にする](verify-targets-items-awaiting-reconfirmation-as-unconfirmed.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。写した契約テストの期待にだけある verify の挙動を、要件に起こすと決めた

## 背景

要件
[item を指定しない verify は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md)
は、`status` が `deprecated` の item と、確認済みの item を表示しないと、条件を付けずに定める。
[人の確認を記録する対話は、再確認待ちの item を確認済みとせずに確認の対象にする](verify-targets-items-awaiting-reconfirmation-as-unconfirmed.md)
は、確認済みの item も対象にする `--all` の動作は変えないと決め、この要件を justifies する。

`--all` が確認済みの item を、枝を選ぶ候補と `adr`・`ubiquitous_term` の一覧にも出すか、`deprecated` の item を出すかは、
どの ADR にも無い。写した契約テストは、`--all` で確認済みの item も対象・候補・一覧に出し、`deprecated` の item は
出さないことを期待する。

## 決定

- 確認済みの item を表示しないのは、`--all` を付けない実行とする
- `--all` を付けた実行では、確認済みの item も確認の対象にして表示し、枝を選ぶ候補と `adr`・`ubiquitous_term` の一覧にも出す
- `status` が `deprecated` の item は、`--all` を付けても表示せず、候補にも一覧にも出さない

確認済みの item も確認の対象にする点は、
[人の確認を記録する対話は、再確認待ちの item を確認済みとせずに確認の対象にする](verify-targets-items-awaiting-reconfirmation-as-unconfirmed.md)
の決定による。この ADR は、候補と一覧にも出す点と、`deprecated` の item を出さない点を決める。

## 根拠

`--all` の動作を残すと決めた ADR が、要件を justifies している。要件の「表示しない」の文は、`--all` の無い実行の
既定を書いたものと読める。`--all` が変えるのは確認済みの item の扱いだけで、`deprecated` の item を表示しない
既定は変えない。

## 棄却した代替案

### `--all` の全体を新しい ADR に書く

確認済みの item を対象にする点で、stable の ADR にある決定と同じ内容の ADR が 2 本になる。

### `--all` を持たない

`--all` の動作を残すと決めた stable の ADR と食い違い、確認済みの item を確かめ直す手段が無くなる。
