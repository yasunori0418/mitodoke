---
id: "TC-e6aefd5a-028f-434c-8ae5-f7a7b4959e35"
type: test_condition
name: "verify は verified に要素を 1 つ加えるだけで、既存の要素とほかのキーを保ち、YAML として読める frontmatter を残す"
description: "verify は verified に要素を 1 つ加えるだけで、既存の要素とほかのキーを保ち、YAML として読める frontmatter を残す"
status: stable
mitigates:
  - "RISK-4a3f5500-55ca-4930-9bc9-34bfa416b055"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:38:24+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:43:10+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:54+09:00"
---
# verify は verified に要素を 1 つ加えるだけで、既存の要素とほかのキーを保ち、YAML として読める frontmatter を残す

## 検証のテーマ

[verify は端末での人の入力があるときだけ人の確認を記録する](../../requirements/human-verification-recording.md)
の記録で、`verify` が `verified` のリストの末尾に要素を 1 つ加えるだけで、既存の要素とほかのキーを保ち、
`generated` を変えず、YAML として読める frontmatter を残すことを確かめる。`verified` を持たない item には、
`verified` のリストを加えて要素を書くことも確かめる。

拾う失敗の向きは、
[verify が frontmatter を壊すか、不正な識別子や誤った item に確認を書く](../../risks/verify-corrupts-item-or-writes-wrong-record.md)
の 1 つめの、`verified` に要素を足すときに既存の要素やほかのキーを消すか、`generated` を変えるか、
frontmatter を YAML として読めない形にする向きである。
