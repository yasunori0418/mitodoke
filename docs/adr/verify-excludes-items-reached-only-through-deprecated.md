---
id: "ADR-7fdcdf49-a178-405b-88fe-3dff0331f55d"
type: adr
name: "deprecated の item を経由してしか届かない item は、verify の対象にも候補にもしない"
description: "item を指定しない verify は、status が deprecated の item を経由してしか届かない item を、確認の対象にも、枝を選ぶ候補にもしない。"
section: verification
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
references:
  - "ADR-bf8f1365-3494-4853-8d70-fa938bb0c5f1"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T02:50:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:33+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:27+09:00"
---
# deprecated の item を経由してしか届かない item は、verify の対象にも候補にもしない

- ステータス: stable
- 日付: 2026-12-09
- 関連: [verify の対話は、再確認待ちの判定とは別に、伝播する relation のすべてをたどって経路と下流を確認の対象にする](verify-walk-follows-propagating-relations-apart-from-stale-judgement.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。写した契約テストの期待にだけある verify の挙動を、要件に起こすと決めた

## 背景

要件
[verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md)
は、`status` が `deprecated` の item を表示しないと定める。再確認待ちの判定は `deprecated` の item を上流としても下流としても
対象から外し、`gap` と `fresh` は両端が有効な item の辺だけを数える。`deprecated` の item を経由してしか届かない item を
対話でどう扱うかは、どこにも無い。写した契約テストは、そのような item を確認の対象にしないことを期待する。

枝の範囲は
[verify の対話は、再確認待ちの判定とは別に、伝播する relation のすべてをたどって経路と下流を確認の対象にする](verify-walk-follows-propagating-relations-apart-from-stale-judgement.md)
が決める。この点は枝の範囲と別に覆せるので、別の ADR にした。

## 決定

`status` が `deprecated` の item を経由してしか届かない item は、確認の対象にも、枝を選ぶ候補にもしない。

## 根拠

両端が有効な辺だけを数える `gap` と `fresh` の扱いとそろう。そのような item も、item を指定する `verify` で
個別に記録できる。

## 棄却した代替案

### `deprecated` の item は表示せずに、その先の item は対象にする

廃止した上流の下にある item を、上流の確認を前提に読ませることになる。
