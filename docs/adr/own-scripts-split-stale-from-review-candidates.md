---
id: "ADR-b1510e74-d7c1-4784-b115-26136fb1e6bd"
type: adr
name: "mitodoke 自身の文書に使う script も、再確認待ちと見直しの候補を分ける"
description: "mitodoke 自身の文書に使う script を CLI に置き換えるまでのあいだ、sara-fresh は再確認待ちと見直しの候補を別の節に出し、sara-verify は再確認待ちを refines の辺だけで判定する。"
section: verification
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "INF-dee49f6e-3499-4d26-9a97-2cd6e03a5d0f"
references:
  - "ADR-63b0da0e-80be-43dc-8be3-67dc91836910"
  - "ADR-74162ab6-e6be-46ae-be88-b7ad55d629c5"
  - "ADR-d1f2d28b-31d4-42b6-a10c-7467a8a7b395"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T21:59:52+09:00"
---
# mitodoke 自身の文書に使う script も、再確認待ちと見直しの候補を分ける

- ステータス: stable
- 日付: 2027-01-02
- 関連: [再確認待ちは、refines の辺だけで判定する](stale-judged-only-on-refines-edges.md), [refines のほかの伝播する relation で上流が新しくなった item は、見直しの候補として挙げるだけにする](review-candidates-only-listed-for-other-propagating-relations.md), [写した shell script で自身の文書を管理し、CLI が完成したら置き換える](copied-scripts-until-cli-replaces-them.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定

## 背景

mitodoke 自身の文書は、CLI が完成するまで、写した shell script で管理する
（[写した shell script で自身の文書を管理し、CLI が完成したら置き換える](copied-scripts-until-cli-replaces-them.md)）。再確認待ちを挙げる `sara-fresh` と、
人の確認を記録する `sara-verify` は、伝播する relation の 7 つすべてで再確認待ちを判定していた。製品の決定が
再確認待ちと見直しの候補を分けたので、script も同じ分け方にするかを決める必要がある。

## 決定

CLI に置き換えるまでのあいだ、script も再確認待ちと見直しの候補を分ける。

- `sara-fresh` は、再確認待ちと見直しの候補を、2 つの節に分けて出す
- `sara-verify` は、確認済みかを決めるときの再確認待ちの判定を、`refines` の辺だけで行う。人の確認がまだ無い item を確認の対象にすることは変えない
- この 2 つの script の契約テストも、同じ分け方に合わせて直す

2 つの状態の定義は
[再確認待ちは、refines の辺だけで判定する](stale-judged-only-on-refines-edges.md) と
[refines のほかの伝播する relation で上流が新しくなった item は、見直しの候補として挙げるだけにする](review-candidates-only-listed-for-other-propagating-relations.md) が持つ。

## 根拠

mitodoke 自身の文書で人が確認する件数を、CLI への置き換えを待たずに減らせる。

## 棄却した代替案

### CLI だけを変える

CLI に置き換えるまで、mitodoke 自身の文書で人が確認する件数が減らず、確認の負担を減らす目的が手元で果たされない。

### `fresh` と `verify` の CLI への置き換えを前倒しする

設定ファイルの設置と CI の切り替えが加わり、置き換えが前提にしている作業より先に進めることになる。
