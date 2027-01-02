---
id: "ADR-74162ab6-e6be-46ae-be88-b7ad55d629c5"
type: adr
name: "refines のほかの伝播する relation で上流が新しくなった item は、見直しの候補として挙げるだけにする"
description: "refines のほかの伝播する組み込みの relation 6 つで上流が新しくなった item を見直しの候補と呼び、挙げるだけにして、verify の対象にせず、確認済みの扱いも変えない。"
section: verification
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "QA-611977bd-3d11-4695-9fb2-a9f7211fcfbd"
  - "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
  - "REQ-80056465-11e5-4d3c-8b1c-03c6a45d24dd"
supersedes:
  - "ADR-dfff5637-f0a4-4e5d-a57e-f4dd1e7dbb42"
references:
  - "ADR-63b0da0e-80be-43dc-8be3-67dc91836910"
  - "ADR-beafccbb-31fc-40a4-9c4e-ff65ccb80bf9"
  - "ADR-877d0e25-9eb2-4090-8a0a-8748b3db4edb"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T21:59:52+09:00"
---
# refines のほかの伝播する relation で上流が新しくなった item は、見直しの候補として挙げるだけにする

- ステータス: stable
- 日付: 2027-01-02
- 関連: [再確認待ちは、refines の辺だけで判定する](stale-judged-only-on-refines-edges.md), [基準時刻は、generated.at と、それ以降の verified の at のうち最も新しい時刻にする](reference-time-from-generated-at-and-later-verified.md), [上流の新旧は、有効な item どうしの直接の辺だけで比べる](upstream-compared-only-on-direct-edges-between-active-items.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定。鮮度は上流の relation を辿って下流へ伝播させる ADR を書き直した

## 背景

再確認待ちは、`refines` の辺だけで判定する（[再確認待ちは、refines の辺だけで判定する](stale-judged-only-on-refines-edges.md)）。
ほかの伝播する relation で上流が変わった下流は、再確認待ちにはならないが、直す要否を見直す材料としては挙げる価値がある。
`requirement` を書き換えたあとに、それを脅かす `risk` や、`risk` に対処する `test_condition` が古い前提のまま残っていても、
sara の構造の検査はそれを見分けない。

## 決定

- `derives_from`・`satisfies`・`threatens`・`mitigates`・`covers`・`follows` の辺で、上流の `generated.at` が下流の基準時刻より新しい item を、「見直しの候補」として挙げる
- 見直しの候補は挙げるだけにする。`verify` の対象にせず、確認済みの扱いも変えない
- `justifies` と、peer の relation（`depends_on`・`supersedes`・`references`）は辿らない

基準時刻は
[基準時刻は、generated.at と、それ以降の verified の at のうち最も新しい時刻にする](reference-time-from-generated-at-and-later-verified.md) が、比べる辺と除く item は
[上流の新旧は、有効な item どうしの直接の辺だけで比べる](upstream-compared-only-on-direct-edges-between-active-items.md) が決める。

## 根拠

6 つの relation は、下流の規範が上流の規範から導かれることを表す。上流の本文が変われば、下流が前提にした規範が、もう
成り立っていない可能性がある。挙げるだけにすれば、直す可能性のある下流を見失わずに、人の確認の件数を減らせる。

## 棄却した代替案

### 状態を分けず、`fresh` の結果に上流の変更の種類を添える

`verify` の対象の件数が減らず、必須の確認を減らすという目的を満たさない。

### 再確認待ちの一種として呼ぶ

再確認待ちは `verify` の対象になる状態である。対象にならない状態に同じ語を使うと、読み違える。

### `justifies` も辿る

ADR は決定の理由を残す記録で、`justifies` は寄与した item を指す。ADR の本文を後から整えても、指された item の規範は
変わらない。逆に item を書き換えても、ADR を書き直す必要は無い。辿ると、規範に関わらない書き換えのたびに、多くの item が
挙がる。
