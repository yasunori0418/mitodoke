---
id: "ADR-877d0e25-9eb2-4090-8a0a-8748b3db4edb"
type: adr
name: "上流の新旧は、有効な item どうしの直接の辺だけで比べる"
description: "再確認待ちと見直しの候補の判定では、relation を宣言している item を下流として直接の辺だけを比べ、deprecated の item を上流としても下流としても対象から外す。"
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
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T21:59:52+09:00"
---
# 上流の新旧は、有効な item どうしの直接の辺だけで比べる

- ステータス: stable
- 日付: 2027-01-02
- 関連: GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定。鮮度は上流の relation を辿って下流へ伝播させる ADR を書き直した

## 背景

下流の item は上流の item を前提に書かれる。上流の本文が変わっても、下流の本文はそのまま残る。前提が変わった
下流を見つけるには、relation の辺をたどって上流の `generated.at` を比べる。離れた上流まで比べるかと、`deprecated` の
item を比べるかを決める必要がある。

## 決定

再確認待ちと見直しの候補の判定では、どちらも次のとおりに辺を比べる。

- relation を宣言している item を下流、指されている item を上流とする
- 比べるのは直接の辺だけとする。上流の上流が新しくても、間の item が古ければ、挙がるのは間の item である
- `status` が `deprecated` の item は、上流としても下流としても対象から外す

## 根拠

直接の辺だけを比べるのは、間の item の本文を書き換えればその `generated.at` が進み、その下流も挙がるためである。間の
item に確認の記録だけを足したときは、本文の規範が変わっていないので、その下流の前提も保たれており、下流は挙げない。

`deprecated` の item はもう有効でないので、上流として変わっても下流の前提にならず、下流として古くても読み直す意味が無い。

## 棄却した代替案

この決定は、置き換えた ADR の決定をそのまま引き継いだもので、直接の辺だけを比べることと `deprecated` の item を外すことについて
比べた代替案は、記録に無い。置き換えた ADR の棄却した代替案は、辿る relation と基準時刻についてのもので、それぞれの決定を持つ
ADR が引き継ぐ。
