---
id: "TC-57530d54-9a84-445a-ae69-a9531b20bf25"
type: test_condition
name: "verify は、item を指定した実行でも対話の実行でも、人が記録すると選んだ item にだけ人の確認を書く"
description: "verify は、item を指定した実行でも対話の実行でも、人が記録すると選んだ item にだけ人の確認を書く"
status: stable
mitigates:
  - "RISK-4a3f5500-55ca-4930-9bc9-34bfa416b055"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:38:24+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:42:58+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:39+09:00"
---
# verify は、item を指定した実行でも対話の実行でも、人が記録すると選んだ item にだけ人の確認を書く

## 検証のテーマ

`verify` が、item を指定した実行でも、
[item を指定しない verify は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../../requirements/interactive-verification-walk.md)
の対話の実行でも、人が記録すると選んだ item にだけ人の確認を書き、表示しただけの item や飛ばした item には
書かないことを確かめる。
コメントのエディタを開くのは記録すると選んだ item だけであること、対話の中断を選んだときに残りの item を
表示せず、exit code 0 で終わることも確かめる。

拾う失敗の向きは、
[verify が frontmatter を壊すか、不正な識別子や誤った item に確認を書く](../../risks/verify-corrupts-item-or-writes-wrong-record.md)
の 3 つめの、人が確認した item と別の item に確認を書く向きで、risk はこの向きで採点している。risk の
本文が確かめていないとする、item を指定する実行の経路も含める。
