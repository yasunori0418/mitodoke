---
id: "TC-e6aefd5a-028f-434c-8ae5-f7a7b4959e35"
type: test_condition
name: "verify は同じ人の最後の verified の要素の at だけを書き換え、無ければ要素を 1 つ足し、ほかの要素とキーを保って YAML として読める frontmatter を残す"
description: "verify は同じ人の最後の verified の要素の at だけを書き換え、無ければ要素を 1 つ足し、ほかの要素とキーを保って YAML として読める frontmatter を残す"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-4a3f5500-55ca-4930-9bc9-34bfa416b055"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T02:50:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:43:10+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:54+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:53+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T15:17:56+09:00"
---
# verify は同じ人の最後の verified の要素の at だけを書き換え、無ければ要素を 1 つ足し、ほかの要素とキーを保って YAML として読める frontmatter を残す

## 検証のテーマ

[verify は端末での人の入力があるときだけ人の確認を記録する](../../requirements/human-verification-recording.md)
の書き方のとおり、`verify` が、`by` が今回書く `human:<id>` と一致する最後の要素の `at` だけを書き換え、一致する要素が
無ければ `verified` の末尾に要素を 1 つ足すことを確かめる。ほかの要素、`generated`、ほかのキーを変えず、YAML として
読める frontmatter を残すことと、書き足せない形の `verified` を item を表示する前に拒むことも確かめる。

拾う失敗の向きは、
[verify が frontmatter を壊すか、不正な識別子や誤った item に確認を書く](../../risks/verify-corrupts-item-or-writes-wrong-record.md)
の 1 つめの、`verified` の書き込みで既存の要素やほかのキーを壊すか、書き換える要素を誤る向きである。

## テスト設計

技法は同値分割にする。書き方は、`verified` の形、一致する要素の数、`verified` のキーの位置の 3 つの因子で決まり、因子ごとの
class が独立しているので、class ごとに test_case を起こせば足りる。class は要件の書き方と拒む条件の項目から取った。

- `verified` の形: 拒む 3 つの class では、何も書かずに exit code 2 で終わることを確かめる。`<item>` を渡した実行と対話の
  両方で確かめ、対話では、対象の 1 本だけが当たるときも item を 1 つも表示しないことを確かめる
- 一致する要素の数: 要素のあるブロックの形でだけ選ぶ。1 つ以上の class では、一致する要素が末尾に無く、`by` と `at` の
  ほかのキーを持つ item を選び、変わる行が `at` の 1 行だけであることを確かめる。0 の class では、`by` が前方だけ
  一致する別の人の要素と、`human:` でない要素を持つ item を選ぶ
- `verified` のキーの位置: frontmatter の最後のキーである item と、後ろに別のキーが続く item を選ぶ

書いた `at` が、対話では記録すると選んだ時点、`<item>` を渡した実行では記録の時点の時刻で、エディタを開いたときは開く前の
時刻であることも確かめる。
