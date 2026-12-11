---
id: "TC-923217bc-dbc8-402c-b575-3450375e29a2"
type: test_condition
name: "verify は all のオプションが無ければ確認済みの item を表示せず一覧からも外し、deprecated の item は出さず、候補と一覧の確認済みの item に印を付ける"
description: "verify は all のオプションが無ければ確認済みの item を表示せず一覧からも外し、deprecated の item は出さず、候補と一覧の確認済みの item に印を付ける"
technique: decision_table
status: stable
mitigates:
  - "RISK-59e34329-93d8-4f98-bc15-b90fa3c3633c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:39:10+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:12+09:00"
---
# verify は all のオプションが無ければ確認済みの item を表示せず一覧からも外し、deprecated の item は出さず、候補と一覧の確認済みの item に印を付ける

## 検証のテーマ

[item を指定しない verify は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../../requirements/interactive-verification-walk.md)
のとおり、`--all` を付けない `verify` が確認済みの item を表示せず、`adr`・`ubiquitous_term` の一覧にも出さず、`--all` を付けた `verify` が確認済みの item も
確認の対象にして表示し、枝を選ぶ候補と `adr`・`ubiquitous_term` の一覧にも出すことを確かめる。`status` が
`deprecated` の item は `--all` の有無によらず出さないこと、候補と一覧の確認済みの item に印を付け、再確認待ちの
item には付けないことも確かめる。

拾う失敗の向きは、
[verify が確認の問いを表示せずに記録するか、枝を上流から順にたどらない](../../risks/verify-skips-review-questions-or-walk-order.md)
の 5 つめの、`--all` の有無による確認済みの item の扱い、`deprecated` の item の扱い、確認済みの印を誤る向きである。

## テスト設計

技法はデシジョンテーブルにする。item を表示するか、候補と一覧に印を付けて出すかは、item が確認済みか、再確認待ちか、
`deprecated` か、`--all` を付けたかの組で決まる。

条件は要件の仕様の確認済みの扱いと `--all` の項目と印の項目から取った。確認済みと再確認待ちは同時に Y にならない。
どちらも N の item は、人の確認を持たない item である。確認済みかの判定は、要件の確認済みの定義のとおりに確かめる。
`--all` を付けない実行で確認済みの item を枝の候補に示すかは、その下に確認の対象の item が残るかで決まる。
この test_condition はその分かれ目を条件に取らず、印を確かめる test_case では、下に確認の対象の item が残る
確認済みの item を選ぶ。
