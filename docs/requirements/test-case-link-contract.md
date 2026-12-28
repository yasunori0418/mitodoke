---
id: "REQ-3f258649-995e-404f-8bda-52fba8c0281d"
type: requirement
name: "test_case は covers と follows をそれぞれ 1 本以上持たなければならない"
description: "test_case が covers と follows をそれぞれ 1 本以上持つことを構造の契約とし、どちらかが欠けた test_case を違反とする。"
section: inspection
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:41:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:51:46+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:16+09:00"
---
# test_case は covers と follows をそれぞれ 1 本以上持たなければならない

## 仕様

test_case は、どの test_condition を確かめるか（`covers`）と、どの test_plan に従うか
（`follows`）の両方を、それぞれ 1 本以上持つ。どちらかが欠けた test_case は、構造の契約の
違反になる。

sara の検査は、どちらか 1 本を持つ test_case を受け付けるので、この契約は mitodoke の検査が
確かめる。

`covers` と `follows` は、test_condition の `is_covered_by` と test_plan の `is_followed_by` のように、反対の側の item に書いた
ものも、test_case が持つものとして数える。先の item が存在しない `covers` と `follows` も、持つものとして数える。この誤りは、
構造の契約の「`sara check`」の項目が、壊れた参照として報告する。

## 出典

根拠の決定は次の ADR が持つ。

- [test_case は covers と follows をそれぞれ 1 本以上持つ](../adr/test-case-requires-covers-and-follows.md)
- [check は、test_case と supersedes の契約で、どちらの側の item に書いた relation も同じに数える](../adr/check-counts-links-written-from-either-side.md)
- [先の item が無い covers と follows も、test_case が持つものとして数える](../adr/links-to-missing-items-counted-as-declared-by-test-case.md)
