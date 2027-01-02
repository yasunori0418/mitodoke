---
id: "ADR-a78b72e0-1022-4aed-a017-6e25f8b250e6"
type: adr
name: "verify は all のオプションを持たず、対話は確認済みの item を確認の対象にしない"
description: "verify は --all を持たず、渡されれば引数の誤りにする。対話は確認済みの item と deprecated の item を確認の対象にせず、確認済みの item は、下に確認の対象が残るときだけ、印を付けて枝の候補に出す。"
section: verification
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
supersedes:
  - "ADR-d74d0054-9367-415f-9fa2-8368318f16e5"
  - "ADR-a2bcce79-68d7-4286-a9b8-d8a0f4072acc"
references:
  - "ADR-b043c22d-601a-468f-baed-8dc9d06f3f06"
  - "ADR-00ad0187-4182-400c-a826-0ed3e2b55c1b"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T01:36:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:28+09:00"
---
# verify は all のオプションを持たず、対話は確認済みの item を確認の対象にしない

- ステータス: stable
- 日付: 2026-12-31
- 関連: [verify の対話は、再確認待ちの item を確認済みとせずに確認の対象にする](interactive-verify-offers-items-awaiting-reconfirmation-as-unconfirmed.md), [verify に item を渡した実行は、対話を持たずに 1 本の人の確認を記録する](verify-with-item-records-without-dialogue.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定。all のオプションで確認済みの item を候補と一覧にも出す ADR と、人の確認を記録する対話が再確認待ちの item を確認の対象にする ADR の、all のオプションの決定を書き直した

## 背景

写した契約テストは、確認済みの item も対象・候補・一覧に出す `--all` を持つ。`mitodoke verify` には、対話のほかに、
item を 1 本渡して記録する実行があり、確認済みの item も記録できる
（[verify に item を渡した実行は、対話を持たずに 1 本の人の確認を記録する](verify-with-item-records-without-dialogue.md)）。
`--all` を持つかと、確認済みの item を対話でどう扱うかを決める必要があった。

## 決定

- `verify` は `--all` を持たない。渡されたら、未知のオプションと同じく、引数の誤りとして exit code 2 で終わる
- 対話は、確認済みの item を表示せず、確認の対象にも、`adr` と `ubiquitous_term` の一覧にも入れない
- 確認済みの item は、下に確認の対象が残っているときに限って、枝を選ぶ候補に、確認済みの印を付けて出す
- `status` が `deprecated` の item は表示せず、候補にも一覧にも出さない
- 確認済みの item を確認し直すときは、`mitodoke verify <item>` を使う

どの item を確認済みとするかは
[verify の対話は、再確認待ちの item を確認済みとせずに確認の対象にする](interactive-verify-offers-items-awaiting-reconfirmation-as-unconfirmed.md)
が決める。

## 根拠

- 確認済みの item を確認し直す手段は `verify <item>` にあるので、`--all` は要らない。写した契約テストの `--all` の期待も引き継がない
- 確認済みの item を枝の候補から外すと、その下に残る確認の対象へ降りられなくなる。印を付ければ、人は、その item 自身の確認が要らないことを見分けられる

## 棄却した代替案

### `--all` を持ち、確認済みの item も対話の対象にする

確認し直す手段が `verify <item>` と重なり、必要が無い。
