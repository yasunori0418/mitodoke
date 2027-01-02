---
id: "TC-57530d54-9a84-445a-ae69-a9531b20bf25"
type: test_condition
name: "verify は、item を渡した実行では渡した item にだけ、対話では人が記録すると選んだ item にだけ人の確認を書く"
description: "verify は、item を渡した実行では渡した item にだけ、対話では人が記録すると選んだ item にだけ人の確認を書く"
technique: decision_table
status: stable
mitigates:
  - "RISK-4a3f5500-55ca-4930-9bc9-34bfa416b055"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T13:56:25+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:42:58+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:39+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:39+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T15:17:36+09:00"
---
# verify は、item を渡した実行では渡した item にだけ、対話では人が記録すると選んだ item にだけ人の確認を書く

## 検証のテーマ

`verify` が、
[verify は端末での人の入力があるときだけ人の確認を記録する](../../requirements/human-verification-recording.md)
の `<item>` を渡した実行では渡した item にだけ、
[verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../../requirements/interactive-verification-walk.md)
の対話では人が記録すると選んだ item にだけ人の確認を書き、表示しただけの item や飛ばした item には書かないことを確かめる。
コメントのエディタを開くのは記録すると選んだ item だけであること、対話の中断を選んだときに残りの item を
表示せず、exit code 0 で終わることも確かめる。

拾う失敗の向きは、
[verify が frontmatter を壊すか、不正な識別子や誤った item に確認を書く](../../risks/verify-corrupts-item-or-writes-wrong-record.md)
の 3 つめの、人が確認した item と別の item に確認を書く向きで、risk はこの向きで採点している。対話の経路と、
`<item>` を渡した実行の経路の両方を含める。

## テスト設計

技法はデシジョンテーブルにする。どの item に書くかと、次に何をするかが、実行の経路と、対話で人が選んだものの組で
決まるからである。`<item>` を渡した実行は選ぶ画面を持たないので、選ぶ条件を問わない。対話の規則では、3 つの選び方の
どれか 1 つだけを Y にする。

対話の規則は `editor_command` のある設定で確かめ、選んだ item のほかに確認の対象の item が残るように選ぶ。中断を選ぶ規則は、
選択肢で選ぶ実行と、何も打たずに入力を終える（Ctrl-D）実行と、記録する番号を打ち、Enter を押す前に入力を終える実行の
3 つで展開する。3 つめでは、打った番号の選択が無かったものとして、item に何も書かないことを確かめる。`<item>` を渡した実行の規則は、確認済みの item でも
展開する。渡した item の上流と下流の item に何も書かないことも確かめる。中断した対話のコミットは
[verify は記録した item をどの終わり方でもファイルごとにコミットし、確認の対象のファイルに未コミットの変更があれば表示の前に拒む](verify-commits-recorded-items-per-file.md)
が確かめる。
