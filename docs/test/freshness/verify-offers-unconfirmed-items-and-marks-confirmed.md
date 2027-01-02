---
id: "TC-923217bc-dbc8-402c-b575-3450375e29a2"
type: test_condition
name: "verify の対話は確認済みの item を表示せず一覧からも外し、下に確認の対象が残るときだけ印を付けて枝の候補に出し、deprecated の item は出さない"
description: "verify の対話は確認済みの item を表示せず一覧からも外し、下に確認の対象が残るときだけ印を付けて枝の候補に出し、deprecated の item は出さない"
technique: decision_table
status: stable
mitigates:
  - "RISK-59e34329-93d8-4f98-bc15-b90fa3c3633c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T02:50:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:12+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:45+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T15:17:45+09:00"
---
# verify の対話は確認済みの item を表示せず一覧からも外し、下に確認の対象が残るときだけ印を付けて枝の候補に出し、deprecated の item は出さない

## 検証のテーマ

[verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../../requirements/interactive-verification-walk.md)
のとおり、`verify` の対話が、確認済みの item を表示せず、`adr`・`ubiquitous_term` の一覧にも出さず、その下に確認の対象の
item が残っているときに限って、確認済みの印を付けて枝を選ぶ候補に出すことを確かめる。`status` が `deprecated` の item を
出さないことと、再確認待ちの item に印を付けないことも確かめる。

拾う失敗の向きは、
[verify が確認の問いを表示せずに記録するか、枝を上流から順にたどらない](../../risks/verify-skips-review-questions-or-walk-order.md)
の 5 つめの、確認済みの item の扱い、`deprecated` の item の扱い、確認済みの印を誤る向きである。

## テスト設計

技法はデシジョンテーブルにする。item を表示するか、候補と一覧に印を付けて出すかは、item が確認済みか、再確認待ちか、
`deprecated` かの組で決まる。

条件は要件の仕様の確認済みの扱いと印の項目から取った。確認済みと再確認待ちは同時に Y にならない。
どちらも N の item は、人の確認を持たない item である。確認済みかの判定は、要件の確認済みの定義のとおりに確かめる。
確認済みの item を枝の候補に示すかは、その下に確認の対象の item が残るかで決まる。この test_condition はその分かれ目を
条件に取らず、確認済みの規則を、下に確認の対象の item が残る item と残らない item の両方で展開し、残らない item が候補に
出ないことも確かめる。
